//! Shared by the golden runners: fixture loading and the inline-YAML conventions of the fixtures.
#![allow(dead_code)]
use std::path::{Path, PathBuf};

use fgos_config::schema::Schemas;
use fgos_config::scope::{judge, SourceKind};
use fgos_config::snapshot::{SessionClass, SnapshotRequest};
use serde_json::{json, Value};

pub fn contracts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts")
}

/// The whole fixture document: its cases and any shared members of its own.
pub fn fixture(file: &str) -> Value {
    let path = contracts().join("fixtures").join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}"))
}

pub fn cases(file: &str) -> Vec<Value> {
    let doc = fixture(file);
    doc["cases"]
        .as_array()
        .unwrap_or_else(|| panic!("{file}: cases"))
        .iter()
        .filter(|case| runs_here(case))
        .cloned()
        .collect()
}

/// The writer identity of a fixture: a `session` id or a `pid`.
pub fn writer(spec: &Value) -> fgos_identity::WriterIdentity {
    use fgos_identity::{Source, WriterId, WriterIdentity};
    let (id, source) = match (spec["session"].as_str(), spec["pid"].as_u64()) {
        (Some(s), _) => (WriterId::Session(s.to_string()), Source::Env),
        (_, Some(p)) => (WriterId::Pid(p as u32), Source::Pid),
        _ => panic!("writer needs session or pid"),
    };
    WriterIdentity {
        id,
        source,
        env_var: None,
        cli: None,
    }
}

/// A file is an array of lines in the fixtures.
pub fn text(lines: &Value) -> String {
    let lines: Vec<&str> = lines
        .as_array()
        .expect("lines")
        .iter()
        .map(|l| l.as_str().expect("line"))
        .collect();
    lines.join("\n") + "\n"
}

/// `(section, bytes)` of a `{section: lines}` map in the map's order. A schema gets its `$id` line
/// first unless it states one itself.
pub fn files(map: &Value, schema: bool) -> Vec<(String, Vec<u8>)> {
    let Some(map) = map.as_object() else {
        return Vec::new();
    };
    map.iter()
        .map(|(name, lines)| {
            let mut body = text(lines);
            if schema && !body.contains("$id:") {
                body = format!("$id: urn:fgos:config-schema:{name}:v1\n{body}");
            }
            (name.clone(), body.into_bytes())
        })
        .collect()
}

pub fn refs(files: &[(String, Vec<u8>)]) -> Vec<(&str, &[u8])> {
    files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect()
}

/// A fresh empty directory for one case of a runner.
pub fn temp(prefix: &str, id: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-config-{prefix}-{id}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Writes the `files` of a case (path to lines) under `dir` and names its roots: `project/`, `main/`
/// (the trusted root, when a file lies under it) and `home/.fgos/` (global; `private/accounts.yaml`).
pub fn lay_out(dir: &Path, input: &Value) -> SnapshotRequest {
    for (rel, lines) in input["files"].as_object().into_iter().flatten() {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create directory");
        std::fs::write(path, text(lines)).expect("write file");
    }
    let project = dir.join("project");
    SnapshotRequest {
        trusted_root: if dir.join("main").exists() {
            dir.join("main")
        } else {
            project.clone()
        },
        project_root: project,
        global_dir: dir.join("home/.fgos"),
        class: if input["class"] == "confined" {
            SessionClass::Confined
        } else {
            SessionClass::Unconfined
        },
    }
}

/// The section schemas and standard layer a fixture states at its top.
pub fn schemas_and_standard(
    fixture: &Value,
) -> (
    fgos_config::schema::Schemas,
    fgos_config::standard::Standard,
) {
    let schema_files = files(&fixture["schemas"], true);
    let schemas = fgos_config::schema::Schemas::parse(&refs(&schema_files)).expect("schemas");
    let standard_files = files(&fixture["standard"], false);
    let standard =
        fgos_config::standard::Standard::parse(&refs(&standard_files), &schemas).expect("standard");
    (schemas, standard)
}

/// The write of a case: its target, the revision it was computed against (`current`, `absent` or
/// `stale`), edits, reason and acknowledgement. Also the file the target is.
pub fn write_request(
    dir: &Path,
    input: &Value,
    roots: SnapshotRequest,
) -> (fgos_config::write::WriteRequest, &'static str) {
    use fgos_config::scope::SourceKind;
    use fgos_config::write::{Edit, WriteRequest};
    use sha2::{Digest, Sha256};
    let (target, file) = match input["target"].as_str() {
        Some("global") => (SourceKind::Global, "home/.fgos/config.yaml"),
        Some("accounts") => (SourceKind::Accounts, "home/.fgos/private/accounts.yaml"),
        _ => (SourceKind::Project, "project/.fgos/config.yaml"),
    };
    let expected = match input["expected"].as_str() {
        Some("absent") => None,
        Some("stale") => Some("0".repeat(64)),
        _ => std::fs::read(dir.join(file))
            .ok()
            .map(|bytes| format!("{:x}", Sha256::digest(bytes))),
    };
    let path = |p: &Value| match p.as_str().expect("path") {
        "" => Vec::new(),
        text => fgos_yaml_doc::path::parse_path(text).expect("path text"),
    };
    let edit = |e: &Value| match e.get("unset") {
        Some(p) => Edit::Unset { path: path(p) },
        None => Edit::Set {
            path: path(&e["set"]),
            value: e["value"].clone(),
        },
    };
    let request = WriteRequest {
        roots,
        lock_root: dir.join("locks"),
        target,
        expected,
        edits: input["edits"]
            .as_array()
            .expect("edits")
            .iter()
            .map(edit)
            .collect(),
        reason: input["reason"].as_str().expect("reason").to_string(),
        acknowledge_comment_loss: input["ack"] == true,
        lock_wait_ms: 2000,
        project_file_tracked: input["projectFileTracked"] == true,
    };
    (request, file)
}

/// The options of a migration run in a case directory (locks beside the files).
pub fn migrate_options(
    dir: &Path,
    accept: bool,
    dry_run: bool,
) -> fgos_config::migrate::MigrateOptions {
    fgos_config::migrate::MigrateOptions {
        accept_machine_overrides: accept,
        dry_run,
        lock_root: dir.join("locks"),
        lock_wait_ms: 2000,
    }
}

/// A config path as its key names.
pub type KeyPath = Vec<String>;

pub fn paths(list: &Value, key: &str) -> Vec<KeyPath> {
    let mut out: Vec<KeyPath> = list[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key}"))
        .iter()
        .map(|row| {
            let at = if row.is_array() { row } else { &row["path"] };
            at.as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap().to_string())
                .collect()
        })
        .collect();
    out.sort();
    out
}

