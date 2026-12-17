//! The payload locator of `apps/fgos`: finds and verifies the active release's payload root through its manifest
//! (never PATH or cwd), and appends the invocation record of a native call.

use fgos_distribution::manifest::{parse_manifest_str, ManifestReadError};
use fgos_distribution::verify::{
    recompute_artifact_digest, verify_payload, verify_payload_by_stamp,
    verify_release_files_by_stamp, verify_release_files_except_running, VerifiedPayload,
};
use fgos_distribution::ReleaseManifest;
use fgos_host_runtime::InvocationLifecycleRecord;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// The payload of the active release: its root directory, canonical, found only through the manifest's one payload
/// entry (`ReleaseManifest::payload`). What the host reads from the release (skills, docs, contracts, the shell
/// integration script) is found as `root/<its path>`, never by PATH or cwd.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload {
    pub root: PathBuf,
    /// The release manifest's `requires.node`: only a version 1 release declares one.
    pub requires_node: Option<String>,
    /// Each domain pack the release ships (`entries.packs`) with its binary's path. Every binary is a `files[]`
    /// entry of the manifest verified here, so the pack lane runs it without reading the manifest again.
    pub packs: std::collections::BTreeMap<String, PathBuf>,
}

/// The active release's payload, verified.
///
/// The active release is found from `FGOS_ACTIVE_RELEASE_PATH`/`FGOS_ACTIVE_MANIFEST_PATH` (what
/// `scripts/run-rust-dev-host.mjs` and a release shim set), else from the running binary's own install location
/// (`<release>/bin/fgos`, or a checkout's build output beside its `dev-manifest.json`): never PATH, cwd or a fixed
/// path.
///
/// The release is verified once per host process (the answer, a refusal included, is kept), and activation stamped
/// what its own full verification saw, so a host process checks the declared files' stats instead of re-reading the
/// whole release: a real release is 931 files and about 0.19 s. A release no stamp describes is still hashed here,
/// and this process then writes nothing: only activation stamps a tree.
pub fn resolve_payload() -> Result<Payload, String> {
    static VERIFIED: std::sync::OnceLock<Result<Payload, String>> = std::sync::OnceLock::new();
    VERIFIED.get_or_init(verify_active_release).clone()
}

fn verify_active_release() -> Result<Payload, String> {
    let active_release_path = if let Ok(p) = env::var("FGOS_ACTIVE_RELEASE_PATH") {
        PathBuf::from(p)
    } else {
        let exe = env::current_exe()
            .map_err(|e| format!("cannot determine current executable path: {}", e))?;
        let real_exe = fs::canonicalize(&exe).unwrap_or(exe);
        let candidate_dev = real_exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf());
        let candidate_rel = real_exe
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf());

        if let Some(dev_root) = candidate_dev.as_ref().filter(|p| {
            p.join("target").join("dev-manifest.json").exists() || p.join("manifest.json").exists()
        }) {
            dev_root.clone()
        } else if let Some(rel_root) = candidate_rel
            .as_ref()
            .filter(|p| p.join("manifest.json").exists())
        {
            rel_root.clone()
        } else {
            return Err(
                "FGOS_ACTIVE_RELEASE_PATH is not set and no release manifest sits beside this binary"
                    .to_string(),
            );
        }
    };

    let manifest_path = if let Ok(m) = env::var("FGOS_ACTIVE_MANIFEST_PATH") {
        PathBuf::from(m)
    } else {
        let default_manifest = Path::new(&active_release_path).join("manifest.json");
        if default_manifest.exists() {
            default_manifest
        } else {
            let dev_manifest = Path::new(&active_release_path)
                .join("target")
                .join("dev-manifest.json");
            if dev_manifest.exists() {
                dev_manifest
            } else {
                return Err(format!(
                    "manifest not found at '{}' or '{}'",
                    default_manifest.display(),
                    dev_manifest.display()
                ));
            }
        }
    };

    let manifest_bytes = fs::read(&manifest_path).map_err(|e| {
        format!(
            "failed to read manifest at '{}': {}",
            manifest_path.display(),
            e
        )
    })?;

    let manifest = String::from_utf8(manifest_bytes)
        .map_err(|e| ManifestReadError::Json(serde::de::Error::custom(e)))
        .and_then(|text| parse_manifest_str(&text))
        .map_err(|error| match error {
            ManifestReadError::InvalidInvariant(invariant) => format!("manifest {invariant}"),
            other => format!(
                "failed to parse manifest at '{}': {}",
                manifest_path.display(),
                other
            ),
        })?;

    let manifest_digest = recompute_artifact_digest(&manifest_path)
        .map_err(|err| format!("manifest verification failed: {}", err))?;
    let running = env::current_exe()
        .map_err(|e| format!("cannot determine current executable path: {}", e))?;
    let release_root = Path::new(&active_release_path);
    // Activation leaves a stamp beside the release's manifest recording what its own full verification saw: the
    // declared files are accepted on those stats instead of being re-hashed on every host call. Anything the stamp
    // cannot prove falls back to hashing the whole release, so a refusal is exactly the refusal it always was, and
    // nothing here writes into the release directory.
    let verified = match accept_on_stamp(release_root, &manifest, &manifest_digest) {
        Some(verified) => verified,
        None => accept_by_hash(release_root, &manifest, &running)?,
    };
    let packs = manifest
        .pack_files()
        .map_err(|invariant| format!("manifest {invariant}"))?
        .into_iter()
        .map(|(name, file)| (name.to_owned(), release_root.join(&file.path)))
        .collect();
    Ok(Payload {
        root: verified.root,
        requires_node: manifest.requires.node.clone(),
        packs,
    })
}

/// The payload of a release proved by the stamp beside it — every declared file's stat still matches — or `None`
/// when the stamp cannot prove it and the caller has to hash.
fn accept_on_stamp(
    release_root: &Path,
    manifest: &ReleaseManifest,
    manifest_digest: &str,
) -> Option<VerifiedPayload> {
    let files = verify_release_files_by_stamp(release_root, manifest, manifest_digest).ok()?;
    verify_payload_by_stamp(release_root, manifest, files).ok()
}

/// The payload of a release proved by hashing every declared file: the path for a release activation stamped
/// nothing for, or whose stamp no longer describes it. Nothing is written — only activation stamps a release, so a
/// host that hashed one leaves it exactly as it found it and the next call pays the same — and a refusal comes back
/// as the message it always was.
fn accept_by_hash(
    release_root: &Path,
    manifest: &ReleaseManifest,
    running: &Path,
) -> Result<VerifiedPayload, String> {
    let files = verify_release_files_except_running(release_root, manifest, running)
        .map_err(|err| format!("manifest file verification failed: {}", err))?;
    let verified =
        verify_payload(release_root, manifest, files).map_err(|err| format!("{}", err))?;
    Ok(verified.payload)
}

/// Appends exactly one JSON-lines record to `FGOS_INVOCATION_RECORD_PATH` when set.
pub fn emit_invocation_record(record: &InvocationLifecycleRecord) {
    if let Ok(path) = env::var("FGOS_INVOCATION_RECORD_PATH") {
        if !path.is_empty() {
            if let Some(parent) = Path::new(&path).parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(line) = serde_json::to_string(record) {
                use std::io::Write;
                if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(&path) {
                    let _ = writeln!(file, "{}", line);
                }
            }
        }
    }
}
