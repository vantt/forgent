//! Manifest digest recomputation and per-file verification.
//!
//! Matches `docs/platform/packaging-distribution/contracts/release-manifest.md#canonical-release-tree-rules`.

use crate::canonical::{canonicalize_manifest_files, CanonicalError};
use crate::manifest::{read_manifest_from_path, Payload, ReleaseManifest};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum VerificationError {
    #[error("manifest digest mismatch: declared {declared}, recomputed {recomputed}")]
    ManifestDigestMismatch {
        declared: String,
        recomputed: String,
    },
    #[error("missing file: {path}")]
    MissingFile { path: String },
    #[error("file digest mismatch for {path}: declared {declared}, actual {actual}")]
    FileDigestMismatch {
        path: String,
        declared: String,
        actual: String,
    },
    #[error(
        "manifest components.legacyNode.digest mismatch: declared {declared}, actual {actual}"
    )]
    LegacyNodeDigestMismatch {
        path: String,
        declared: String,
        actual: String,
    },
    #[error("manifest components.payload.digest mismatch: declared {declared}, actual {actual}")]
    PayloadDigestMismatch { declared: String, actual: String },
    #[error("manifest components.payload.root is not a directory: {path}")]
    PayloadRootNotDirectory { path: String },
    #[error("symlink refused in release files on disk: {path}")]
    SymlinkRefused { path: String },
    #[error("manifest is not a JSON object")]
    InvalidManifestStructure,
    #[error("canonicalization error: {0}")]
    Canonical(#[from] CanonicalError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// A stat taken before hashing a file no longer described it after the read: the file changed under the
    /// verifier, so the digest just computed proves bytes that are no longer on disk.
    #[error("file changed while it was being verified: {path}")]
    FileChangedWhileVerifying { path: String },
    /// The stamp beside the release does not describe this release now. The caller hashes instead, so this is
    /// never a refusal of its own.
    #[error("activation stamp does not describe this release")]
    StampMismatch,
    /// There is no stamp to check: this tree is not a staged release, or this platform keeps no change time a
    /// user cannot set back, so a stat proves nothing about a file's bytes.
    #[error("this release cannot be verified by an activation stamp")]
    StampUnavailable,
    #[error("activation stamp could not be written: {0}")]
    StampUnwritable(String),
}

/// Deterministic, key-sorted canonical JSON serializer matching RFC 8785 / JCS.
pub fn to_canonical_json(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(b) => {
            if *b {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => serde_json::to_string(s).unwrap(),
        serde_json::Value::Array(arr) => {
            let elems: Vec<String> = arr.iter().map(to_canonical_json).collect();
            format!("[{}]", elems.join(","))
        }
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let pairs: Vec<String> = keys
                .into_iter()
                .map(|k| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(k).unwrap(),
                        to_canonical_json(&map[k])
                    )
                })
                .collect();
            format!("{{{}}}", pairs.join(","))
        }
    }
}

/// Recomputes artifactDigest from a manifest.json file path by parsing as JSON,
/// removing artifactDigest, and running pure Rust SHA-256 over its canonical JSON representation.
pub fn recompute_artifact_digest(manifest_path: &Path) -> Result<String, VerificationError> {
    let raw = std::fs::read_to_string(manifest_path)?;
    let mut val: serde_json::Value = serde_json::from_str(&raw)?;

    let declared = val
        .get("artifactDigest")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    if let Some(map) = val.as_object_mut() {
        map.remove("artifactDigest");
    } else {
        return Err(VerificationError::InvalidManifestStructure);
    }

    let canonical = to_canonical_json(&val);
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    let recomputed = format!("sha256:{:x}", hasher.finalize());

    if let Some(dec) = declared {
        if dec != recomputed {
            return Err(VerificationError::ManifestDigestMismatch {
                declared: dec,
                recomputed,
            });
        }
    }

    Ok(recomputed)
}

/// Proof that the release's declared files were verified — by their bytes, or by a stamp that still describes
/// every one of them — and the stat the verifier saw of each. Only the file verifiers construct it, and
/// `verify_payload` takes it, so a caller cannot reach the payload check without proving the files
/// first. The stat rows are what the stamp writer records, so a stamp only ever describes what a verifier saw.
#[derive(Debug, Default)]
pub struct FilesVerified {
    /// The manifest digest this proof was accepted under: the hashing verifiers recompute it from the manifest the
    /// release carries beside the files, which also checks its `artifactDigest`, and the stamp verifier matched it
    /// to the stamp's before trusting a row. `None` in the two cases a stamp may not describe: a tree that carries
    /// no manifest of its own, and a proof taken with one declared file's bytes unread. It travels inside the proof
    /// so a stamp can only name a manifest some verifier accepted every one of these files under.
    manifest_digest: Option<String>,
    observed: Vec<StampedFile>,
}

impl FilesVerified {
    /// The manifest digest this proof was accepted under, when the release carried a manifest of its own.
    pub fn manifest_digest(&self) -> Option<&str> {
        self.manifest_digest.as_deref()
    }
}

/// Per-file verifier re-hashing each `files[]` entry's bytes at its declared path
/// under the release root and comparing to its declared `digest`.
///
/// Refuses any symlink path component along the declared path (including in-root
/// directory symlinks), preserves canonical manifest path policy, and enforces
/// release-root containment.
/// Returns typed errors distinguishing a specific file's digest mismatch and a missing file.
pub fn verify_release_files(
    release_root: &Path,
    manifest: &ReleaseManifest,
) -> Result<FilesVerified, VerificationError> {
    verify_files(release_root, manifest, None)
}

/// Same as [`verify_release_files`], except the entry that resolves to `running`
/// (the executable doing the verifying) is checked for containment and symlinks
/// but its bytes are not re-hashed: a binary cannot vouch for itself, and the
/// stage, activation and admission boundaries already hash it. Its proof therefore says nothing about that one
/// row, so it names no manifest digest at all and [`write_release_stamp`] refuses it: only a verification that
/// read every declared file can be stamped. This is the proof a running host's own payload check uses, which
/// never stamps.
pub fn verify_release_files_except_running(
    release_root: &Path,
    manifest: &ReleaseManifest,
    running: &Path,
) -> Result<FilesVerified, VerificationError> {
    let running = std::fs::canonicalize(running).ok();
    verify_files(release_root, manifest, running.as_deref())
}

