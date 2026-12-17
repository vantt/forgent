//! The private detail store: `.fgos/observe/private/<writerId>.jsonl`, text that must never enter a git-tracked file
//! (people's words, transcript excerpts, output that may hold credentials), kept beside the record that names it.
//!
//! The store knows no producer: a line is `{recordId, ts, text}`, keyed by the id of the record that carries the
//! reference. It appends through the shard door under the observe lock, and before its first line it writes
//! `.fgos/observe/private/.gitignore` holding `*`, so the store ignores itself in every project without touching the
//! project's own `.gitignore`. Callers hand in text already redacted and capped (the friction door does both).

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;

use serde_json::{json, Value};

use crate::shard::{self, StoredRecord, TornTail, UnsafeShard};
use crate::store_lock::acquire_store_lock;
use crate::time::now_iso;

/// The store's directory name under `.fgos/observe/`.
pub const PRIVATE_STORE: &str = "private";

/// Writes `<dir>/.gitignore` holding `*` unless one is already there; a link in its place is refused.
fn ignore_itself(dir: &Path) -> io::Result<()> {
    match shard::open_regular(
        &dir.join(".gitignore"),
        OpenOptions::new().write(true).create_new(true),
    ) {
        Ok(mut file) => {
            file.write_all(b"*\n")?;
            file.sync_all()
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

/// Appends `text` under `record_id` to the current writer's shard of the store.
pub fn append(root: &Path, record_id: &str, text: &str) -> Result<(), String> {
    let line =
        shard::encode_line(&json!({ "recordId": record_id, "ts": now_iso(), "text": text }))?;
    let _lock = acquire_store_lock(root).map_err(|e| e.to_string())?;
    let shard_path = shard::shard_path(root, PRIVATE_STORE).map_err(|e| e.to_string())?;
    if let Some(dir) = shard_path.parent() {
        ignore_itself(dir)
            .map_err(|e| format!("cannot write the private store's ignore file: {e}"))?;
    }
    shard::append_lines(root, PRIVATE_STORE, TornTail::Heal, &[line])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The text stored under `record_id`, the last one if a record was stored twice; `None` when this checkout holds
/// none or the store cannot be read.
pub fn read(root: &Path, record_id: &str) -> Option<String> {
    let store = shard::read_store(root, PRIVATE_STORE, UnsafeShard::Report).ok()?;
    store
        .records
        .into_iter()
        .rev()
        .find(|StoredRecord { value, .. }| {
            value.get("recordId").and_then(Value::as_str) == Some(record_id)
        })
        .and_then(|stored| {
            stored
                .value
                .get("text")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::ObserveRequest;
    use crate::friction_cli::dispatch;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    const OWNER_WORDS: &str = "khoan, cái này là gì";

    fn temp_root(tag: &str) -> PathBuf {
        let tmp = std::env::temp_dir().join(format!("fgos-priv-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        tmp
    }

    fn friction(root: &Path, sub: &str, args: &[&str]) -> Result<Value, String> {
        dispatch(&ObserveRequest {
            operation: "friction".to_owned(),
            sub: sub.to_owned(),
            args: args.iter().map(|a| a.to_string()).collect(),
            root: root.to_path_buf(),
            stdin: None,
        })
    }

    fn record(root: &Path, subject: &str, extra: &[&str]) -> Value {
        let mut args = vec![
            "--subject",
            subject,
            "--layer",
            "owner-communication",
            "--error-class",
            "owner-asked-back",
            "--disposition",
            "advisory",
            "--producer",
            "test",
        ];
        args.extend_from_slice(extra);
        let answer = friction(root, "record", &args).unwrap();
        assert_eq!(answer["ok"], true, "{answer}");
        answer
    }

    fn every_file_bytes(dir: &Path, out: &mut Vec<u8>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                every_file_bytes(&path, out);
            } else {
                out.extend(fs::read(&path).unwrap());
            }
        }
    }

    #[test]
    fn a_private_detail_leaves_no_byte_in_the_records_store_and_show_reads_it_back_while_a_plain_detail_stays_on_the_record(
    ) {
        let root = temp_root("words");
        let answer = record(
            &root,
            "session:s-priv",
            &["--detail", OWNER_WORDS, "--private-detail"],
        );
        let id = answer["id"].as_str().unwrap();
        let mut records = Vec::new();
        every_file_bytes(&root.join(".fgos/observe/records"), &mut records);
        assert!(!records.is_empty(), "the record was stored");
        let needle = OWNER_WORDS.as_bytes();
        assert!(
            !records.windows(needle.len()).any(|w| w == needle),
            "the private detail reached the records store"
        );
        assert!(String::from_utf8_lossy(&records)
            .contains(&format!("\"fgos.friction.detail_ref\":\"{id}\"")));
        assert_eq!(read(&root, id).as_deref(), Some(OWNER_WORDS));
        let shown = friction(&root, "show", &["session:s-priv"]).unwrap();
        assert_eq!(shown["records"][0]["detail"], OWNER_WORDS, "{shown}");
        let listed = friction(&root, "list", &[]).unwrap().to_string();
        assert!(
            !listed.contains(OWNER_WORDS),
            "list printed the private text"
        );

        record(&root, "session:s-plain", &["--detail", "plain words"]);
        let shown = friction(&root, "show", &["session:s-plain"]).unwrap();
        assert_eq!(shown["records"][0]["detail"], "plain words");

        let refused = friction(
            &root,
            "record",
            &[
                "--subject",
                "session:s",
                "--layer",
                "tool",
                "--error-class",
                "x",
                "--disposition",
                "advisory",
                "--producer",
                "test",
                "--private-detail",
            ],
        )
        .unwrap_err();
        assert!(refused.starts_with("friction-invalid-input:"), "{refused}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn show_names_the_detail_ref_when_this_checkout_holds_no_private_text() {
        let root = temp_root("elsewhere");
        let id = record(
            &root,
            "session:s-gone",
            &["--detail", OWNER_WORDS, "--private-detail"],
        )["id"]
            .as_str()
            .unwrap()
            .to_owned();
        fs::remove_dir_all(root.join(".fgos/observe/private")).unwrap();
        let shown = friction(&root, "show", &["session:s-gone"]).unwrap();
        assert_eq!(shown["records"][0]["detailRef"], id.as_str(), "{shown}");
        assert_eq!(shown["records"][0]["detail"], "");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_private_store_is_ignored_by_git_in_a_fresh_repository() {
        let root = temp_root("git");
        let git = |args: &[&str]| {
            Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args)
                .output()
                .unwrap()
        };
        assert!(git(&["init", "-q"]).status.success());
        record(
            &root,
            "session:s-git",
            &["--detail", OWNER_WORDS, "--private-detail"],
        );
        let shard = fs::read_dir(root.join(".fgos/observe/private"))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|x| x == "jsonl"))
            .expect("a private shard was written");
        let relative = shard
            .strip_prefix(&root)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let checked = git(&["check-ignore", "-q", &relative]);
        assert!(checked.status.success(), "{relative} is not ignored");
        let _ = fs::remove_dir_all(&root);
    }
}
