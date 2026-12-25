//! The activated host is named only when the record is ready and its `artifactDigest` names a release inside
//! the release root, the way the launcher resolves it.
use fgos_host_runtime::activation::activated_host_bin;
use std::path::{Path, PathBuf};

const HEX_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HEX_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn scratch(tag: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-activation-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn stage_release(release: &Path) -> PathBuf {
    std::fs::create_dir_all(release.join("bin")).unwrap();
    let bin = release.join("bin").join("fgos");
    std::fs::write(&bin, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    bin
}

fn write_record(project: &Path, status: &str, digest: &str, release: Option<&Path>) {
    let record = project.join(".fgos").join("installation");
    std::fs::create_dir_all(&record).unwrap();
    let mut value = serde_json::json!({"status": status, "artifactDigest": digest});
    if let Some(release) = release {
        value["releasePath"] = serde_json::json!(release);
    }
    std::fs::write(record.join("activation.json"), value.to_string()).unwrap();
}

/// The release directory the launcher resolves for a digest: `sha256:<hex>` where a file name may hold a colon,
/// and its `sha256-<hex>` fallback where it may not (Windows).
fn release_dir(root: &Path, hex: &str) -> PathBuf {
    if cfg!(windows) {
        root.join(format!("sha256-{hex}"))
    } else {
        root.join(format!("sha256:{hex}"))
    }
}

fn digest(hex: &str) -> String {
    format!("sha256:{hex}")
}

#[test]
fn the_host_is_named_only_when_ready_and_inside_the_release_root() {
    let project = scratch("project");
    let root = scratch("root");
    assert_eq!(activated_host_bin(&project, &root), None);

    let release = release_dir(&root, HEX_A);
    let bin = stage_release(&release);
    write_record(&project, "pending", &digest(HEX_A), Some(&release));
    assert_eq!(activated_host_bin(&project, &root), None);

    write_record(&project, "ready", &digest(HEX_A), Some(&release));
    assert_eq!(activated_host_bin(&project, &root), Some(bin.clone()));

    // The launcher ignores releasePath: a record without it resolves to the same release.
    write_record(&project, "ready", &digest(HEX_A), None);
    assert_eq!(activated_host_bin(&project, &root), Some(bin));

    // The release must exist under the root: an absent digest names no host.
    write_record(&project, "ready", &digest(HEX_B), None);
    assert_eq!(activated_host_bin(&project, &root), None);
}

#[test]
fn the_sha256_dash_directory_is_the_fallback_the_launcher_reads() {
    let project = scratch("dash-project");
    let root = scratch("dash-root");
    let release = root.join(format!("sha256-{HEX_A}"));
    let bin = stage_release(&release);
    write_record(&project, "ready", &digest(HEX_A), Some(&release));
    assert_eq!(activated_host_bin(&project, &root), Some(bin));
}

#[test]
fn a_release_path_that_disagrees_with_the_artifact_digest_is_refused() {
    let project = scratch("dis-project");
    let root = scratch("dis-root");
    stage_release(&release_dir(&root, HEX_A));
    let other = release_dir(&root, HEX_B);
    stage_release(&other);

    // The digest names release A, releasePath names release B: plain fgos would run A, so nothing is followed.
    write_record(&project, "ready", &digest(HEX_A), Some(&other));
    assert_eq!(activated_host_bin(&project, &root), None);

    // A releasePath outside the root is refused too.
    let elsewhere = scratch("dis-elsewhere").join("v1");
    stage_release(&elsewhere);
    write_record(&project, "ready", &digest(HEX_A), Some(&elsewhere));
    assert_eq!(activated_host_bin(&project, &root), None);
}

#[test]
fn a_release_path_that_no_longer_exists_is_refused_while_the_digest_directory_resolves() {
    let project = scratch("gone-project");
    let root = scratch("gone-root");
    stage_release(&release_dir(&root, HEX_A));
    let gone = root.join("removed-release");

    // The digest directory resolves, but the recorded releasePath cannot be canonicalized: nothing is named.
    write_record(&project, "ready", &digest(HEX_A), Some(&gone));
    assert_eq!(activated_host_bin(&project, &root), None);
}

#[test]
fn a_bad_digest_or_relative_release_root_is_refused() {
    let project = scratch("bad-project");
    let root = scratch("bad-root");
    stage_release(&release_dir(&root, HEX_A));
    stage_release(&root.join("evil"));

    let upper = HEX_A.to_uppercase();
    for bad in [
        "../evil".to_string(),
        "evil".to_string(),
        "sha256:".to_string(),
        format!("sha256:{}", &HEX_A[..63]),
        format!("sha256:{HEX_A}0"),
        digest(&upper),
        format!("sha256-{HEX_A}"),
        format!("sha256:{}/../../evil", &HEX_A[..40]),
    ] {
        write_record(&project, "ready", &bad, None);
        assert_eq!(activated_host_bin(&project, &root), None, "digest {bad}");
    }

    write_record(&project, "ready", &digest(HEX_A), None);
    assert!(activated_host_bin(&project, &root).is_some());
    assert_eq!(activated_host_bin(&project, Path::new("releases")), None);
}

#[cfg(unix)]
#[test]
fn a_release_link_or_binary_link_escaping_its_root_is_refused() {
    let project = scratch("esc-project");
    let root = scratch("esc-root");
    let outside = scratch("esc-outside").join("v1");
    stage_release(&outside);

    // The digest directory is a link inside the root that leads outside it.
    let link = release_dir(&root, HEX_A);
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    write_record(&project, "ready", &digest(HEX_A), Some(&link));
    assert_eq!(activated_host_bin(&project, &root), None);

    // The binary inside a release is a link leading outside that release.
    let release = release_dir(&root, HEX_B);
    let bin = stage_release(&release);
    std::fs::remove_file(&bin).unwrap();
    std::os::unix::fs::symlink(outside.join("bin").join("fgos"), &bin).unwrap();
    write_record(&project, "ready", &digest(HEX_B), Some(&release));
    assert_eq!(activated_host_bin(&project, &root), None);
}
