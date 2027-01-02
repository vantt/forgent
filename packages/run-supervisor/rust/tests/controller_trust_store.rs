//! Replays the vectors recorded from (retired Node module `src/run-supervisor/trust-store.mjs`; last at `85760c6f2`)
//! (`packages/run-supervisor/contracts/controller/trust-store.v1.json`): every call must answer, write and
//! refuse exactly as the Node module did, byte for byte in the stores it rewrites.

use fgos_process::vector_paths::{
    json_escaped, native, native_string_text, native_text, posix, posix_text,
};
use fgos_run_supervisor::controller::trust_store::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// `FGOS_STATE_ROOT` is process-wide and the trust-store lock lives under it: tests that touch it run one at a time.
static STATE_ROOT: Mutex<()> = Mutex::new(());

fn vectors() -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/controller/trust-store.v1.json");
    serde_json::from_str(&fs::read_to_string(path).expect("vector file")).expect("vector json")
}

fn to_value(json: &Json) -> Value {
    match json {
        Json::Null => Value::Null,
        Json::Bool(b) => json!(b),
        Json::Num(n) => json!(n),
        Json::Str(s) => json!(s),
        Json::Arr(items) => Value::Array(items.iter().map(to_value).collect()),
        Json::Obj(entries) => Value::Object(
            entries
                .iter()
                .map(|(k, v)| (k.clone(), to_value(v)))
                .collect(),
        ),
    }
}

/// `text` with `$DIR` written as the directory `dir`. The path that follows it (up to a quote, a colon, a space or an
/// escape) is joined with this platform's separator. `escaped` is for text that sits inside a JSON or TOML string,
/// where each backslash is written twice.
fn dir_in_text(text: &str, dir: &str, escaped: bool) -> String {
    let spell = |plain: &str| {
        if escaped {
            json_escaped(plain)
        } else {
            plain.to_owned()
        }
    };
    let separator = spell(std::path::MAIN_SEPARATOR_STR);
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("$DIR") {
        out.push_str(&rest[..at]);
        out.push_str(&spell(dir));
        rest = &rest[at + "$DIR".len()..];
        let end = rest.find(['"', ':', ' ', '\n', '\\']).unwrap_or(rest.len());
        let (path, tail) = rest.split_at(end);
        out.push_str(&path.replace('/', &separator));
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, base, out);
        } else {
            out.insert(
                path.strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
                fs::read_to_string(&path).unwrap(),
            );
        }
    }
}

fn skipped(list: &[HookTrustSkipped]) -> Value {
    Value::Array(
        list.iter()
            .map(|s| json!({"key": s.key, "reason": s.reason}))
            .collect(),
    )
}

fn text(call: &Value, key: &str, dir: &str) -> Option<String> {
    call.get(key)
        .and_then(Value::as_str)
        .map(|s| native_text(&dir_in_text(s, dir, false)))
}

fn run_case(call: &Value, dir: &Path) -> Result<Value, TrustStoreError> {
    let d = dir.to_string_lossy().into_owned();
    let at = |key: &str| dir.join(call[key].as_str().unwrap_or(""));
    let project = text(call, "project", &d).unwrap_or_default();
    let repo_root = text(call, "repoRoot", &d).unwrap_or_default();
    let root = call
        .get("root")
        .and_then(Value::as_str)
        .map(|r| dir.join(r));
    let platform = call
        .get("platform")
        .and_then(Value::as_str)
        .unwrap_or("linux");
    Ok(match call["fn"].as_str().unwrap() {
        "readTrust" => json!(read_trust(&at("path"), &project)?),
        "seedTrust" => json!(seed_trust(&at("path"), &project, &repo_root)?),
        "seedClaudeConfigTrust" => json!(seed_claude_config_trust(
            &at("path"),
            &project,
            &repo_root,
            &at("root")
        )?),
        "readCodexTrust" => json!(read_codex_trust(&at("path"), &project)?),
        "seedCodexTrust" => json!(seed_codex_trust(
            &at("path"),
            &project,
            &repo_root,
            root.as_deref()
        )?),
        "removeCodexTrust" => json!(remove_codex_trust(&at("path"), &project)?),
        "codexHookTrustHash" => {
            let handler = Json::parse(&call["handler"].to_string()).unwrap();
            json!(codex_hook_trust_hash(
                call["event"].as_str().unwrap(),
                call.get("matcher").and_then(Value::as_str),
                &handler,
                platform
            ))
        }
        "codexHookTrustEntries" => {
            let found = codex_hook_trust_entries(&at("path"), platform)?;
            json!({"entries": found.entries.iter().map(|e| json!({"key": e.key, "hash": e.hash})).collect::<Vec<_>>(), "skipped": skipped(&found.skipped)})
        }
        "seedCodexHookTrust" => {
            let seeded = seed_codex_hook_trust(
                &at("path"),
                &project,
                &repo_root,
                root.as_deref(),
                platform,
            )?;
            json!({"keys": seeded.keys, "skipped": skipped(&seeded.skipped)})
        }
        "readAgyTrust" => json!(read_agy_trust(&at("path"), &project)),
        "readAgyStore" => to_value(&read_agy_store(&at("path"))?),
        "seedAgyTrust" => json!(seed_agy_trust(
            &at("path"),
            &project,
            &repo_root,
            root.as_deref()
        )?),
        "removeAgyTrust" => json!(remove_agy_trust(&at("path"), &project)?),
        other => panic!("unknown vector function {other}"),
    })
}

