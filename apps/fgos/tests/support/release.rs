//! A fake release a test binary can be pointed at: `release(root, packs)` writes `root/release` with its manifest.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// A stub coding pack: writes each argument on a line of `argv` and its standard input to `stdin`, prints the test's
/// `answer` and exits with the test's `code`, both files beside the release.
const STUB_PACK: &str = r#"#!/bin/sh
out="$(dirname "$0")/.."
: > "$out/argv"
for a in "$@"; do printf '%s\n' "$a" >> "$out/argv"; done
cat > "$out/stdin"
if [ -f "$out/hook" ]; then . "$out/hook"; fi
cat "$out/answer"
exit "$(cat "$out/code")"
"#;

/// A release with no Node: one content payload over the whole release tree, which declares no files (contract
/// release-manifest section 10), or only the packs `packs` names, each `(name, manifest)` with the stub as its binary.
pub(crate) fn release(root: &Path, packs: &[(&str, &str)]) {
    let dir = root.join("release");
    fs::create_dir_all(&dir).unwrap();
    let mut entries = serde_json::json!({ "fgos": "target/debug/fgos" });
    let mut files = Vec::new();
    let mut shipped = serde_json::Map::new();
    for (name, manifest) in packs {
        let (yaml, bin) = (
            format!("domains/{name}/pack.yaml"),
            format!("bin/fgos-{name}"),
        );
        fs::create_dir_all(dir.join(format!("domains/{name}"))).unwrap();
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join(&yaml), manifest).unwrap();
        fgos_process::test_support::install_script(&dir.join(&bin), STUB_PACK.as_bytes());
        for (path, bytes, mode, class) in [
            (&yaml, *manifest, "644", "immutable-doc"),
            (&bin, STUB_PACK, "755", "native-host"),
        ] {
            files.push(serde_json::json!({
                "path": path,
                "kind": "file",
                "digest": digest(bytes.as_bytes()),
                "mode": mode,
                "class": class,
            }));
        }
        shipped.insert((*name).to_owned(), serde_json::json!(bin));
    }
    if !shipped.is_empty() {
        entries["packs"] = Value::Object(shipped);
    }
    let mut manifest = serde_json::json!({
        "schemaVersion": 2,
        "artifactDigest": "sha256:pending",
        "entries": entries,
        "components": { "payload": { "root": ".", "digest": "sha256:pending" } },
        "target": { "os": "linux", "arch": "x64" },
        "stateSchemas": { "read": ["2"], "write": ["2"], "migrations": [] },
        "files": files,
    });
    let parsed = fgos_distribution::manifest::parse_manifest_str(&manifest.to_string()).unwrap();
    manifest["components"]["payload"]["digest"] =
        serde_json::json!(fgos_distribution::verify::content_payload_digest(&parsed, ".").unwrap());
    manifest.as_object_mut().unwrap().remove("artifactDigest");
    let canonical = fgos_distribution::verify::to_canonical_json(&manifest);
    manifest["artifactDigest"] = serde_json::json!(digest(canonical.as_bytes()));
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();
}