/// The real path of one declared path under `release_root`, after the rules every verifier applies: no symlink
/// path component, release-root containment, and the path exists. Reads no byte of the file.
///
/// A `.`, an empty or a `..` segment is skipped, as both the file verifier and the payload check always did.
/// No caller reaches here with a `..`: [`canonicalize_manifest_files`] refuses one in a `files[]` path, and
/// `validate_relative_component_path` (run by the payload check in [`payload_paths`]) refuses one, and an
/// absolute path, in the payload entry's `root` and `entry`. Containment is checked below regardless, so the skip
/// is defence in depth, never the rule that keeps a declared path inside the release root.
fn resolve_declared(
    release_root: &Path,
    declared: &str,
    normalized: &str,
    real_root: Option<&Path>,
) -> Result<PathBuf, VerificationError> {
    let mut current = release_root.to_path_buf();

    for seg in normalized.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            continue;
        }
        current.push(seg);
        let meta = match std::fs::symlink_metadata(&current) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(VerificationError::MissingFile {
                    path: declared.to_string(),
                });
            }
            Err(e) => return Err(VerificationError::Io(e)),
        };
        if meta.file_type().is_symlink() {
            return Err(VerificationError::SymlinkRefused {
                path: declared.to_string(),
            });
        }
    }

    let real_path = current.canonicalize()?;
    if let Some(real_root) = real_root {
        if !real_path.starts_with(real_root) {
            return Err(VerificationError::Canonical(CanonicalError::PathTraversal(
                declared.to_string(),
            )));
        }
    }
    Ok(real_path)
}

fn verify_files(
    release_root: &Path,
    manifest: &ReleaseManifest,
    running: Option<&Path>,
) -> Result<FilesVerified, VerificationError> {
    // Recomputed on every path, because it checks the manifest's own `artifactDigest`; only a proof that read
    // every declared file carries it into a stamp.
    let staged_manifest_digest = staged_manifest_digest(release_root)?;
    let canonical_entries = canonicalize_manifest_files(manifest)?;

    let release_root_canonical = if release_root.exists() {
        Some(release_root.canonicalize()?)
    } else {
        None
    };

    let mut observed = Vec::with_capacity(canonical_entries.len());
    let mut unread_row = false;

    for canonical in &canonical_entries {
        let entry = &canonical.original;
        let real_path = resolve_declared(
            release_root,
            &entry.path,
            &canonical.normalized_path,
            release_root_canonical.as_deref(),
        )?;

        let before = observed_stat(
            &std::fs::symlink_metadata(&real_path)?,
            &canonical.normalized_path,
        );

        if running.is_some_and(|running| real_path == running) {
            // Not re-hashed, and so never stamped: the row is kept because the caller's payload check compares
            // it against the stat it sees, but the proof loses its manifest digest below and the stamp writer
            // refuses it. A stamp describes every declared file, and this one was not read.
            unread_row = true;
            observed.push(before);
            continue;
        }

        let bytes = std::fs::read(&real_path)?;
        // A file that changed between the stat and the read would leave the digest proving bytes that are no
        // longer on disk, and the stamp would then attest the change. Refuse instead of accepting either.
        if observed_stat(
            &std::fs::symlink_metadata(&real_path)?,
            &canonical.normalized_path,
        ) != before
        {
            return Err(VerificationError::FileChangedWhileVerifying {
                path: entry.path.clone(),
            });
        }
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let actual = format!("sha256:{:x}", hasher.finalize());

        if actual != entry.digest {
            return Err(VerificationError::FileDigestMismatch {
                path: entry.path.clone(),
                declared: entry.digest.clone(),
                actual,
            });
        }
        observed.push(before);
    }

    Ok(FilesVerified {
        // A proof that left one declared file's bytes unread cannot stand for the release a stamp describes, so it
        // names no manifest digest and `write_release_stamp` refuses it by construction.
        manifest_digest: if unread_row {
            None
        } else {
            staged_manifest_digest
        },
        observed,
    })
}

/// The record an activated release carries beside its own manifest: what the verifier saw of every declared
/// file when it last hashed them.
pub const STAMP_FILE_NAME: &str = "activation-stamp.json";

const STAMP_SCHEMA_VERSION: u32 = 1;

/// One declared file as a verifier saw it. `ctime` is the field that carries the weight: a user cannot set it
/// back, so bytes changed after verification always change this row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StampedFile {
    pub path: String,
    pub size: u64,
    pub inode: u64,
    pub mtime_ns: i128,
    pub ctime_ns: i128,
}

/// What a release's stamp records: the manifest it was taken for, and every declared file's stat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseStamp {
    pub schema_version: u32,
    pub manifest_digest: String,
    pub files: Vec<StampedFile>,
}

/// Whether this platform keeps a change time a user cannot set back. Only there does a stat prove the bytes a
/// verifier hashed, so only there is a stamp written or trusted; elsewhere every call hashes as before.
const fn stamps_are_proof() -> bool {
    cfg!(unix)
}

/// One instant as whole nanoseconds since the epoch, so a stamp compares exactly what the filesystem records.
#[cfg(unix)]
fn nanoseconds(seconds: i64, nanos: i64) -> i128 {
    i128::from(seconds) * 1_000_000_000 + i128::from(nanos)
}

#[cfg(unix)]
fn observed_stat(meta: &std::fs::Metadata, path: &str) -> StampedFile {
    use std::os::unix::fs::MetadataExt;
    StampedFile {
        path: path.to_string(),
        size: meta.len(),
        inode: meta.ino(),
        mtime_ns: nanoseconds(meta.mtime(), meta.mtime_nsec()),
        ctime_ns: nanoseconds(meta.ctime(), meta.ctime_nsec()),
    }
}

#[cfg(not(unix))]
fn observed_stat(meta: &std::fs::Metadata, path: &str) -> StampedFile {
    StampedFile {
        path: path.to_string(),
        size: meta.len(),
        inode: 0,
        mtime_ns: 0,
        ctime_ns: 0,
    }
}

/// Where a staged release keeps its stamp, or `None` for a tree that is not one: a dev host's checkout has no
/// `manifest.json` of its own, so it is never stamped and never trusted on a stamp.
pub fn stamp_path(release_root: &Path) -> Option<PathBuf> {
    release_root
        .join("manifest.json")
        .is_file()
        .then(|| release_root.join(STAMP_FILE_NAME))
}

