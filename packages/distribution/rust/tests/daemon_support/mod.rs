//! What the daemon tests share: the built `fgosd` and stand-in host, and releases that ship them.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use fgos_distribution::daemon_install::Release;
use fgos_distribution::to_canonical_json;
use sha2::{Digest, Sha256};

pub const EXE: &str = std::env::consts::EXE_SUFFIX;

/// The built `fgosd` and the stand-in release host of the daemon's crate: beside this test where they were
/// carried there (a machine without cargo), else built now.
pub fn built() -> &'static (Vec<u8>, Vec<u8>) {
    static BUILT: OnceLock<(Vec<u8>, Vec<u8>)> = OnceLock::new();
    BUILT.get_or_init(|| {
        let names = ["fgosd", "fixture-fgosd-stand-in"];
        let beside = std::env::current_exe().unwrap();
        let beside = names.map(|name| beside.with_file_name(format!("{name}{EXE}")));
        if beside.iter().all(|path| path.is_file()) {
            let [daemon, stand_in] = beside.map(|path| std::fs::read(path).unwrap());
            return (daemon, stand_in);
        }
        let out = Command::new(env!("CARGO"))
            .args(["build", "--locked", "-p", "fgos-fgosd", "--bins"])
            .arg("--message-format=json")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .stderr(Stdio::inherit())
            .output()
            .unwrap();
        assert!(out.status.success(), "fgosd does not build");
        let text = String::from_utf8(out.stdout).unwrap();
        let [daemon, stand_in] = names.map(|name| {
            let path = text
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .filter(|message| message["target"]["name"] == name)
                .find_map(|message| message["executable"].as_str().map(PathBuf::from))
                .unwrap_or_else(|| panic!("no binary {name}"));
            std::fs::read(path).unwrap()
        });
        (daemon, stand_in)
    })
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// Other bytes that run the same.
pub fn build(tag: &str) -> Vec<u8> {
    let mut bytes = built().0.clone();
    bytes.extend_from_slice(tag.as_bytes());
    bytes
}

pub fn at(hour: u8) -> String {
    format!("2026-01-01T{hour:02}:00:00.000Z")
}

/// The manifest of a release whose `fgosd` has the digest `daemon`, or that ships none, with `message-bus` at `bus`.
fn manifest(
    daemon: Option<&str>,
    bus: Option<&str>,
    created: Option<&str>,
) -> (serde_json::Value, String) {
    let mut manifest = serde_json::json!({
        "schemaVersion": 1,
        "target": { "os": "linux", "arch": "x64" },
        "entries": { "fgos": "bin/fgos" },
        "components": {
            "legacyNode": { "root": "libexec/legacy-node", "entry": "bin/fgos.mjs", "digest": "sha256:0" }
        },
        "requires": {},
        "files": []
    });
    if let Some(digest_of) = daemon {
        manifest["entries"]["fgosd"] = "bin/fgosd".into();
        manifest["files"] = serde_json::json!([{
            "path": "bin/fgosd", "kind": "file", "digest": digest_of,
            "mode": "755", "class": "immutable-entry"
        }]);
    }
    if let Some(bus) = bus {
        manifest["entries"]["messageBus"] = "bin/fgos-message-bus".into();
        manifest["files"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "path": "bin/fgos-message-bus", "kind": "file", "digest": bus,
                "mode": "755", "class": "immutable-entry"
            }));
    }
    if let Some(created) = created {
        manifest["createdAt"] = created.into();
    }
    let artifact_digest = sha256(to_canonical_json(&manifest).as_bytes());
    manifest["artifactDigest"] = artifact_digest.clone().into();
    (manifest, artifact_digest)
}

/// A release under `under` shipping `bytes` as its `fgosd`, built at `created`.
pub fn release(under: &Path, bytes: &[u8], created: Option<&str>) -> Release {
    release_with(under, bytes, None, created)
}

/// The same, shipping `bus` as its `fgos-message-bus` too.
pub fn release_with(
    under: &Path,
    bytes: &[u8],
    bus: Option<&[u8]>,
    created: Option<&str>,
) -> Release {
    let digest_of = sha256(bytes);
    let bus_digest = bus.map(sha256);
    let tag = bus_digest.as_deref().map_or("", |d| &d[7..19]);
    let time = created.unwrap_or("none").replace(':', "-");
    let dir = under.join(format!("{}-{tag}{time}", &digest_of[7..19]));
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    std::fs::write(dir.join("bin/fgosd"), bytes).unwrap();
    if let Some(bus) = bus {
        std::fs::write(dir.join("bin/fgos-message-bus"), bus).unwrap();
    }
    let (manifest, artifact_digest) = manifest(Some(&digest_of), bus_digest.as_deref(), created);
    std::fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
    Release {
        dir,
        artifact_digest,
    }
}

/// Writes `bytes` as a program that can be started.
fn install(to: &Path, bytes: &[u8]) {
    #[cfg(unix)]
    fgos_process::test_support::install_script(to, bytes);
    #[cfg(windows)]
    std::fs::write(to, bytes).unwrap();
}

/// Makes `project` name a ready release under `releases` that ships `fgosd` and whose host is the stand-in.
pub fn activate(releases: &Path, project: &Path, daemon: &[u8]) {
    activate_release(releases, project, "c", Some(daemon));
}

/// As [`activate`], for a release from before the daemon: it ships none.
#[allow(dead_code)] // the install cases alone use it
pub fn activate_older(releases: &Path, project: &Path) {
    activate_release(releases, project, "b", None);
}

fn activate_release(releases: &Path, project: &Path, hex: &str, daemon: Option<&[u8]>) {
    let digest = hex.repeat(64);
    let name = if cfg!(windows) {
        format!("sha256-{digest}")
    } else {
        format!("sha256:{digest}")
    };
    let dir = releases.join(name);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    let host = dir.join("bin").join(format!("fgos{EXE}"));
    if !host.exists() {
        install(&host, &built().1);
    }
    let (manifest, _) = manifest(daemon.map(sha256).as_deref(), None, None);
    std::fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
    std::fs::create_dir_all(project.join(".fgos/installation")).unwrap();
    let activation =
        serde_json::json!({ "status": "ready", "artifactDigest": format!("sha256:{digest}") });
    std::fs::write(
        project.join(".fgos/installation/activation.json"),
        activation.to_string(),
    )
    .unwrap();
}
