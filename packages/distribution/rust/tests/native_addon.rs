use fgos_distribution::manifest::{
    native_addon_crate_checksums, ManifestFileEntry, NativeAddonComponent, ReleaseManifest,
};
use fgos_distribution::verify::{
    verify_release_files, verify_release_files_except_running, VerificationError,
};
use sha2::{Digest, Sha256};

fn fixture() -> (std::path::PathBuf, ReleaseManifest) {
    let root = std::env::temp_dir().join(format!(
        "fgos-addon-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("native")).unwrap();
    std::fs::write(root.join("native/fgos.node"), b"addon bytes").unwrap();
    let mut manifest: ReleaseManifest =
        serde_json::from_str(include_str!("goldens/release-manifest-minimal.json")).unwrap();
    let digest = format!("{:x}", Sha256::digest(b"addon bytes"));
    manifest.components.native_addon = Some(NativeAddonComponent {
        capabilities: vec!["git-wal-v1".into()],
        path: "native/fgos.node".into(),
        digest: digest.clone(),
        target: "linux-x64".into(),
        napi_version: 8,
        crate_checksums: native_addon_crate_checksums(),
    });
    manifest.files.push(ManifestFileEntry {
        path: "native/fgos.node".into(),
        digest: format!("sha256:{digest}"),
        kind: "file".into(),
        mode: "644".into(),
        class: "immutable-runtime".into(),
    });
    (root, manifest)
}

#[test]
fn native_addon_verifies_bytes_and_abi_and_locked_provenance() {
    let (root, manifest) = fixture();
    assert_eq!(native_addon_crate_checksums().len(), 3);
    manifest.validate_invariants().unwrap();
    verify_release_files(&root, &manifest).unwrap();
    for field in ["target", "napi", "checksum", "path", "digest", "unlisted"] {
        let mut bad = manifest.clone();
        let addon = bad.components.native_addon.as_mut().unwrap();
        match field {
            "target" => addon.target = "win32-x64".into(),
            "napi" => addon.napi_version = 9,
            "checksum" => addon.crate_checksums.clear(),
            "path" => addon.path = "../fgos.node".into(),
            "digest" => addon.digest = "0".repeat(64),
            "unlisted" => bad.files.clear(),
            _ => unreachable!(),
        }
        assert!(bad.validate_invariants().is_err(), "{field}");
        assert!(bad.validate_native_addon_invariant().is_err(), "{field}");
    }
    std::fs::write(root.join("native/fgos.node"), b"tampered").unwrap();
    // The addon's bytes are read once, by the full file verifier; the legacy node
    // check only accepts its proof.
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::FileDigestMismatch { .. })
    ));
    std::fs::remove_file(root.join("native/fgos.node")).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::MissingFile { .. })
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn native_addon_refuses_file_and_directory_symlinks() {
    let (root, manifest) = fixture();
    std::fs::rename(root.join("native/fgos.node"), root.join("real.node")).unwrap();
    std::os::unix::fs::symlink(root.join("real.node"), root.join("native/fgos.node")).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::SymlinkRefused { .. })
    ));
    std::fs::remove_file(root.join("native/fgos.node")).unwrap();
    std::fs::rename(root.join("real.node"), root.join("native/fgos.node")).unwrap();
    std::fs::rename(root.join("native"), root.join("real")).unwrap();
    std::os::unix::fs::symlink(root.join("real"), root.join("native")).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::SymlinkRefused { .. })
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn historical_release_without_addon_still_verifies() {
    let manifest: ReleaseManifest =
        serde_json::from_str(include_str!("goldens/release-manifest-minimal.json")).unwrap();
    manifest.validate_invariants().unwrap();
    manifest.validate_native_addon_invariant().unwrap();
}

#[test]
fn native_addon_accepts_cross_release_toolchain_attestation_but_rejects_bad_shape() {
    let (root, mut manifest) = fixture();
    let checksums = &mut manifest
        .components
        .native_addon
        .as_mut()
        .unwrap()
        .crate_checksums;
    *checksums = ["napi@99.0.0", "napi-build@99.1.0", "napi-derive@98.0.0"]
        .into_iter()
        .map(|name| (name.into(), "a".repeat(64)))
        .collect();
    manifest.validate_invariants().unwrap();
    manifest.validate_native_addon_invariant().unwrap();
    manifest
        .components
        .native_addon
        .as_mut()
        .unwrap()
        .crate_checksums
        .insert("napi@99.0.0".into(), "bad".into());
    assert!(manifest.validate_invariants().is_err());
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
    // boundaries that hash it, a tampered addon byte is still refused.
    std::fs::write(&host, b"tampered host").unwrap();
    verify_release_files_except_running(&root, &manifest, &host).unwrap();
    assert!(matches!(
        verify_release_files(&root, &manifest),
        Err(VerificationError::FileDigestMismatch { .. })
    ));
    std::fs::write(root.join("native/fgos.node"), b"tampered").unwrap();
    assert!(matches!(
        verify_release_files_except_running(&root, &manifest, &host),
        Err(VerificationError::FileDigestMismatch { .. })
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn git_addon_is_required_per_target_by_its_wal_claim() {
    use fgos_distribution::verify::require_git_addon;
    let (root, with_addon) = fixture();
    std::fs::remove_dir_all(root).unwrap();
    let mut bare = with_addon.clone();
    bare.components.native_addon = None;
    let target = |m: &ReleaseManifest, os: &str, claim: bool| {
        let mut m = m.clone();
        m.target.os = os.into();
        m.target.arch = "x64".into();
        m.capabilities.retain(|c| c != "git-wal-v1");
        if claim {
            m.capabilities.push("git-wal-v1".into());
        }
        m
    };
    assert!(
        require_git_addon(&target(&bare, "linux", false)).is_err(),
        "linux-x64 always needs the addon"
    );
    assert!(
        require_git_addon(&target(&bare, "windows", false)).is_ok(),
        "a windows release that makes no claim stays activatable"
    );
    let error = require_git_addon(&target(&bare, "windows", true))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("git-addon-missing: windows-x64"),
        "a windows claim needs the addon: {error}"
    );
    let mut without_capability = target(&with_addon, "windows", true);
    without_capability
        .components
        .native_addon
        .as_mut()
        .unwrap()
        .capabilities
        .clear();
    assert!(require_git_addon(&without_capability).is_err());
    assert!(require_git_addon(&target(&with_addon, "windows", true)).is_ok());
    assert!(require_git_addon(&target(&bare, "macos", true)).is_ok());

    // The addon is what the Node payload loads: a release whose payload is content ships no Node and is never
    // asked for one, on the target that otherwise always needs it.
    let mut content = target(&bare, "linux", true);
    content.schema_version = 2;
    content.components.legacy_node = None;
    content.components.payload = Some(fgos_distribution::manifest::ContentPayloadComponent {
        root: "share/fgos".into(),
        digest: "sha256:0".into(),
    });
    content.requires.node = None;
    content.validate_invariants().unwrap();
    assert!(require_git_addon(&content).is_ok());
}

/// An activated release's stamp is what the host accepts on its next calls, so the addon it covers must be refused
/// the moment its bytes change: the stat the stamp recorded no longer describes the file, and the full verifier the
/// host then falls back to hashes the bytes and refuses them. The change alters the file's size as well as its bytes,
/// so a stamp taken in the same coarse timestamp tick cannot still match it.
#[cfg(unix)]
#[test]
fn a_changed_addon_is_refused_through_the_stamp_path() {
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

    std::fs::write(root.join("native/fgos.node"), b"addon bytes, changed").unwrap();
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
