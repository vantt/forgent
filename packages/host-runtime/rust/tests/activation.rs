//! The activated host is named only when the record is ready and the release is inside the release root.
use fgos_host_runtime::activation::activated_host_bin;
use std::path::{Path, PathBuf};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fgos-activation-{tag}-{}", std::process::id()));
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

fn write_record(project: &Path, status: &str, release: &Path) {
    let record = project.join(".fgos").join("installation");
    std::fs::create_dir_all(&record).unwrap();
    let value = serde_json::json!({"status": status, "releasePath": release});
    std::fs::write(record.join("activation.json"), value.to_string()).unwrap();
}

#[test]
fn the_host_is_named_only_when_ready_and_inside_the_release_root() {
    let project = scratch("project");
    let root = scratch("root");
    assert_eq!(activated_host_bin(&project, &root), None);

    let release = root.join("v1");
    let bin = stage_release(&release);
    write_record(&project, "pending", &release);
    assert_eq!(activated_host_bin(&project, &root), None);

    write_record(&project, "ready", &release);
    assert_eq!(activated_host_bin(&project, &root), Some(bin));

    // A release outside the release root is refused.
    let elsewhere = scratch("elsewhere").join("v1");
    stage_release(&elsewhere);
    write_record(&project, "ready", &elsewhere);
    assert_eq!(activated_host_bin(&project, &root), None);

    // The release root itself is not a release: only a strict child of it is.
    stage_release(&root);
    write_record(&project, "ready", &root);
    assert_eq!(activated_host_bin(&project, &root), None);
}

#[cfg(unix)]
#[test]
fn a_release_link_or_binary_link_escaping_its_root_is_refused() {
    let project = scratch("esc-project");
    let root = scratch("esc-root");
    let outside = scratch("esc-outside").join("v1");
    stage_release(&outside);

    // The release path is a link inside the root that leads outside it.
    let link = root.join("linked");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    write_record(&project, "ready", &link);
    assert_eq!(activated_host_bin(&project, &root), None);

    // The binary inside a release is a link leading outside that release.
    let release = root.join("v2");
    let bin = stage_release(&release);
    std::fs::remove_file(&bin).unwrap();
    std::os::unix::fs::symlink(outside.join("bin").join("fgos"), &bin).unwrap();
    write_record(&project, "ready", &release);
    assert_eq!(activated_host_bin(&project, &root), None);
}
