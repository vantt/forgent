//! Manifest types for fgOS release distributions.
//!
//! Release manifest types and field invariants, read through one door
//! ([`parse_manifest_str`] and the readers built on it).
//! See `docs/platform/packaging-distribution/contracts/release-manifest.md`.
//!
//! # Schema versions
//! - Version 1 carries its payload as `components.legacyNode` (`root`, `entry`, `digest`): the
//!   staged Node package, whose `root` and `entry` are the ONLY legacy Node locator across the
//!   platform. It may also carry `components.nativeAddon` and `requires.node`.
//! - Version 2 carries its payload as `components.payload` (`root`, `digest`): shipped content
//!   with no Node entry. It carries no `components.legacyNode`, no `components.nativeAddon` and
//!   no `requires.node`.
//! - Every manifest carries exactly one payload entry, the one its version names. Callers reach
//!   it through [`ReleaseManifest::payload`], never through the version-specific fields.

use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

/// Schema version of a release whose payload is the staged Node package.
pub const RELEASE_MANIFEST_SCHEMA_VERSION_V1: u32 = 1;
/// Schema version of a release whose payload is shipped content with no Node entry.
pub const RELEASE_MANIFEST_SCHEMA_VERSION_V2: u32 = 2;

/// What a reader says about a schema version it does not know. A release newer than the reader is
/// the usual cause, and the only repair is a newer `fgctl`, so the message names it.
const UNSUPPORTED_SCHEMA_VERSION: &str = "schemaVersion is unsupported; expected 1 or 2 (a newer release needs a newer fgctl: install that release's fgctl with its install script first)";

/// The one payload entry of a release, whichever schema version declared it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payload<'a> {
    /// Version 1: the staged Node package and its entry script.
    LegacyNode(&'a LegacyNodeComponent),
    /// Version 2: shipped content under one root, with no entry to run.
    Content(&'a ContentPayloadComponent),
}

impl<'a> Payload<'a> {
    /// The payload root, release-relative.
    pub fn root(&self) -> &'a str {
        match self {
            Payload::LegacyNode(component) => &component.root,
            Payload::Content(component) => &component.root,
        }
    }

    /// The declared digest: of the entry file for a Node payload, of the `files[]` rows under the
    /// root for a content payload (`verify::content_payload_digest`).
    pub fn digest(&self) -> &'a str {
        match self {
            Payload::LegacyNode(component) => &component.digest,
            Payload::Content(component) => &component.digest,
        }
    }

    /// The Node entry script, relative to the root; `None` for a content payload, which runs nothing.
    pub fn node_entry(&self) -> Option<&'a str> {
        match self {
            Payload::LegacyNode(component) => Some(&component.entry),
            Payload::Content(_) => None,
        }
    }
}

/// Release manifest representation, schema versions 1 and 2.
///
/// Serialized with `camelCase` naming matching `contracts/release-manifest.md`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseManifest {
    pub schema_version: u32,
    pub artifact_digest: String,
    #[serde(default)]
    pub digest_kind: Option<String>,
    #[serde(default)]
    pub release_version: Option<String>,
    #[serde(default)]
    pub source_revision: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    pub target: TargetInfo,
    pub entries: EntriesInfo,
    pub components: ComponentsInfo,
    #[serde(default)]
    pub requires: RequiresInfo,
    #[serde(default)]
    pub state_schemas: Option<StateSchemasInfo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,
    pub files: Vec<ManifestFileEntry>,
}