pub fn at<'a>(value: &'a Value, path: &KeyPath) -> Option<&'a Value> {
    path.iter()
        .try_fold(value, |node, key| node.get(key.as_str()))
}

pub fn put(root: &mut Value, path: &KeyPath, value: Value) {
    let mut node = root;
    for key in &path[..path.len() - 1] {
        node = node
            .as_object_mut()
            .unwrap()
            .entry(key.clone())
            .or_insert_with(|| json!({}));
    }
    node.as_object_mut()
        .unwrap()
        .insert(path[path.len() - 1].clone(), value);
}

pub fn remove(root: &mut Value, path: &KeyPath) {
    let mut node = root;
    for key in &path[..path.len() - 1] {
        match node.get_mut(key.as_str()) {
            Some(next) => node = next,
            None => return,
        }
    }
    if let Some(map) = node.as_object_mut() {
        map.remove(&path[path.len() - 1]);
    }
}

/// The paths among `differences` of `source` that the project file may not hold (the scope judge
/// refuses them there): they live in the machine's global file.
pub fn machine_differences(source: &Value, differences: &[KeyPath]) -> Vec<KeyPath> {
    let (schemas, _) = Schemas::bundled().unwrap();
    differences
        .iter()
        .filter(|path| {
            let mut probe = json!({});
            put(&mut probe, path, at(source, path).unwrap().clone());
            !judge(&schemas, SourceKind::Project, &probe, None).is_empty()
        })
        .cloned()
        .collect()
}

/// Whether the case runs on this platform. A case marked `"needs": "mode-bits"` asks about permission bits, which a
/// platform with none (Windows) cannot answer: it is left out by name, never silently.
pub fn runs_here(case: &Value) -> bool {
    let needs_mode_bits = case["needs"] == "mode-bits";
    if needs_mode_bits && !cfg!(unix) {
        eprintln!("not applicable without mode bits: {}", case["id"]);
        return false;
    }
    true
}

/// A symbolic link at `at` to `target`, as `std::os::unix::fs::symlink` makes one: a directory link or a file link
/// on Windows, as `target` is on disk.
pub fn symlink(target: impl AsRef<Path>, at: impl AsRef<Path>) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, at)
    }
    #[cfg(windows)]
    {
        // A relative target is relative to the directory of the link.
        let beside = at
            .as_ref()
            .parent()
            .unwrap_or(Path::new(""))
            .join(target.as_ref());
        if beside.is_dir() {
            std::os::windows::fs::symlink_dir(target, at)
        } else {
            std::os::windows::fs::symlink_file(target, at)
        }
    }
}

/// Sets the permission bits of `path`. A platform with no mode bits (Windows) has nothing to set: a file there
/// is as private as the directory it inherits its access list from.
pub fn set_mode(path: &Path, mode: u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
    }
    #[cfg(not(unix))]
    let _ = (path, mode);
}

/// The permission bits (`0o777` mask) of `path`; Unix only, as a platform with no mode bits reports none.
#[cfg(unix)]
pub fn mode_bits(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .expect("metadata")
        .permissions()
        .mode()
        & 0o777
}

/// Asserts the permission bits of `path` are `want`, where files carry them: a platform with no mode bits has no
/// mode to assert (config spec, gate G4).
pub fn assert_mode(path: &Path, want: u32, what: &str) {
    #[cfg(unix)]
    assert_eq!(mode_bits(path), want, "{what}");
    #[cfg(not(unix))]
    let _ = (path, want, what);
}