/// The digest of the manifest the release carries beside its own files, recomputed here so the `artifactDigest` it
/// declares is checked too: `Some` for a staged release, `None` for a tree with no manifest of its own (a dev
/// checkout), which a stamp never describes.
fn staged_manifest_digest(release_root: &Path) -> Result<Option<String>, VerificationError> {
    let manifest_path = release_root.join("manifest.json");
    if !manifest_path.is_file() {
        return Ok(None);
    }
    recompute_artifact_digest(&manifest_path).map(Some)
}

/// Records what the verifier just saw of every declared file, beside the release, so the calls after this one
/// can accept the release on those stats instead of re-reading it.
///
/// Activation is the only writer: a running host reads a stamp and hashes the whole release when it is missing or
/// disagrees, and never writes into a release directory. The proof decides both what a stamp may say and whether
/// there is a stamp to write at all — it carries the manifest digest it was taken under, so a stamp cannot name a
/// manifest no verifier accepted these files under, and it is `None` for a tree that carries no manifest of its own.
pub fn write_release_stamp(
    release_root: &Path,
    files: &FilesVerified,
) -> Result<(), VerificationError> {
    if !stamps_are_proof() {
        return Err(VerificationError::StampUnavailable);
    }
    let Some(manifest_digest) = files.manifest_digest() else {
        return Err(VerificationError::StampUnavailable);
    };
    let stamp = ReleaseStamp {
        schema_version: STAMP_SCHEMA_VERSION,
        manifest_digest: manifest_digest.to_string(),
        files: files.observed.clone(),
    };
    let bytes = serde_json::to_vec_pretty(&stamp)?;
    fgos_durable_file::replace_durably(release_root, STAMP_FILE_NAME, &bytes)
        .map_err(|error| VerificationError::StampUnwritable(error.to_string()))?;
    Ok(())
}

/// The declared files proved by the release's own stamp instead of by re-reading them: same rules, same order,
/// no byte read. Any disagreement is a [`VerificationError::StampMismatch`], which the caller answers by
/// hashing, so a release this refuses is refused by the hashing verifier with its own precise error.
pub fn verify_release_files_by_stamp(
    release_root: &Path,
    manifest: &ReleaseManifest,
    manifest_digest: &str,
) -> Result<FilesVerified, VerificationError> {
    if !stamps_are_proof() || stamp_path(release_root).is_none() {
        return Err(VerificationError::StampUnavailable);
    }
    let stamp: ReleaseStamp =
        serde_json::from_slice(&std::fs::read(release_root.join(STAMP_FILE_NAME))?)
            .map_err(|_| VerificationError::StampMismatch)?;
    if stamp.schema_version != STAMP_SCHEMA_VERSION || stamp.manifest_digest != manifest_digest {
        return Err(VerificationError::StampMismatch);
    }

    let canonical_entries = canonicalize_manifest_files(manifest)?;
    if stamp.files.len() != canonical_entries.len() {
        return Err(VerificationError::StampMismatch);
    }
    let release_root_canonical = release_root.canonicalize()?;

    let mut observed = Vec::with_capacity(canonical_entries.len());
    for (canonical, stamped) in canonical_entries.iter().zip(&stamp.files) {
        if stamped.path != canonical.normalized_path {
            return Err(VerificationError::StampMismatch);
        }
        let real_path = resolve_declared(
            release_root,
            &canonical.original.path,
            &canonical.normalized_path,
            Some(&release_root_canonical),
        )?;
        let now = observed_stat(
            &std::fs::symlink_metadata(&real_path)?,
            &canonical.normalized_path,
        );
        if now != *stamped {
            return Err(VerificationError::StampMismatch);
        }
        observed.push(now);
    }

    Ok(FilesVerified {
        manifest_digest: Some(manifest_digest.to_string()),
        observed,
    })
}

/// Activation admission for the Git WAL capability, independent of the
/// installed target OS. A linux-x64 release must carry the native addon with
/// `git-wal-v1`; a windows-x64 release must too when it claims `git-wal-v1`
/// (the claim is what makes the controller place the fence and open the WAL),
/// and one that makes no claim stays activatable. The addon is what the Node
/// payload loads, so a content payload release, which ships no Node, is never
/// asked for one.
pub fn require_git_addon(manifest: &ReleaseManifest) -> Result<(), VerificationError> {
    if matches!(manifest.payload(), Ok(Payload::Content(_))) {
        return Ok(());
    }
    let os = manifest.target.os.as_str();
    let claims_wal = manifest.capabilities.iter().any(|c| c == "git-wal-v1");
    let required = matches!(manifest.target.arch.as_str(), "x64" | "x86_64")
        && (os == "linux" || (os == "windows" && claims_wal));
    if required
        && manifest
            .components
            .native_addon
            .as_ref()
            .is_none_or(|a| !a.capabilities.iter().any(|c| c == "git-wal-v1"))
    {
        let tag = manifest
            .release_version
            .as_deref()
            .unwrap_or("<release tag>");
        let script = if os == "windows" {
            "install.ps1"
        } else {
            "install.sh"
        };
        return Err(VerificationError::Canonical(
            CanonicalError::MalformedSegment(format!(
                "git-addon-missing: {os}-x64 requires components.nativeAddon with git-wal-v1; this release is older than the git-wal-v1 addon and is not activated. Next: to activate this older release, install its own fgctl with that release's install script ({script}) for tag {tag}, then restore the global and project config files the upgrade moved"
            )),
        ));
    }
    Ok(())
}

/// The payload a verifier proved: its root directory and, for a Node payload, its entry script. Both are real
/// paths under the release root; a content payload has no entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedPayload {
    pub root: PathBuf,
    pub entry: Option<PathBuf>,
}

/// What the full verifier accepted: the payload it proved, and the file proof that proved it. The stamp
/// writer takes the file proof, so a stamp can only ever be written for a release the whole verifier accepted.
#[derive(Debug)]
pub struct VerifiedRelease {
    pub payload: VerifiedPayload,
    pub files: FilesVerified,
}

/// Where the payload sits on disk, after every rule that reads no byte of it.
struct PayloadPaths {
    root: PathBuf,
    /// The Node entry's real path and its release-relative `root/entry` path; `None` for a content payload.
    entry: Option<(PathBuf, String)>,
}