impl ReleaseManifest {
    /// The release's one payload entry. A manifest carries exactly the entry its schema version
    /// names: `components.legacyNode` in version 1, `components.payload` in version 2. None, both,
    /// or the other version's entry is refused.
    pub fn payload(&self) -> Result<Payload<'_>, &'static str> {
        let components = &self.components;
        match (
            self.schema_version,
            &components.legacy_node,
            &components.payload,
        ) {
            (_, None, None) => Err("manifest carries no payload entry; exactly one is required (components.legacyNode in schemaVersion 1, components.payload in schemaVersion 2)"),
            (_, Some(_), Some(_)) => Err("manifest carries two payload entries (components.legacyNode and components.payload); exactly one is required"),
            (RELEASE_MANIFEST_SCHEMA_VERSION_V1, Some(legacy), None) => Ok(Payload::LegacyNode(legacy)),
            (RELEASE_MANIFEST_SCHEMA_VERSION_V2, None, Some(content)) => Ok(Payload::Content(content)),
            (RELEASE_MANIFEST_SCHEMA_VERSION_V1, None, Some(_)) => Err("components.payload needs schemaVersion 2; schemaVersion 1 carries components.legacyNode"),
            (RELEASE_MANIFEST_SCHEMA_VERSION_V2, Some(_), None) => Err("components.legacyNode belongs to schemaVersion 1; schemaVersion 2 carries components.payload"),
            _ => Err(UNSUPPORTED_SCHEMA_VERSION),
        }
    }

    /// Validates the payload entry: exactly one, of the version's own kind, with confined relative
    /// locators and a digest. For a Node payload `entry` is relative to `root` and never repeats it.
    /// A content payload release declares nothing of Node: no native addon and no `requires.node`.
    pub fn validate_payload_invariant(&self) -> Result<(), &'static str> {
        match self.payload()? {
            Payload::LegacyNode(legacy) => {
                if legacy.root.trim().is_empty() {
                    return Err("components.legacyNode.root must not be empty");
                }
                if legacy.entry.trim().is_empty() {
                    return Err("components.legacyNode.entry must not be empty");
                }
                if legacy.digest.trim().is_empty() {
                    return Err("components.legacyNode.digest must not be empty");
                }
                validate_relative_component_path("components.legacyNode.root", &legacy.root)?;
                validate_relative_component_path("components.legacyNode.entry", &legacy.entry)?;
                let root_prefix = format!("{}/", legacy.root.trim_end_matches('/'));
                if legacy.entry == legacy.root || legacy.entry.starts_with(&root_prefix) {
                    return Err("components.legacyNode.entry must be relative to components.legacyNode.root, not repeat it");
                }
            }
            Payload::Content(content) => {
                if content.root.trim().is_empty() {
                    return Err("components.payload.root must not be empty");
                }
                if content.digest.trim().is_empty() {
                    return Err("components.payload.digest must not be empty");
                }
                validate_relative_component_path("components.payload.root", &content.root)?;
                if self.components.native_addon.is_some() {
                    return Err("components.nativeAddon belongs to schemaVersion 1; a content payload release carries no native addon");
                }
                if self.requires.node.is_some() {
                    return Err("requires.node belongs to schemaVersion 1; a content payload release does not need Node");
                }
            }
        }
        Ok(())
    }

    /// Additive admission: old releases may omit the addon until Git phase 05 (M10).
    pub fn validate_native_addon_invariant(&self) -> Result<(), &'static str> {
        let Some(addon) = &self.components.native_addon else {
            return Ok(());
        };
        let expected_target = match (self.target.os.as_str(), self.target.arch.as_str()) {
            ("linux", "x64" | "x86_64") => "linux-x64",
            ("windows" | "win32", "x64" | "x86_64") => "win32-x64",
            _ => return Err("nativeAddon release target unsupported"),
        };
        if addon.target != expected_target || addon.napi_version != 8 {
            return Err("nativeAddon target or Node-API mismatch");
        }
        if addon.path.contains('\\')
            || addon.path.contains(':')
            || !addon.path.ends_with(".node")
            || addon
                .path
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err("nativeAddon path must be a canonical relative .node path");
        }
        if addon.digest.len() != 64
            || !addon
                .digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("nativeAddon digest must be lowercase SHA-256 hex");
        }
        let checksums = &addon.crate_checksums;
        if checksums.len() != 3
            || ["napi", "napi-derive", "napi-build"].iter().any(|name| {
                checksums
                    .iter()
                    .filter(|(key, value)| {
                        let Some(version) = key.strip_prefix(&format!("{name}@")) else {
                            return false;
                        };
                        semver::Version::parse(version).is_ok()
                            && value.len() == 64
                            && value.bytes().all(|b| b.is_ascii_hexdigit())
                    })
                    .count()
                    != 1
            })
        {
            return Err(
                "nativeAddon crate checksums must attest three named versioned SHA-256 inputs",
            );
        }
        if !self.files.iter().any(|file| {
            file.path == addon.path
                && file.kind == "file"
                && file.digest == format!("sha256:{}", addon.digest)
        }) {
            return Err("nativeAddon must have a matching files entry");
        }
        Ok(())
    }

    /// The `files[]` entry of the shipped `fgctl`, which carries its digest, or
    /// `None` when the release ships none. A named `fgctl` must be a canonical
    /// release-relative path with a matching regular-file entry.
    pub fn fgctl_file(&self) -> Result<Option<&ManifestFileEntry>, &'static str> {
        let Some(path) = &self.entries.fgctl else {
            return Ok(None);
        };
        if path.contains('\\')
            || path.contains(':')
            || path
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err("entries.fgctl must be a canonical relative path");
        }
        self.files
            .iter()
            .find(|file| &file.path == path && file.kind == "file")
            .map(Some)
            .ok_or("entries.fgctl must have a matching files entry")
    }

    /// Validates the semantics enforced at every trusted manifest read boundary, for either
    /// schema version.
    pub fn validate_invariants(&self) -> Result<(), &'static str> {
        if !matches!(
            self.schema_version,
            RELEASE_MANIFEST_SCHEMA_VERSION_V1 | RELEASE_MANIFEST_SCHEMA_VERSION_V2
        ) {
            return Err(UNSUPPORTED_SCHEMA_VERSION);
        }
        self.validate_payload_invariant()?;
        self.validate_native_addon_invariant()?;
        self.fgctl_file()?;
        if self
            .state_schemas
            .as_ref()
            .map(|schemas| !schemas.migrations.is_empty())
            .unwrap_or(false)
        {
            return Err("stateSchemas.migrations is reserved in V1 and must be empty");
        }
        Ok(())
    }
}

