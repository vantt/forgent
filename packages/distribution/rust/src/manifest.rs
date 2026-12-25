//! Manifest types for fgOS release distributions.
//!
//! Release manifest types and field invariants, read through one door
//! ([`parse_manifest_str`] and the readers built on it).
//! See `docs/platform/packaging-distribution/contracts/release-manifest.md`.
//!
//! # Schema versions
//! - Version 1 carries its payload as `components.legacyNode` (`root`, `entry`, `digest`): the
//!   staged Node package of an older release. It may also carry `components.nativeAddon` and
//!   `requires.node`. Releases are no longer built in this shape; it is read so `fgctl repair` and a
//!   rollback can still verify and reactivate an older release.
//! - Version 2 carries its payload as `components.payload` (`root`, `digest`): shipped content
//!   with no Node entry. The release builder writes this version. It carries no `components.legacyNode`, no `components.nativeAddon` and
//!   no `requires.node`.
//! - Every manifest carries exactly one payload entry, the one its version names. Callers reach
//!   it through [`ReleaseManifest::payload`], never through the version-specific fields.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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

    /// The `files[]` entry of the shipped `fgctl`, which carries its digest, or
    /// `None` when the release ships none. A named `fgctl` must be a canonical
    /// release-relative path with a matching regular-file entry.
    pub fn fgctl_file(&self) -> Result<Option<&ManifestFileEntry>, &'static str> {
        let Some(path) = &self.entries.fgctl else {
            return Ok(None);
        };
        self.binary_file(
            path,
            "entries.fgctl must be a canonical relative path",
            "entries.fgctl must have a matching files entry",
        )
        .map(Some)
    }

    /// The `files[]` entry of the shipped `fgosd`, which carries its digest, or
    /// `None` when the release ships none. Same path rules as `fgctl`.
    pub fn fgosd_file(&self) -> Result<Option<&ManifestFileEntry>, &'static str> {
        let Some(path) = &self.entries.fgosd else {
            return Ok(None);
        };
        self.binary_file(
            path,
            "entries.fgosd must be a canonical relative path",
            "entries.fgosd must have a matching files entry",
        )
        .map(Some)
    }

    /// The `files[]` entry of the shipped `fgos-message-bus`, the part `fgosd` keeps, or `None` when the release
    /// ships none. Same path rules as `fgctl`.
    pub fn message_bus_file(&self) -> Result<Option<&ManifestFileEntry>, &'static str> {
        let Some(path) = &self.entries.message_bus else {
            return Ok(None);
        };
        self.binary_file(
            path,
            "entries.messageBus must be a canonical relative path",
            "entries.messageBus must have a matching files entry",
        )
        .map(Some)
    }

    /// The `files[]` entry of domain pack `name`'s binary, or `None` when the release ships no such pack.
    pub fn pack_file(&self, name: &str) -> Result<Option<&ManifestFileEntry>, &'static str> {
        let Some(path) = self.entries.packs.get(name) else {
            return Ok(None);
        };
        self.binary_file(
            path,
            "entries.packs must name canonical relative paths",
            "entries.packs must each have a matching files entry",
        )
        .map(Some)
    }

    /// Every shipped pack with its binary's `files[]` entry. A pack name is a lowercase word (`[a-z][a-z0-9-]*`) and
    /// its path a canonical release-relative path with a matching regular-file entry.
    pub fn pack_files(&self) -> Result<Vec<(&str, &ManifestFileEntry)>, &'static str> {
        self.entries
            .packs
            .keys()
            .map(|name| {
                let mut chars = name.chars();
                let word = chars.next().is_some_and(|c| c.is_ascii_lowercase())
                    && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                if !word {
                    return Err("entries.packs keys must be lowercase words");
                }
                let file = self.pack_file(name)?.expect("the key is present");
                Ok((name.as_str(), file))
            })
            .collect()
    }

    /// The regular-file entry of a shipped binary at the canonical release-relative `path`.
    fn binary_file(
        &self,
        path: &str,
        not_canonical: &'static str,
        no_entry: &'static str,
    ) -> Result<&ManifestFileEntry, &'static str> {
        if path.contains('\\')
            || path.contains(':')
            || path
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err(not_canonical);
        }
        self.files
            .iter()
            .find(|file| file.path == path && file.kind == "file")
            .ok_or(no_entry)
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
        self.fgctl_file()?;
        self.fgosd_file()?;
        self.message_bus_file()?;
        self.pack_files()?;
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
    /// The `fgosd` machine daemon this release ships, release-relative. Its
    /// digest is the matching `files[]` entry. Absent in releases built before
    /// `fgosd` shipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fgosd: Option<String>,
    /// The `fgos-message-bus` program this release ships, a part `fgosd` keeps. Its digest is the matching
    /// `files[]` entry. Absent in releases built before it shipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_bus: Option<String>,
    /// The domain pack binaries this release ships, by pack name (`coding` → `bin/fgos-coding`), release-relative.
    /// Each digest is the matching `files[]` entry; the host runs one for every `fgos <pack> ...` call. Absent in
    /// releases built before packs shipped.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub packs: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ComponentsInfo {
    /// Version 1's native addon entry, read as it stands and never judged: the addon was what the Node payload
    /// loaded, and its bytes are proved like any other `files[]` row. Kept so an older release still reads and
    /// round-trips; version 2 refuses it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_addon: Option<serde_json::Value>,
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
