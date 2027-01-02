//! What the release file verifier proves about one shipped file: its bytes, symlinks on its path, the running
//! executable it skips, and the stamp path. The file is a content payload row (`share/fgos/...`); these files were
//! the native addon's until the release stopped shipping one.

use fgos_distribution::manifest::{ManifestFileEntry, ReleaseManifest};
use fgos_distribution::verify::{
    verify_release_files, verify_release_files_except_running, VerificationError,
};
use sha2::{Digest, Sha256};

/// The shipped file every case below changes, release-relative.
const SHIPPED: &str = "share/fgos/core/skill.md";

fn fixture() -> (std::path::PathBuf, ReleaseManifest) {
    let root = fgos_process::test_support::temp_dir().join(format!(
        "fgos-release-files-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("share/fgos/core")).unwrap();
    std::fs::write(root.join(SHIPPED), b"shipped bytes").unwrap();
    let mut manifest: ReleaseManifest =
        serde_json::from_str(include_str!("goldens/release-manifest-minimal.json")).unwrap();
    manifest.files.push(ManifestFileEntry {
        path: SHIPPED.into(),
        digest: format!("sha256:{:x}", Sha256::digest(b"shipped bytes")),
        kind: "file".into(),
        mode: "644".into(),
        class: "immutable-workshop-source".into(),
    });
    (root, manifest)
}

#[test]
fn a_shipped_file_is_refused_when_its_bytes_change_or_it_is_missing() {
    let (root, manifest) = fixture();
    manifest.validate_invariants().unwrap();
    verify_release_files(&root, &manifest).unwrap();
    std::fs::write(root.join(SHIPPED), b"tampered").unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::FileDigestMismatch { .. })
    ));
    std::fs::remove_file(root.join(SHIPPED)).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::MissingFile { .. })
    ));
    std::fs::remove_dir_all(root).unwrap();
}

/// An older release's `components.nativeAddon` entry is read as it stands and never judged, so `fgctl` can still
/// verify and roll back to a version 1 release that shipped one; its bytes are proved by their `files[]` row.
#[test]
fn a_version_1_release_that_declares_a_native_addon_still_reads_and_verifies() {
    let (root, mut manifest) = fixture();
    manifest.components.native_addon = Some(serde_json::json!({
        "path": SHIPPED, "digest": "0", "target": "linux-x64", "napiVersion": 8, "crateChecksums": {}
    }));
    manifest.validate_invariants().unwrap();
    verify_release_files(&root, &manifest).unwrap();
    let text = serde_json::to_string(&manifest).unwrap();
    assert_eq!(
        fgos_distribution::manifest::parse_manifest_str(&text).unwrap(),
        manifest,
        "the entry round-trips unchanged"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_shipped_file_reached_through_a_file_or_directory_symlink_is_refused() {
    let (root, manifest) = fixture();
    std::fs::rename(root.join(SHIPPED), root.join("real.md")).unwrap();
    std::os::unix::fs::symlink(root.join("real.md"), root.join(SHIPPED)).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::SymlinkRefused { .. })
    ));
    std::fs::remove_file(root.join(SHIPPED)).unwrap();
    std::fs::rename(root.join("real.md"), root.join(SHIPPED)).unwrap();
    std::fs::rename(root.join("share/fgos/core"), root.join("real")).unwrap();
    std::os::unix::fs::symlink(root.join("real"), root.join("share/fgos/core")).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::SymlinkRefused { .. })
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn running_executable_is_not_rehashed_but_every_other_file_still_is() {
    let (root, mut manifest) = fixture();
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::write(root.join("bin/fgos"), b"host bytes").unwrap();
    manifest.files.push(ManifestFileEntry {
        path: "bin/fgos".into(),
        digest: format!("sha256:{:x}", Sha256::digest(b"host bytes")),
        kind: "file".into(),
        mode: "755".into(),
        class: "immutable-entry".into(),
    });
    let host = root.join("bin/fgos");
    verify_release_files_except_running(&root, &manifest, &host).unwrap();

    // The running file is the only one skipped: its own tamper is left to the
    // boundaries that hash it, a tampered shipped byte is still refused.
    std::fs::write(&host, b"tampered host").unwrap();
    verify_release_files_except_running(&root, &manifest, &host).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::FileDigestMismatch { .. })
    ));
    std::fs::write(root.join(SHIPPED), b"tampered").unwrap();
    assert!(matches!(
        verify_release_files_except_running(&root, &manifest, &host),
        Err(VerificationError::FileDigestMismatch { .. })
    ));
    std::fs::remove_dir_all(root).unwrap();
}

/// An activated release's stamp is what the host accepts on its next calls, so a shipped file it covers must be refused
/// the moment its bytes change: the stat the stamp recorded no longer describes the file, and the full verifier the
/// host then falls back to hashes the bytes and refuses them. The change alters the file's size as well as its bytes,
/// so a stamp taken in the same coarse timestamp tick cannot still match it.
#[cfg(unix)]
#[test]
fn a_changed_shipped_file_is_refused_through_the_stamp_path() {
    use fgos_distribution::verify::{
        verify_release_files_by_stamp, write_release_stamp, STAMP_FILE_NAME,
    };

    let (root, manifest) = fixture();
    // A staged release carries its own manifest, which is what makes it a release the stamp may describe.
    std::fs::write(root.join("manifest.json"), b"{}").unwrap();

    let files = verify_release_files(&root, &manifest).unwrap();
    // The stamp names the manifest digest the verifier recomputed beside the files, so the digest is the proof's and
    // never a caller's.
    let manifest_digest = files
        .manifest_digest()
        .expect("a staged release's proof carries its manifest digest")
        .to_string();
    write_release_stamp(&root, &files).unwrap();
    assert!(root.join(STAMP_FILE_NAME).is_file());
    verify_release_files_by_stamp(&root, &manifest, &manifest_digest)
        .expect("an untouched release is proved by the stamp alone");
    // A stamp taken for one manifest proves nothing about another.
    assert!(matches!(
        verify_release_files_by_stamp(&root, &manifest, "sha256:another-manifest"),
        Err(VerificationError::StampMismatch)
    ));

    std::fs::write(root.join(SHIPPED), b"shipped bytes, changed").unwrap();
    assert!(matches!(
        verify_release_files_by_stamp(&root, &manifest, &manifest_digest),
        Err(VerificationError::StampMismatch)
    ));
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::FileDigestMismatch { .. })
    ));

    std::fs::remove_dir_all(root).unwrap();
}