fn scratch(label: &str) -> PathBuf {
    let dir = fgos_process::test_support::temp_dir()
        .join(format!("fgos-trust-vectors-{}-{label}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn every_recorded_trust_store_call_answers_and_writes_as_node_did() {
    // The machine lock `seedTrust` takes lives under the state root: keep it inside the scratch space.
    let _serial = STATE_ROOT.lock().unwrap_or_else(|e| e.into_inner());
    let state = scratch("state");
    std::env::set_var("FGOS_STATE_ROOT", &state);
    let doc = vectors();
    let cases = doc["cases"].as_array().unwrap();
    assert!(cases.len() >= 50, "the vector file lost cases");
    for (index, case) in cases.iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let dir = scratch(&index.to_string());
        let d = dir.to_string_lossy().into_owned();
        for (rel, body) in case["files"].as_object().unwrap() {
            let file = dir.join(rel);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            // A recorded store holds POSIX paths inside its JSON or TOML strings; they are spelled for this platform.
            let body = dir_in_text(body.as_str().unwrap(), &d, true);
            fs::write(&file, native_string_text(&body)).unwrap();
        }
        #[cfg(unix)]
        for (rel, mode) in case
            .get("modeFiles")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(
                dir.join(rel),
                fs::Permissions::from_mode(mode.as_u64().unwrap() as u32),
            )
            .unwrap();
        }
        let outcome = run_case(&case["call"], &dir);
        match (&outcome, case.get("error")) {
            (Ok(got), None) => {
                assert_eq!(
                    posix(got.clone()),
                    posix(native(case["result"].clone().tap_dir(&d))),
                    "{name}: result"
                )
            }
            (Err(err), Some(want)) => assert_eq!(
                err.code,
                want["code"].as_str().unwrap(),
                "{name}: error code ({})",
                err.message
            ),
            (got, want) => panic!("{name}: answered {got:?}, recorded {want:?}"),
        }
        let mut after = BTreeMap::new();
        walk(&dir, &dir, &mut after);
        let after: BTreeMap<String, String> = after
            .into_iter()
            .map(|(k, v)| (k, posix_text(&v.replace(&json_escaped(&d), "$DIR"))))
            .collect();
        let want: BTreeMap<String, String> = case["after"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), posix_text(v.as_str().unwrap())))
            .collect();
        assert_eq!(after, want, "{name}: files after the call");
        #[cfg(unix)]
        for (rel, mode) in case["modes"].as_object().unwrap() {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(dir.join(rel)).unwrap().permissions().mode() & 0o777,
                mode.as_u64().unwrap() as u32,
                "{name}: mode of {rel}"
            );
        }
        let _ = fs::remove_dir_all(&dir);
    }
    let _ = fs::remove_dir_all(&state);
}

/// The recorded results carry `$DIR` for the scratch directory; put it back.
trait TapDir {
    fn tap_dir(self, dir: &str) -> Value;
}

impl TapDir for Value {
    fn tap_dir(self, dir: &str) -> Value {
        fn put(value: Value, dir: &str) -> Value {
            match value {
                Value::String(text) => Value::String(dir_in_text(&text, dir, false)),
                Value::Array(items) => {
                    Value::Array(items.into_iter().map(|v| put(v, dir)).collect())
                }
                Value::Object(map) => {
                    Value::Object(map.into_iter().map(|(k, v)| (k, put(v, dir))).collect())
                }
                other => other,
            }
        }
        put(self, dir)
    }
}

#[test]
fn the_ordered_json_keeps_key_order_and_writes_as_javascript_does() {
    let text = "{\"b\":[1,2.5,1e21],\"a\":{\"z\":null,\"y\":\"\\u0001\u{e9}\"}}";
    let json = Json::parse(text).unwrap();
    assert_eq!(
        json.compact(),
        "{\"b\":[1,2.5,1e+21],\"a\":{\"z\":null,\"y\":\"\\u0001\u{e9}\"}}"
    );
    assert!(json.pretty().starts_with("{\n  \"b\": [\n    1,"));
}

