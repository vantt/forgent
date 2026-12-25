//! Network-free coverage of the verified release download: a `file://`
//! asset base for the happy path and the refusals.

use fgos_distribution::fetch::{
    fetch_release, fetch_url, DownloadEndpoint, FetchError, MAX_CHECKSUMS_BYTES,
};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const TARGET: &str = "x86_64-unknown-linux-gnu";

fn fresh_dir(name: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join("fgos-work")
        .join(format!("fetch-download-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn asset_name(tag: &str) -> String {
    format!("fgos-{tag}-{TARGET}.tar.gz")
}

/// Writes `<dir>/<asset>` and a SHA256SUMS whose entry is `sums_hash`
/// (or no entry at all when `None`).
fn write_release(dir: &Path, tag: &str, payload: &[u8], sums_hash: Option<String>) {
    let asset = asset_name(tag);
    std::fs::write(dir.join(&asset), payload).unwrap();
    let sums = match sums_hash {
        Some(h) => format!("{h}  {asset}\n"),
        None => format!("{}  some-other-asset.tar.gz\n", sha256_hex(b"other")),
    };
    std::fs::write(dir.join("SHA256SUMS"), sums).unwrap();
}

/// A `file://` URL for a local directory. Windows paths have a drive and backslashes, which a
/// URL spells `file:///C:/dir`; the transport gate refuses a raw backslash on purpose.
fn file_url(dir: &Path) -> String {
    let path = dir.display().to_string().replace('\\', "/");
    if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    }
}

fn file_endpoint(dir: &Path) -> DownloadEndpoint {
    DownloadEndpoint {
        asset_base_url: Some(file_url(dir)),
        target: Some(TARGET.to_string()),
    }
}

#[test]
fn downloads_exact_tag_and_verifies_checksum() {
    let dir = fresh_dir("ok");
    let payload = b"release-bytes";
    write_release(&dir, "v1.2.3-rc.1", payload, Some(sha256_hex(payload)));

    let downloaded = fetch_release(&file_endpoint(&dir), Some("v1.2.3-rc.1")).unwrap();
    assert_eq!(std::fs::read(&downloaded.tarball).unwrap(), payload);
    assert!(downloaded.origin.contains("v1.2.3-rc.1"));

    let scratch = downloaded.tarball.parent().unwrap().to_path_buf();
    assert!(scratch.exists());
    drop(downloaded);
    assert!(!scratch.exists(), "scratch copy must be removed on drop");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn checksum_mismatch_is_refused() {
    let dir = fresh_dir("mismatch");
    write_release(&dir, "v1", b"tampered", Some(sha256_hex(b"original")));

    let err = fetch_release(&file_endpoint(&dir), Some("v1")).unwrap_err();
    assert!(matches!(err, FetchError::ChecksumMismatch { .. }), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn missing_checksum_entry_is_refused() {
    let dir = fresh_dir("missing");
    write_release(&dir, "v1", b"payload", None);

    let err = fetch_release(&file_endpoint(&dir), Some("v1")).unwrap_err();
    assert!(matches!(err, FetchError::ChecksumMissing { .. }), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn missing_checksums_file_is_refused() {
    let dir = fresh_dir("nosums");
    write_release(&dir, "v1", b"payload", Some(sha256_hex(b"payload")));
    std::fs::remove_file(dir.join("SHA256SUMS")).unwrap();

    let err = fetch_release(&file_endpoint(&dir), Some("v1")).unwrap_err();
    assert!(matches!(err, FetchError::Download { .. }), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn plain_http_to_a_non_loopback_host_is_refused_before_any_request() {
    for url in ["http://192.0.2.1/a.tar.gz", "http://example.com/a.tar.gz"] {
        let err = fetch_url(url).unwrap_err();
        assert!(matches!(err, FetchError::InsecureUrl(_)), "{url}: {err}");
    }
    let endpoint = DownloadEndpoint {
        asset_base_url: Some("http://192.0.2.1/assets".to_string()),
        target: Some(TARGET.to_string()),
    };
    let err = fetch_release(&endpoint, Some("v1")).unwrap_err();
    assert!(matches!(err, FetchError::InsecureUrl(_)), "{err}");
}

#[test]
fn a_checksums_file_listing_the_asset_twice_is_refused() {
    let dir = fresh_dir("twice");
    let payload = b"payload";
    write_release(&dir, "v1", payload, Some(sha256_hex(payload)));
    let asset = asset_name("v1");
    std::fs::write(
        dir.join("SHA256SUMS"),
        format!("{0}  {1}\n{0}  {1}\n", sha256_hex(payload), asset),
    )
    .unwrap();

    let err = fetch_release(&file_endpoint(&dir), Some("v1")).unwrap_err();
    assert!(matches!(err, FetchError::ChecksumAmbiguous { .. }), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_oversized_checksums_file_is_refused() {
    let dir = fresh_dir("bigsums");
    let payload = b"payload";
    write_release(&dir, "v1", payload, Some(sha256_hex(payload)));
    std::fs::write(
        dir.join("SHA256SUMS"),
        vec![b'x'; MAX_CHECKSUMS_BYTES as usize + 1],
    )
    .unwrap();

    let err = fetch_release(&file_endpoint(&dir), Some("v1")).unwrap_err();
    assert!(matches!(err, FetchError::TooLarge { .. }), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unsupported_target_is_refused_before_any_download() {
    let endpoint = DownloadEndpoint {
        asset_base_url: Some("file:///nonexistent".to_string()),
        target: Some("aarch64-apple-darwin".to_string()),
    };
    let err = fetch_release(&endpoint, Some("v1")).unwrap_err();
    assert!(matches!(err, FetchError::UnsupportedTarget { .. }), "{err}");
}

#[test]
fn explicit_url_needs_a_sibling_checksum_entry() {
    let dir = fresh_dir("url");
    let payload = b"custom-build";
    std::fs::write(dir.join("custom.tar.gz"), payload).unwrap();
    std::fs::write(
        dir.join("SHA256SUMS"),
        format!("{}  custom.tar.gz\n", sha256_hex(payload)),
    )
    .unwrap();

    let url = format!("{}/custom.tar.gz", file_url(&dir));
    let downloaded = fetch_url(&url).unwrap();
    assert_eq!(std::fs::read(&downloaded.tarball).unwrap(), payload);
    drop(downloaded);

    std::fs::write(
        dir.join("SHA256SUMS"),
        format!("{}  custom.tar.gz\n", sha256_hex(b"different")),
    )
    .unwrap();
    let err = fetch_url(&url).unwrap_err();
    assert!(matches!(err, FetchError::ChecksumMismatch { .. }), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `FGCTL_ASSET_BASE_URL` names an asset directory, never a repository, so the
/// latest release cannot be looked up there.
#[test]
fn an_asset_base_with_no_version_is_refused_naming_fgctl_version() {
    let endpoint = DownloadEndpoint {
        asset_base_url: Some("https://mirror.example/assets".to_string()),
        target: Some(TARGET.to_string()),
    };
    let err = fetch_release(&endpoint, None).unwrap_err();
    assert!(matches!(err, FetchError::BaseNeedsVersion { .. }), "{err}");
    assert!(err.to_string().contains("FGCTL_VERSION"));
}