fn validate_relative_component_path(field: &'static str, value: &str) -> Result<(), &'static str> {
    let path = Path::new(value);
    if path.is_absolute() {
        return match field {
            "components.legacyNode.root" => Err("components.legacyNode.root must be relative"),
            "components.payload.root" => Err("components.payload.root must be relative"),
            _ => Err("components.legacyNode.entry must be relative"),
        };
    }
    if path.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return match field {
            "components.legacyNode.root" => {
                Err("components.legacyNode.root must not traverse outside the release")
            }
            "components.payload.root" => {
                Err("components.payload.root must not traverse outside the release")
            }
            _ => Err("components.legacyNode.entry must not traverse outside the legacy root"),
        };
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TargetInfo {
    pub os: String,
    pub arch: String,
    #[serde(default)]
    pub libc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EntriesInfo {
    pub fgos: String,
    #[serde(default)]
    pub fgos_runner: Option<String>,
    /// The `fgctl` binary this release ships, release-relative. Its digest is
    /// the matching `files[]` entry. `fgctl upgrade` replaces the machine's
    /// `fgctl` with it. Absent in releases built before `fgctl` shipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fgctl: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ComponentsInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_addon: Option<NativeAddonComponent>,
    /// Version 1's payload entry. Read it through [`ReleaseManifest::payload`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy_node: Option<LegacyNodeComponent>,
    /// Version 2's payload entry. Read it through [`ReleaseManifest::payload`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<ContentPayloadComponent>,
    #[serde(default)]
    pub runner: Option<RunnerComponent>,
    #[serde(default)]
    pub workshop: Option<WorkshopComponent>,
}

/// Legacy Node payload component locator.
///
/// Invariant: `root` and `entry` are the only legacy Node locator in the release tree.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LegacyNodeComponent {
    pub root: String,
    pub entry: String,
    pub digest: String,
}

/// Content payload locator: everything the release ships under `root` that is not an executable
/// entry. `digest` binds the entry to the `files[]` rows under `root`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContentPayloadComponent {
    pub root: String,
    pub digest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RunnerComponent {
    pub path: String,
    pub digest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopComponent {
    #[serde(default)]
    pub skills_digest: Option<String>,
    #[serde(default)]
    pub agents_digest: Option<String>,
    #[serde(default)]
    pub prose_digest: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RequiresInfo {
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default)]
    pub git: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StateSchemasInfo {
    #[serde(default)]
    pub read: Vec<String>,
    #[serde(default)]
    pub write: Vec<String>,
    #[serde(default)]
    pub migrations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ManifestFileEntry {
    pub path: String,
    pub kind: String,
    pub digest: String,
    pub mode: String,
    pub class: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ManifestReadError {
    #[error("manifest file not found: {0}")]
    NotFound(std::path::PathBuf),
    #[error("io error reading manifest: {0}")]
    Io(#[from] std::io::Error),
    #[error("json deserialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid manifest invariant: {0}")]
    InvalidInvariant(&'static str),
}

/// The one door every trusted manifest read goes through: parses either schema version and
/// enforces its invariants. The schema version is judged before the shape, so a manifest newer
/// than this reader is refused by its version, never by whichever field it happens to lack.
pub fn parse_manifest_str(json_str: &str) -> Result<ReleaseManifest, ManifestReadError> {
    let value: serde_json::Value = serde_json::from_str(json_str)?;
    if let Some(version) = value
        .get("schemaVersion")
        .and_then(serde_json::Value::as_u64)
    {
        if version != u64::from(RELEASE_MANIFEST_SCHEMA_VERSION_V1)
            && version != u64::from(RELEASE_MANIFEST_SCHEMA_VERSION_V2)
        {
            return Err(ManifestReadError::InvalidInvariant(
                UNSUPPORTED_SCHEMA_VERSION,
            ));
        }
    }
    let manifest: ReleaseManifest = serde_json::from_value(value)?;
    manifest
        .validate_invariants()
        .map_err(ManifestReadError::InvalidInvariant)?;
    Ok(manifest)
}

pub fn read_manifest_from_path(manifest_path: &Path) -> Result<ReleaseManifest, ManifestReadError> {
    if !manifest_path.exists() {
        return Err(ManifestReadError::NotFound(manifest_path.to_path_buf()));
    }
    let content = std::fs::read_to_string(manifest_path)?;
    parse_manifest_str(&content)
}

pub fn read_manifest_from_dir(release_dir: &Path) -> Result<ReleaseManifest, ManifestReadError> {
    read_manifest_from_path(&release_dir.join("manifest.json"))
}

/// Node-API 8 combined Git/Event Store payload; digests here are raw lowercase hex.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NativeAddonComponent {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,
    pub path: String,
    pub digest: String,
    pub target: String,
    pub napi_version: u32,
    pub crate_checksums: std::collections::BTreeMap<String, String>,
}

/// Build-time provenance for fixtures and staging; never a cross-release trust constraint.
pub fn native_addon_crate_checksums() -> std::collections::BTreeMap<String, String> {
    include_str!("../../../../Cargo.lock")
        .split("[[package]]")
        .filter_map(|package| {
            let field = |name: &str| {
                package.lines().find_map(|line| {
                    line.strip_prefix(&format!("{name} = \""))
                        .and_then(|value| value.strip_suffix('"'))
                })
            };
            let name = field("name")?;
            if !["napi", "napi-derive", "napi-build"].contains(&name) {
                return None;
            }
            Some((
                format!("{}@{}", name, field("version")?),
                field("checksum")?.to_string(),
            ))
        })
        .collect()
}