/// The payload's real root and, for a Node payload, its entry, after every rule the payload check applies: the
/// payload and native addon invariants, valid relative locators, no symlink component, containment under the
/// release root, the root must be a directory and the entry must exist. Reads no byte of any file.
fn payload_paths(
    release_root: &Path,
    manifest: &ReleaseManifest,
) -> Result<PayloadPaths, VerificationError> {
    let malformed = |error: &'static str| {
        VerificationError::Canonical(CanonicalError::MalformedSegment(error.to_string()))
    };
    manifest
        .validate_native_addon_invariant()
        .map_err(malformed)?;
    manifest.validate_payload_invariant().map_err(malformed)?;
    let payload = manifest.payload().map_err(malformed)?;

    let root = payload.root();
    let entry = payload.node_entry();

    if root.starts_with('/')
        || Path::new(root).is_absolute()
        || entry.is_some_and(|entry| entry.starts_with('/') || Path::new(entry).is_absolute())
    {
        return Err(VerificationError::Canonical(CanonicalError::AbsolutePath(
            match entry {
                Some(entry) => format!("{}/{}", root, entry),
                None => root.to_string(),
            },
        )));
    }

    let release_root_canonical = if release_root.exists() {
        Some(release_root.canonicalize()?)
    } else {
        None
    };
    let resolve = |relative: &str| {
        resolve_declared(
            release_root,
            relative,
            relative,
            release_root_canonical.as_deref(),
        )
    };

    let entry = match entry {
        Some(entry) => {
            let rel_str = Path::new(root)
                .join(entry)
                .to_string_lossy()
                .replace('\\', "/");
            Some((resolve(&rel_str)?, rel_str))
        }
        None => None,
    };
    let root_str = root.replace('\\', "/");
    let real_root = resolve(&root_str)?;
    if !real_root.is_dir() {
        return Err(VerificationError::PayloadRootNotDirectory { path: root_str });
    }
    Ok(PayloadPaths {
        root: real_root,
        entry,
    })
}