#[test]
fn every_edit_of_a_shared_trust_store_is_refused_busy_while_the_store_lock_is_held() {
    use fgos_holder_lock::{
        acquire, lock_root, release, Acquire, Mode, Resource, Wait, DEFAULT_KILL_WAIT_MS,
    };
    let _serial = STATE_ROOT.lock().unwrap_or_else(|e| e.into_inner());
    let state = scratch("lock-state");
    std::env::set_var("FGOS_STATE_ROOT", &state);
    let dir = scratch("lock-stores");
    let d = dir.to_string_lossy().into_owned();
    let project = format!("{d}/work");
    let root = format!("{d}/repo");
    // A TOML basic string escapes a backslash, as a Windows path needs.
    let (toml_root, toml_project) = (json_escaped(&root), json_escaped(&project));
    let codex_seeded = format!("[projects.\"{toml_root}\"]\ntrust_level = \"trusted\"\n");
    let codex_with_project =
        format!("{codex_seeded}\n[projects.\"{toml_project}\"]\ntrust_level = \"trusted\"\n");
    let agy_seeded = json!({ "trustedWorkspaces": [root] }).to_string();
    let agy_with_project = json!({ "trustedWorkspaces": [root, project] }).to_string();
    let seed_codex = dir.join("seed-codex.toml");
    let seed_agy = dir.join("seed-agy.json");
    let drop_codex = dir.join("drop-codex.toml");
    let drop_agy = dir.join("drop-agy.json");
    fs::write(&seed_codex, &codex_seeded).unwrap();
    fs::write(&seed_agy, &agy_seeded).unwrap();
    fs::write(&drop_codex, &codex_with_project).unwrap();
    fs::write(&drop_agy, &agy_with_project).unwrap();

    // Lock held: each edit is refused `store-busy` and leaves its store untouched. The four wait in parallel,
    // so the held case costs one lock wait.
    fs::create_dir_all(lock_root()).unwrap();
    let resource = Resource::new(
        "agent-trust-store",
        lock_root().join("agent-trust-store.lock"),
    );
    let handle = match acquire(&resource, Mode::Ex, Wait::Ms(0), DEFAULT_KILL_WAIT_MS) {
        Acquire::Acquired(handle) => handle,
        _ => panic!("the test could not take the trust-store lock"),
    };
    let refused: Vec<(&str, &str)> = std::thread::scope(|scope| {
        let jobs = [
            scope.spawn(|| {
                let out = seed_codex_trust(&seed_codex, &project, &root, None);
                ("seedCodexTrust", out)
            }),
            scope.spawn(|| {
                (
                    "removeCodexTrust",
                    remove_codex_trust(&drop_codex, &project),
                )
            }),
            scope.spawn(|| {
                let out = seed_agy_trust(&seed_agy, &project, &root, None);
                ("seedAgyTrust", out)
            }),
            scope.spawn(|| ("removeAgyTrust", remove_agy_trust(&drop_agy, &project))),
        ];
        jobs.into_iter()
            .map(|job| {
                let (name, outcome) = job.join().unwrap();
                (name, outcome.expect_err(name).code)
            })
            .collect()
    });
    let _ = release(handle);
    for (name, code) in &refused {
        assert_eq!(*code, "store-busy", "{name} with the lock held");
    }
    assert_eq!(fs::read_to_string(&seed_codex).unwrap(), codex_seeded);
    assert_eq!(fs::read_to_string(&seed_agy).unwrap(), agy_seeded);
    assert_eq!(fs::read_to_string(&drop_codex).unwrap(), codex_with_project);
    assert_eq!(fs::read_to_string(&drop_agy).unwrap(), agy_with_project);

    // Lock free: the same four edits succeed.
    assert!(seed_codex_trust(&seed_codex, &project, &root, None).unwrap());
    assert!(seed_agy_trust(&seed_agy, &project, &root, None).unwrap());
    assert!(remove_codex_trust(&drop_codex, &project).unwrap());
    assert!(remove_agy_trust(&drop_agy, &project).unwrap());
    let written = json_escaped(&project);
    assert!(fs::read_to_string(&seed_codex).unwrap().contains(&written));
    assert!(fs::read_to_string(&seed_agy).unwrap().contains(&written));
    assert!(!fs::read_to_string(&drop_codex).unwrap().contains(&written));
    assert!(!fs::read_to_string(&drop_agy).unwrap().contains(&written));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&state);
}