/// A path's key in a stamp: `/`-separated with no `.` or empty segment, the form `files[]` holds.
fn stamp_key(path: &str) -> String {
    path.split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// The digest a content payload declares: SHA-256 over the canonical JSON array of the `files[]` rows under
/// `root` (`path`, `digest` and `mode` of each, release-relative, in canonical path order). It binds the payload
/// entry to rows the file verifier proves byte by byte, so the payload needs no second read of the tree. A root
/// of `.` covers every row. The release builder computes the same value when it writes the manifest.
pub fn content_payload_digest(
    manifest: &ReleaseManifest,
    root: &str,
) -> Result<String, VerificationError> {
    let root = stamp_key(&root.replace('\\', "/"));
    let prefix = format!("{root}/");
    let rows: Vec<serde_json::Value> = canonicalize_manifest_files(manifest)?
        .iter()
        .filter(|file| root.is_empty() || file.normalized_path.starts_with(&prefix))
        .map(|file| {
            serde_json::json!({
                "path": file.normalized_path,
                "digest": file.original.digest,
                "mode": file.original.mode,
            })
        })
        .collect();
    let mut hasher = Sha256::new();
    hasher.update(to_canonical_json(&serde_json::Value::Array(rows)).as_bytes());
    Ok(format!("sha256:{:x}", hasher.finalize()))
}

/// A content payload's declared digest against the one its `files[]` rows give. Reads no byte: the rows
/// themselves are what the `FilesVerified` proof covers.
fn check_content_payload_digest(
    manifest: &ReleaseManifest,
    root: &str,
    declared: &str,
) -> Result<(), VerificationError> {
    let actual = content_payload_digest(manifest, root)?;
    if actual != declared {
        return Err(VerificationError::PayloadDigestMismatch {
            declared: declared.to_string(),
            actual,
        });
    }
    Ok(())
}

/// Verifies the release's one payload entry, whichever kind the manifest carries. The native addon's
/// bytes are not read here: the `FilesVerified` proof means the full file verifier
/// already hashed the addon's `files[]` entry once, and the addon invariant
/// proves that entry exists and matches the declared digest:
/// 1. Enforces that the manifest carries exactly one payload entry with valid relative locators.
/// 2. Rejects any symlink path component in `root` or `entry` (including unlisted payload symlinks).
/// 3. Confirms containment under `release_root`, and that `root` is a directory.
/// 4. Node payload: the entry file exists and its SHA-256 digest matches `components.legacyNode.digest`.
///    Content payload: the digest of the `files[]` rows under `root` matches `components.payload.digest`.
pub fn verify_payload(
    release_root: &Path,
    manifest: &ReleaseManifest,
    files: FilesVerified,
) -> Result<VerifiedRelease, VerificationError> {
    let paths = payload_paths(release_root, manifest)?;
    let entry = match (manifest.payload(), paths.entry) {
        (Ok(Payload::Content(content)), _) => {
            check_content_payload_digest(manifest, &content.root, &content.digest)?;
            None
        }
        (Ok(Payload::LegacyNode(legacy)), Some((real_path, rel_str))) => {
            let bytes = std::fs::read(&real_path)?;
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            let actual = format!("sha256:{:x}", hasher.finalize());

            if actual != legacy.digest {
                return Err(VerificationError::LegacyNodeDigestMismatch {
                    path: rel_str,
                    declared: legacy.digest.clone(),
                    actual,
                });
            }
            Some(fgos_process::path::plain_path(&real_path))
        }
        // `payload_paths` already refused a manifest without exactly one entry.
        _ => return Err(VerificationError::InvalidManifestStructure),
    };

    Ok(VerifiedRelease {
        payload: VerifiedPayload {
            root: fgos_process::path::plain_path(&paths.root),
            entry,
        },
        files,
    })
}

/// The payload proved without reading a byte. A Node payload's entry must be one of the declared files the
/// stamp covers, and its stat must still match it; a content payload's digest is recomputed from the rows the
/// stamp covers. Anything else is a [`VerificationError::StampMismatch`] for the caller to answer by hashing.
pub fn verify_payload_by_stamp(
    release_root: &Path,
    manifest: &ReleaseManifest,
    files: FilesVerified,
) -> Result<VerifiedPayload, VerificationError> {
    let paths = payload_paths(release_root, manifest)?;
    let entry = match (manifest.payload(), paths.entry) {
        (Ok(Payload::Content(content)), _) => {
            check_content_payload_digest(manifest, &content.root, &content.digest)
                .map_err(|_| VerificationError::StampMismatch)?;
            None
        }
        (Ok(Payload::LegacyNode(legacy)), Some((real_path, rel_str))) => {
            let relative = stamp_key(&rel_str);
            // A stat proves the `files[]` row's declared digest, never the legacy node's own one, so the two must
            // agree before the row can stand for the payload. The hashing path enforces this by hashing the bytes;
            // the addon carries the same invariant in `validate_native_addon_invariant`. A stamp may not skip it,
            // and a manifest that fails it is answered by hashing, which refuses it with its own precise error.
            let declared = manifest
                .files
                .iter()
                .find(|file| stamp_key(&file.path) == relative)
                .map(|file| file.digest.as_str());
            if declared != Some(legacy.digest.as_str()) {
                return Err(VerificationError::StampMismatch);
            }
            let stamped = files
                .observed
                .iter()
                .find(|file| file.path == relative)
                .ok_or(VerificationError::StampMismatch)?;
            if observed_stat(&std::fs::symlink_metadata(&real_path)?, &relative) != *stamped {
                return Err(VerificationError::StampMismatch);
            }
            Some(fgos_process::path::plain_path(&real_path))
        }
        _ => return Err(VerificationError::StampMismatch),
    };
    Ok(VerifiedPayload {
        root: fgos_process::path::plain_path(&paths.root),
        entry,
    })
}

/// Verifies a release tree end-to-end:
/// 1. Recomputes and validates manifest artifactDigest.
/// 2. Validates release tree canonicalization (§5 rules).
/// 3. Re-hashes every declared file against declared digest.
/// 4. Validates the payload entry and its digest, and rejects symlinks.
pub fn verify_release_tree(release_root: &Path) -> Result<String, VerificationError> {
    let manifest_path = release_root.join("manifest.json");
    let digest = recompute_artifact_digest(&manifest_path)?;
    let manifest = read_manifest_from_path(&manifest_path).map_err(|e| match e {
        crate::manifest::ManifestReadError::NotFound(_) => VerificationError::MissingFile {
            path: "manifest.json".to_string(),
        },
        crate::manifest::ManifestReadError::Io(io_err) => VerificationError::Io(io_err),
        crate::manifest::ManifestReadError::Json(json_err) => VerificationError::Json(json_err),
        crate::manifest::ManifestReadError::InvalidInvariant(_) => {
            VerificationError::InvalidManifestStructure
        }
    })?;

    canonicalize_manifest_files(&manifest)?;
    let files = verify_release_files(release_root, &manifest)?;
    verify_payload(release_root, &manifest, files)?;

    Ok(digest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::*;

    #[test]
    fn test_to_canonical_json_sorting() {
        let val: serde_json::Value = serde_json::json!({
            "z": 1,
            "a": 2,
            "m": {
                "b": 3,
                "a": 4
            }
        });
        let s = to_canonical_json(&val);
        assert_eq!(s, r#"{"a":2,"m":{"a":4,"b":3},"z":1}"#);
    }

    #[test]
    fn test_verify_release_files_success_and_mismatch() {
        let temp_dir =
            std::env::temp_dir().join(format!("fgos_test_verify_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("bin")).unwrap();

        let file_path = temp_dir.join("bin/fgos");
        std::fs::write(&file_path, b"hello binary").unwrap();

        let mut hasher = Sha256::new();
        hasher.update(b"hello binary");
        let valid_digest = format!("sha256:{:x}", hasher.finalize());

        let manifest = ReleaseManifest {
            schema_version: 1,
            artifact_digest: "sha256:dummy".to_string(),
            digest_kind: None,
            release_version: None,
            source_revision: None,
            created_at: None,
            target: TargetInfo {
                os: "linux".to_string(),
                arch: "x64".to_string(),
                libc: None,
            },
            entries: EntriesInfo {
                fgos: "bin/fgos".to_string(),
                fgos_runner: None,
                fgctl: None,
            },
            components: ComponentsInfo {
                native_addon: None,
                legacy_node: Some(LegacyNodeComponent {
                    root: "libexec".to_string(),
                    entry: "bin/fgos.mjs".to_string(),
                    digest: "sha256:dummy".to_string(),
                }),
                payload: None,
                runner: None,
                workshop: None,
            },
            requires: RequiresInfo {
                node: None,
                git: None,
            },
            state_schemas: None,
            capabilities: vec![],
            files: vec![ManifestFileEntry {
                path: "bin/fgos".to_string(),
                kind: "file".to_string(),
                digest: valid_digest.clone(),
                mode: "755".to_string(),
                class: "immutable-entry".to_string(),
            }],
        };

        // 1. Success case
        assert!(verify_release_files(&temp_dir, &manifest).is_ok());

        // 2. File digest mismatch case
        let mut corrupted_manifest = manifest.clone();
        corrupted_manifest.files[0].digest =
            "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string();
        let err = verify_release_files(&temp_dir, &corrupted_manifest).unwrap_err();
        assert!(matches!(err, VerificationError::FileDigestMismatch { .. }));

        // 3. Missing file case
        let mut missing_manifest = manifest.clone();
        missing_manifest.files[0].path = "bin/missing".to_string();
        let err = verify_release_files(&temp_dir, &missing_manifest).unwrap_err();
        assert!(matches!(err, VerificationError::MissingFile { .. }));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_verify_release_files_rejects_forbidden_paths_and_symlinks() {
        let temp_dir =
            std::env::temp_dir().join(format!("fgos_test_verify_paths_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("bin")).unwrap();

        let file_path = temp_dir.join("bin/fgos");
        std::fs::write(&file_path, b"hello binary").unwrap();

        let mut hasher = Sha256::new();
        hasher.update(b"hello binary");
        let valid_digest = format!("sha256:{:x}", hasher.finalize());

        let base_manifest = ReleaseManifest {
            schema_version: 1,
            artifact_digest: "sha256:dummy".to_string(),
            digest_kind: None,
            release_version: None,
            source_revision: None,
            created_at: None,
            target: TargetInfo {
                os: "linux".to_string(),
                arch: "x64".to_string(),
                libc: None,
            },
            entries: EntriesInfo {
                fgos: "bin/fgos".to_string(),
                fgos_runner: None,
                fgctl: None,
            },
            components: ComponentsInfo {
                native_addon: None,
                legacy_node: Some(LegacyNodeComponent {
                    root: "libexec".to_string(),
                    entry: "bin/fgos.mjs".to_string(),
                    digest: "sha256:dummy".to_string(),
                }),
                payload: None,
                runner: None,
                workshop: None,
            },
            requires: RequiresInfo {
                node: None,
                git: None,
            },
            state_schemas: None,
            capabilities: vec![],
            files: vec![ManifestFileEntry {
                path: "bin/fgos".to_string(),
                kind: "file".to_string(),
                digest: valid_digest.clone(),
                mode: "755".to_string(),
                class: "immutable-entry".to_string(),
            }],
        };

        // 1. Rejects absolute path
        let mut abs_manifest = base_manifest.clone();
        abs_manifest.files[0].path = "/etc/passwd".to_string();
        let err = verify_release_files(&temp_dir, &abs_manifest).unwrap_err();
        assert!(matches!(
            err,
            VerificationError::Canonical(CanonicalError::AbsolutePath(_))
        ));

        // 2. Rejects parent traversal
        let mut trav_manifest = base_manifest.clone();
        trav_manifest.files[0].path = "../outside.txt".to_string();
        let err = verify_release_files(&temp_dir, &trav_manifest).unwrap_err();
        assert!(matches!(
            err,
            VerificationError::Canonical(CanonicalError::PathTraversal(_))
        ));

        // 3. Rejects dot segment
        let mut dot_manifest = base_manifest.clone();
        dot_manifest.files[0].path = "./bin/fgos".to_string();
        let err = verify_release_files(&temp_dir, &dot_manifest).unwrap_err();
        assert!(matches!(
            err,
            VerificationError::Canonical(CanonicalError::MalformedSegment(_))
        ));

        // 4. Rejects empty segment
        let mut empty_seg_manifest = base_manifest.clone();
        empty_seg_manifest.files[0].path = "bin//fgos".to_string();
        let err = verify_release_files(&temp_dir, &empty_seg_manifest).unwrap_err();
        assert!(matches!(
            err,
            VerificationError::Canonical(CanonicalError::MalformedSegment(_))
        ));

        // 5. Rejects symlink kind declaration
        let mut sym_kind_manifest = base_manifest.clone();
        sym_kind_manifest.files[0].kind = "symlink".to_string();
        let err = verify_release_files(&temp_dir, &sym_kind_manifest).unwrap_err();
        assert!(matches!(
            err,
            VerificationError::Canonical(CanonicalError::SymlinkRefused(_))
        ));

        // 6. Rejects on-disk symlink file
        #[cfg(unix)]
        {
            let symlink_path = temp_dir.join("bin/sym_fgos");
            std::os::unix::fs::symlink(&file_path, &symlink_path).unwrap();
            let mut disk_sym_manifest = base_manifest.clone();
            disk_sym_manifest.files[0].path = "bin/sym_fgos".to_string();
            let err = verify_release_files(&temp_dir, &disk_sym_manifest).unwrap_err();
            assert!(matches!(err, VerificationError::SymlinkRefused { .. }));
        }

        // 7. Rejects path resolving outside release root via directory symlink
        #[cfg(unix)]
        {
            let outside_dir =
                std::env::temp_dir().join(format!("fgos_test_outside_dir_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&outside_dir);
            std::fs::create_dir_all(&outside_dir).unwrap();
            let outside_target_file = outside_dir.join("file.txt");
            std::fs::write(&outside_target_file, b"outside").unwrap();
            let outside_link = temp_dir.join("outside_link");
            std::os::unix::fs::symlink(&outside_dir, &outside_link).unwrap();

            let mut out_hasher = Sha256::new();
            out_hasher.update(b"outside");
            let outside_digest = format!("sha256:{:x}", out_hasher.finalize());

            let mut outside_manifest = base_manifest.clone();
            outside_manifest.files[0].path = "outside_link/file.txt".to_string();
            outside_manifest.files[0].digest = outside_digest;

            let err = verify_release_files(&temp_dir, &outside_manifest).unwrap_err();
            assert!(matches!(err, VerificationError::SymlinkRefused { .. }));

            let _ = std::fs::remove_dir_all(&outside_dir);
        }

        // 8. Rejects path resolving via in-root directory symlink (e.g. link/fgos where link -> bin)
        #[cfg(unix)]
        {
            let in_root_link = temp_dir.join("link");
            std::os::unix::fs::symlink(temp_dir.join("bin"), &in_root_link).unwrap();

            let mut in_root_manifest = base_manifest.clone();
            in_root_manifest.files[0].path = "link/fgos".to_string();

            let err = verify_release_files(&temp_dir, &in_root_manifest).unwrap_err();
            assert!(matches!(err, VerificationError::SymlinkRefused { .. }));
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_verify_legacy_node_success_and_failures() {
        let temp_dir =
            std::env::temp_dir().join(format!("fgos_test_verify_legacy_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("libexec/legacy-node/bin")).unwrap();

        let payload_file = temp_dir.join("libexec/legacy-node/bin/fgos.mjs");
        std::fs::write(&payload_file, b"console.log('hello');").unwrap();

        let mut hasher = Sha256::new();
        hasher.update(b"console.log('hello');");
        let valid_digest = format!("sha256:{:x}", hasher.finalize());

        let base_manifest = ReleaseManifest {
            schema_version: 1,
            artifact_digest: "sha256:dummy".to_string(),
            digest_kind: None,
            release_version: None,
            source_revision: None,
            created_at: None,
            target: TargetInfo {
                os: "linux".to_string(),
                arch: "x64".to_string(),
                libc: None,
            },
            entries: EntriesInfo {
                fgos: "bin/fgos".to_string(),
                fgos_runner: None,
                fgctl: None,
            },
            components: ComponentsInfo {
                native_addon: None,
                legacy_node: Some(LegacyNodeComponent {
                    root: "libexec/legacy-node".to_string(),
                    entry: "bin/fgos.mjs".to_string(),
                    digest: valid_digest.clone(),
                }),
                payload: None,
                runner: None,
                workshop: None,
            },
            requires: RequiresInfo {
                node: None,
                git: None,
            },
            state_schemas: None,
            capabilities: vec![],
            files: vec![],
        };

        // 1. Success case
        let res = verify_payload(&temp_dir, &base_manifest, FilesVerified::default());
        assert!(res.is_ok());

        // 2. Digest mismatch case
        let mut mismatch_manifest = base_manifest.clone();
        mismatch_manifest
            .components
            .legacy_node
            .as_mut()
            .unwrap()
            .digest =
            "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string();
        let err =
            verify_payload(&temp_dir, &mismatch_manifest, FilesVerified::default()).unwrap_err();
        assert!(matches!(
            err,
            VerificationError::LegacyNodeDigestMismatch { .. }
        ));

        // 3. Missing payload file
        let mut missing_manifest = base_manifest.clone();
        missing_manifest
            .components
            .legacy_node
            .as_mut()
            .unwrap()
            .entry = "bin/missing.mjs".to_string();
        let err =
            verify_payload(&temp_dir, &missing_manifest, FilesVerified::default()).unwrap_err();
        assert!(matches!(err, VerificationError::MissingFile { .. }));

        // 4. Unlisted payload file symlink
        #[cfg(unix)]
        {
            let sym_entry = temp_dir.join("libexec/legacy-node/bin/sym_entry.mjs");
            std::os::unix::fs::symlink(&payload_file, &sym_entry).unwrap();

            let mut sym_manifest = base_manifest.clone();
            sym_manifest.components.legacy_node.as_mut().unwrap().entry =
                "bin/sym_entry.mjs".to_string();
            let err =
                verify_payload(&temp_dir, &sym_manifest, FilesVerified::default()).unwrap_err();
            assert!(matches!(err, VerificationError::SymlinkRefused { .. }));
        }

        // 5. In-root directory symlink in payload path
        #[cfg(unix)]
        {
            let sym_dir = temp_dir.join("sym_libexec");
            std::os::unix::fs::symlink(temp_dir.join("libexec"), &sym_dir).unwrap();

            let mut sym_dir_manifest = base_manifest.clone();
            sym_dir_manifest
                .components
                .legacy_node
                .as_mut()
                .unwrap()
                .root = "sym_libexec/legacy-node".to_string();
            let err =
                verify_payload(&temp_dir, &sym_dir_manifest, FilesVerified::default()).unwrap_err();
            assert!(matches!(err, VerificationError::SymlinkRefused { .. }));
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    /// A stamp stands for the `files[]` row's digest — a stat proves the row, never the legacy node's own digest
    /// beside it — so a manifest whose two disagree is answered by hashing, which refuses it for the disagreement.
    /// The same manifest with the two agreeing is what every stamped path proves elsewhere, and the stamp carries
    /// the digest of the manifest the verifier read beside the files, never one a caller hands it separately.
    #[cfg(unix)]
    #[test]
    fn a_stamp_stands_for_the_files_row_digest_and_never_for_a_legacy_node_digest_that_disagrees_with_it(
    ) {
        let root = crate::test_scratch::scratch("stamp-legacy-node");
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin/fgos.mjs"), b"payload").unwrap();
        // A staged release is a tree that carries its own manifest: that is what a stamp may describe.
        std::fs::write(root.join("manifest.json"), b"{}").unwrap();
        let digest = format!("sha256:{:x}", Sha256::digest(b"payload"));
        let sealed = recompute_artifact_digest(&root.join("manifest.json")).unwrap();
        let agree = staged_manifest(&digest, &digest);

        let files = verify_release_files(&root, &agree).unwrap();
        assert_eq!(files.manifest_digest(), Some(sealed.as_str()));
        write_release_stamp(&root, &files).unwrap();

        let files = verify_release_files_by_stamp(&root, &agree, &sealed).unwrap();
        assert!(verify_payload_by_stamp(&root, &agree, files).is_ok());

        let disagree = staged_manifest(&digest, &format!("sha256:{}", "0".repeat(64)));
        let files = verify_release_files_by_stamp(&root, &disagree, &sealed).unwrap();
        assert!(matches!(
            verify_payload_by_stamp(&root, &disagree, files),
            Err(VerificationError::StampMismatch)
        ));
        assert!(matches!(
            verify_payload(&root, &disagree, FilesVerified::default()),
            Err(VerificationError::LegacyNodeDigestMismatch { .. })
        ));
    }

    /// A tree that carries no manifest of its own is a dev checkout, not a staged release: its proof names no
    /// manifest digest, so there is no stamp to write for it and the calls after it hash as they always did.
    #[test]
    fn a_tree_with_no_manifest_of_its_own_is_never_stamped() {
        let root = crate::test_scratch::scratch("no-manifest");
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin/fgos.mjs"), b"payload").unwrap();
        let digest = format!("sha256:{:x}", Sha256::digest(b"payload"));
        let manifest = staged_manifest(&digest, &digest);

        let files = verify_release_files(&root, &manifest).unwrap();
        assert_eq!(files.manifest_digest(), None);
        assert!(matches!(
            write_release_stamp(&root, &files),
            Err(VerificationError::StampUnavailable)
        ));
        assert!(!root.join(STAMP_FILE_NAME).exists());
    }

    /// The proof a running host's payload check takes leaves its own executable's bytes unread, so it carries no
    /// manifest digest and the stamp writer refuses it: only a verification that read every declared file can be
    /// stamped, and a leave-it-alone proof never leaves a stamp behind describing a row nobody hashed.
    #[test]
    fn a_proof_with_the_running_executable_unhashed_is_never_stamped() {
        let root = crate::test_scratch::scratch("stamp-running-unhashed");
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin/fgos.mjs"), b"payload").unwrap();
        // A staged release is a tree that carries its own manifest: that is what a stamp may describe, so the
        // refusal below can only come from the unread row.
        std::fs::write(root.join("manifest.json"), b"{}").unwrap();
        let digest = format!("sha256:{:x}", Sha256::digest(b"payload"));
        let manifest = staged_manifest(&digest, &digest);
        let running = root.join("bin/fgos.mjs");

        let except_running =
            verify_release_files_except_running(&root, &manifest, &running).unwrap();
        assert_eq!(except_running.manifest_digest(), None);
        assert!(matches!(
            write_release_stamp(&root, &except_running),
            Err(VerificationError::StampUnavailable)
        ));
        assert!(!root.join(STAMP_FILE_NAME).exists());

        // Every byte read is what a stamp stands on: the same tree verifies fully and stamps.
        let full = verify_release_files(&root, &manifest).unwrap();
        assert!(full.manifest_digest().is_some());
        // A stamp is proof only where the filesystem keeps a change time a user cannot set back; elsewhere none
        // is ever written.
        if stamps_are_proof() {
            write_release_stamp(&root, &full).unwrap();
            assert!(root.join(STAMP_FILE_NAME).exists());
        } else {
            assert!(matches!(
                write_release_stamp(&root, &full),
                Err(VerificationError::StampUnavailable)
            ));
            assert!(!root.join(STAMP_FILE_NAME).exists());
        }
    }

    /// One staged release's manifest: a single declared payload row, and the legacy node declaring `legacy_digest`
    /// for it.
    fn staged_manifest(row_digest: &str, legacy_digest: &str) -> ReleaseManifest {
        ReleaseManifest {
            schema_version: 1,
            artifact_digest: "sha256:dummy".to_string(),
            digest_kind: None,
            release_version: None,
            source_revision: None,
            created_at: None,
            target: TargetInfo {
                os: "linux".to_string(),
                arch: "x64".to_string(),
                libc: None,
            },
            entries: EntriesInfo {
                fgos: "bin/fgos".to_string(),
                fgos_runner: None,
                fgctl: None,
            },
            components: ComponentsInfo {
                native_addon: None,
                legacy_node: Some(LegacyNodeComponent {
                    root: ".".to_string(),
                    entry: "bin/fgos.mjs".to_string(),
                    digest: legacy_digest.to_string(),
                }),
                payload: None,
                runner: None,
                workshop: None,
            },
            requires: RequiresInfo {
                node: None,
                git: None,
            },
            state_schemas: None,
            capabilities: vec![],
            files: vec![ManifestFileEntry {
                path: "bin/fgos.mjs".to_string(),
                kind: "file".to_string(),
                digest: row_digest.to_string(),
                mode: "755".to_string(),
                class: "legacy-node".to_string(),
            }],
        }
    }

    /// A staged release whose one payload entry is content: two rows under the payload root, one beside it.
    fn content_release(name: &str) -> (PathBuf, ReleaseManifest) {
        let root = std::env::temp_dir().join(format!(
            "fgos_content_payload_{}_{}",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let digest_of = |bytes: &[u8]| format!("sha256:{:x}", Sha256::digest(bytes));
        let mut rows = Vec::new();
        for (path, bytes) in [
            ("bin/fgos", b"host".as_slice()),
            ("share/fgos/core/a.md", b"a".as_slice()),
            ("share/fgos/core/b.md", b"b".as_slice()),
        ] {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, bytes).unwrap();
            rows.push(serde_json::json!({
                "path": path, "kind": "file", "digest": digest_of(bytes), "mode": "644", "class": "immutable-doc"
            }));
        }
        let mut value = serde_json::json!({
            "schemaVersion": 2,
            "artifactDigest": "sha256:pending",
            "target": { "os": "linux", "arch": "x64" },
            "entries": { "fgos": "bin/fgos" },
            "components": { "payload": { "root": "share/fgos", "digest": "sha256:pending" } },
            "files": rows,
        });
        let draft = crate::manifest::parse_manifest_str(&value.to_string()).unwrap();
        value["components"]["payload"]["digest"] =
            serde_json::json!(content_payload_digest(&draft, "share/fgos").unwrap());
        value.as_object_mut().unwrap().remove("artifactDigest");
        value["artifactDigest"] = serde_json::json!(format!(
            "sha256:{:x}",
            Sha256::digest(to_canonical_json(&value).as_bytes())
        ));
        std::fs::write(root.join("manifest.json"), value.to_string()).unwrap();
        let manifest = read_manifest_from_path(&root.join("manifest.json")).unwrap();
        (root, manifest)
    }

    #[test]
    fn a_content_payload_is_verified_by_the_digest_of_the_file_rows_under_its_root() {
        let (root, manifest) = content_release("verified");
        assert!(verify_release_tree(&root).is_ok());

        let files = verify_release_files(&root, &manifest).unwrap();
        let verified = verify_payload(&root, &manifest, files).unwrap();
        assert_eq!(verified.payload.entry, None);
        assert_eq!(
            verified.payload.root,
            root.canonicalize().unwrap().join("share").join("fgos")
        );

        // The digest covers exactly the rows under the root: a row beside it changes nothing, a row inside it does.
        let declared = content_payload_digest(&manifest, "share/fgos").unwrap();
        let mut beside = manifest.clone();
        beside.files[0].digest = "sha256:other".to_string();
        assert_eq!(
            content_payload_digest(&beside, "share/fgos").unwrap(),
            declared
        );
        let mut inside = manifest.clone();
        inside.files[1].mode = "755".to_string();
        assert_ne!(
            content_payload_digest(&inside, "share/fgos").unwrap(),
            declared
        );
        assert!(matches!(
            verify_payload(&root, &inside, FilesVerified::default()),
            Err(VerificationError::PayloadDigestMismatch { .. })
        ));

        // A payload root that is no directory of the release is refused, as is one that is a file.
        let mut missing = manifest.clone();
        missing.components.payload.as_mut().unwrap().root = "share/absent".to_string();
        assert!(matches!(
            verify_payload(&root, &missing, FilesVerified::default()),
            Err(VerificationError::MissingFile { .. })
        ));
        let mut a_file = manifest.clone();
        a_file.components.payload.as_mut().unwrap().root = "share/fgos/core/a.md".to_string();
        assert!(matches!(
            verify_payload(&root, &a_file, FilesVerified::default()),
            Err(VerificationError::PayloadRootNotDirectory { .. })
        ));

        // A manifest with no payload entry never reaches a verifier's acceptance.
        let mut none = manifest.clone();
        none.components.payload = None;
        assert!(verify_payload(&root, &none, FilesVerified::default()).is_err());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_stamp_proves_a_content_payload_without_reading_it_and_never_one_whose_digest_disagrees() {
        let (root, manifest) = content_release("stamped");
        let manifest_digest = recompute_artifact_digest(&root.join("manifest.json")).unwrap();
        let files = verify_release_files(&root, &manifest).unwrap();
        write_release_stamp(&root, &files).unwrap();

        let by_stamp =
            || verify_release_files_by_stamp(&root, &manifest, &manifest_digest).unwrap();
        let proved = verify_payload_by_stamp(&root, &manifest, by_stamp()).unwrap();
        assert_eq!(proved.entry, None);
        assert!(proved.root.ends_with("share/fgos"));

        let mut disagree = manifest.clone();
        disagree.components.payload.as_mut().unwrap().digest = "sha256:other".to_string();
        assert!(matches!(
            verify_payload_by_stamp(&root, &disagree, by_stamp()),
            Err(VerificationError::StampMismatch)
        ));

        let _ = std::fs::remove_dir_all(&root);
    }
}
