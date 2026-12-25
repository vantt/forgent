//! Credential renewal replays the vectors recorded from the Node module it ports
//! (`packages/execution/contracts/credentials/`, recorded by `test/golden-recorders/credentials.recorder.mjs`), and
//! proves copy, stage, write-back, the interrupted-staging sweep and refresh-ahead on a temp home against fakes for
//! the account lock and the credential probe.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use fgos_execution_engine::credentials::files::{b64url_encode, iso_from_ms, parse_date_ms};
use fgos_execution_engine::credentials::store::{pending_name, StoreJudgement, SweepOptions};
use fgos_execution_engine::credentials::*;
use serde_json::{json, Value};

const NOW: f64 = 1_780_315_200_000.0; // 2026-06-01T12:00:00Z, as recorded
const HOUR: f64 = 3_600_000.0;

fn vectors(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../contracts/credentials")
        .join(name);
    serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
    )
    .unwrap()
}

fn scratch(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "fgos-credentials-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn lay(dir: &Path, files: &Value) {
    for (rel, content) in files.as_object().unwrap() {
        let target = dir.join(rel);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, content.as_str().unwrap()).unwrap();
    }
}

fn read_tree(dir: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, current: &Path, out: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.insert(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                    fs::read_to_string(&path).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    if dir.exists() {
        walk(dir, dir, &mut out);
    }
    out
}

fn tree_of(value: &Value) -> BTreeMap<String, String> {
    value
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
        .collect()
}

fn source_of(value: &Value) -> Option<CredentialSource> {
    let object = value.as_object()?;
    Some(CredentialSource {
        kind: object.get("kind")?.as_str()?.to_owned(),
        home: object
            .get("home")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        files: object
            .get("files")
            .and_then(Value::as_array)
            .map(|f| f.iter().map(|s| s.as_str().unwrap().to_owned()).collect())
            .unwrap_or_default(),
        cli: object.get("cli").and_then(Value::as_str).map(str::to_owned),
    })
}

struct Free;
struct Held(PathBuf);
impl AccountLockGuard for Held {
    fn account_dir(&self) -> &Path {
        &self.0
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
impl AccountLocks for Free {
    fn acquire(
        &self,
        runtime_dir: &Path,
        provider: &str,
        account_id: &str,
        _: u64,
    ) -> Result<Box<dyn AccountLockGuard>, LockBusy> {
        Ok(Box::new(Held(runtime_dir.join(provider).join(account_id))))
    }
    fn try_acquire(
        &self,
        runtime_dir: &Path,
        provider: &str,
        account_id: &str,
    ) -> Option<Box<dyn AccountLockGuard>> {
        self.acquire(runtime_dir, provider, account_id, 0).ok()
    }
}

/// An account lock another seat holds for good: every acquire is refused.
struct Busy;
impl AccountLocks for Busy {
    fn acquire(
        &self,
        _: &Path,
        _: &str,
        _: &str,
        _: u64,
    ) -> Result<Box<dyn AccountLockGuard>, LockBusy> {
        Err(LockBusy)
    }
    fn try_acquire(&self, _: &Path, _: &str, _: &str) -> Option<Box<dyn AccountLockGuard>> {
        None
    }
}

// ----------------------------------------------------------------------------------------------- vectors

#[test]
fn expiry_vectors_name_each_layouts_entries_and_failure_codes() {
    let v = vectors("expiry.v1.json");
    for case in v["expiry"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let dir = scratch("expiry");
        lay(&dir, &case["files"]);
        let got = read_credential_expiry(case["layout"].as_str().unwrap(), &dir, &NoSqlite);
        let expected = &case["expected"];
        match got {
            Ok(entries) => {
                assert_eq!(expected["ok"], json!(true), "{id}");
                let want = expected["entries"].as_array().unwrap();
                assert_eq!(entries.len(), want.len(), "{id}");
                for (e, w) in entries.iter().zip(want) {
                    assert_eq!(e.key, w["key"].as_str().unwrap(), "{id}");
                    assert_eq!(e.expires_ms, w["expiresMs"].as_f64().unwrap(), "{id}");
                    assert_eq!(e.due_ms, w["dueMs"].as_f64().unwrap(), "{id}");
                }
            }
            Err(code) => {
                assert_eq!(
                    (expected["ok"].as_bool(), expected["code"].as_str()),
                    (Some(false), Some(code)),
                    "{id}"
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn pi_auth_json_without_any_oauth_entry_is_unsupported_layout() {
    let dir = scratch("pi-empty");
    fs::write(dir.join("auth.json"), "{}").unwrap();
    let got = read_credential_expiry("pi-auth-json", &dir, &NoSqlite);
    assert_eq!(got.err(), Some("unsupported-layout"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn layout_is_named_from_the_credential_source_omp_before_pi() {
    for case in vectors("expiry.v1.json")["layouts"].as_array().unwrap() {
        let got = source_of(&case["source"])
            .and_then(|s| credential_layout(&s))
            .map(Layout::name);
        assert_eq!(got, case["expected"].as_str(), "{}", case["id"]);
    }
}

#[test]
fn refresh_windows_and_constants_match_the_recorded_ones() {
    let v = vectors("expiry.v1.json");
    let c = &v["constants"];
    assert_eq!(
        DEFAULT_REFRESH_AHEAD_MIN_THRESHOLD_MS,
        c["defaultRefreshAheadMinThresholdMs"].as_f64().unwrap()
    );
    assert_eq!(
        CODEX_REFRESH_INTERVAL_MS,
        c["codexRefreshIntervalMs"].as_f64().unwrap()
    );
    assert_eq!(
        DEFAULT_RENEWAL_COOLDOWN_MS,
        c["renewalCooldownMs"].as_f64().unwrap()
    );
    assert_eq!(
        MAX_PENDING_COPIES as f64,
        c["maxPendingCopies"].as_f64().unwrap()
    );
    assert_eq!(STAGING_MIN_AGE_MS, c["stagingMinAgeMs"].as_f64().unwrap());
    for w in v["windows"].as_array().unwrap() {
        assert_eq!(
            default_refresh_ahead_threshold_ms(w["probeTimeoutMs"].as_f64().unwrap()),
            w["expected"].as_f64().unwrap()
        );
    }
}

#[test]
fn a_seat_may_not_start_on_a_login_that_would_refresh_inside_its_home() {
    for case in vectors("expiry.v1.json")["life"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let dir = scratch("life");
        lay(&dir, &case["files"]);
        let file = case["files"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        let source = CredentialSource {
            kind: "home-files".into(),
            home: dir.to_string_lossy().into_owned(),
            files: vec![file],
            cli: None,
        };
        let got = login_life_problem(
            &source,
            None,
            case["timeoutMs"].as_f64(),
            None,
            case["now"].as_f64().unwrap(),
            &NoSqlite,
        );
        assert_eq!(got.as_deref(), case["expected"].as_str(), "{id}");
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn apply_replaces_only_a_strictly_newer_entry_with_a_different_refresh_token() {
    for case in vectors("apply.v1.json")["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (source, copy) = (scratch("apply-source"), scratch("apply-copy"));
        lay(&source, &case["source"]);
        lay(&copy, &case["copy"]);
        let request = ApplyRequest {
            layout_name: case["layout"].as_str().unwrap(),
            source_home: &source,
            copy_home: &copy,
            provider: case["provider"].as_str(),
            require_future: case["requireFuture"].as_bool().unwrap(),
            now: case["now"].as_f64().unwrap(),
            sqlite: &NoSqlite,
        };
        let got = apply_renewed_credential(&request).unwrap();
        let want = &case["expected"]["result"];
        assert_eq!(got.status(), want["status"].as_str().unwrap(), "{id}");
        match &got {
            ApplyOutcome::Applied(keys) => assert_eq!(json!(keys), want["keys"], "{id}"),
            ApplyOutcome::Unchanged => assert_eq!(want["keys"], json!([]), "{id}"),
            ApplyOutcome::Unreadable(code) => {
                assert_eq!(Some(*code), want["code"].as_str(), "{id}")
            }
            ApplyOutcome::ApplyDeferred(code) => {
                assert_eq!(Some(code.as_str()), want["code"].as_str(), "{id}")
            }
        }
        assert_eq!(
            read_tree(&source),
            tree_of(&case["expected"]["sourceAfter"]),
            "{id}: the source store after it, byte for byte"
        );
        fs::remove_dir_all(source).unwrap();
        fs::remove_dir_all(copy).unwrap();
    }
}

#[test]
fn write_back_target_is_chosen_from_the_source_and_refused_when_unsafe() {
    for case in vectors("write-back.v1.json")["targets"].as_array().unwrap() {
        let args = &crate::common::native(case["args"].clone());
        let expected = crate::common::native(case["expected"].clone());
        let got = source_of(&args["credentialSource"]).and_then(|s| {
            credential_write_back_target(
                args["provider"].as_str().unwrap(),
                args["accountId"].as_str().unwrap(),
                &s,
                Path::new(args["runtimeDir"].as_str().unwrap()),
                None,
            )
        });
        assert_eq!(got.unwrap_or(Value::Null), expected, "{}", case["id"]);
    }
}

/// `<15 digits>-agent-<8 hex>` as the recorder normalises it.
fn normalised(name: &str) -> String {
    let (at, rest) = name.split_once('-').unwrap();
    assert!(
        at.len() == 15 && at.bytes().all(|b| b.is_ascii_digit()),
        "{name}"
    );
    let hexid = rest
        .strip_prefix("agent-")
        .unwrap_or_else(|| panic!("{name}"));
    assert!(
        hexid.len() == 8
            && hexid
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        "{name}"
    );
    format!("{at}-agent-<hex8>")
}

#[test]
fn write_back_stages_a_newer_login_beside_the_source_and_never_applies_it() {
    for case in vectors("write-back.v1.json")["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (source, home, runtime) = (
            scratch("wb-source"),
            scratch("wb-home"),
            scratch("wb-runtime"),
        );
        lay(&source, &case["source"]);
        lay(&home, &case["home"]);
        let provider = case["provider"].as_str().unwrap();
        let mut target = json!({ "provider": provider, "accountId": "acct", "kind": "home-files", "home": source.to_str().unwrap(), "layout": case["layout"], "runtimeDir": runtime.to_str().unwrap() });
        if let Some(store) = case["store"].as_str() {
            target["store"] = json!(store);
        }
        let got = write_back_renewed_credential(
            &home,
            Some(&target),
            case["now"].as_f64().unwrap(),
            &NoSqlite,
            &Free,
        );
        let want = &case["expected"]["result"];
        assert_eq!(
            (got.status, got.code, got.keep_home),
            (
                want["status"].as_str().unwrap(),
                want["code"].as_str(),
                want["keepHome"].as_bool().unwrap_or(false)
            ),
            "{id}"
        );

        let account = runtime.join("account-locks").join(provider).join("acct");
        let store_dir = match case["store"].as_str() {
            Some(cli) => account.join("stores").join(cli),
            None => account,
        };
        let pending = store_dir.join("pending");
        let mut staged: Vec<Value> = Vec::new();
        if pending.exists() {
            let mut names: Vec<String> = fs::read_dir(&pending)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            for name in names {
                staged.push(
                    json!({ "name": normalised(&name), "files": read_tree(&pending.join(&name)) }),
                );
            }
        }
        assert_eq!(
            json!(staged),
            case["expected"]["staged"],
            "{id}: the staged copy keeps the same file names and bytes"
        );
        assert_eq!(
            read_tree(&source),
            tree_of(&case["source"]),
            "{id}: staging never touches the source"
        );

        let retained: Vec<Value> = inspect_retained_credential_copies(&runtime, NOW, 0.0, None).into_iter().map(|c| json!({ "provider": c.provider, "accountId": c.account_id, "kind": c.kind, "stranded": c.stranded })).collect();
        assert_eq!(json!(retained), case["expected"]["retained"], "{id}");
        for dir in [source, home, runtime] {
            fs::remove_dir_all(dir).unwrap();
        }
    }
    for case in vectors("write-back.v1.json")["edge"].as_array().unwrap() {
        let home = scratch("wb-edge");
        let got = write_back_renewed_credential(
            &home,
            Some(&case["args"]).filter(|a| !a.is_null()),
            NOW,
            &NoSqlite,
            &Free,
        );
        let want = &case["expected"];
        assert_eq!(
            (got.status, got.code),
            (want["status"].as_str().unwrap(), want["code"].as_str()),
            "{}",
            case["id"]
        );
        fs::remove_dir_all(home).unwrap();
    }
}

// ----------------------------------------------------------------------------------------------- integration

fn pi_auth(refresh: &str, expires: f64) -> String {
    format!("{}\n", serde_json::to_string_pretty(&json!({ "openai-codex": { "type": "oauth", "access": "a", "refresh": refresh, "expires": expires } })).unwrap())
}

fn source_pi(home: &Path) -> CredentialSource {
    CredentialSource {
        kind: "home-files".into(),
        home: home.to_string_lossy().into_owned(),
        files: vec!["auth.json".into()],
        cli: None,
    }
}

#[test]
fn copy_makes_owner_only_files_at_the_same_relative_paths_and_refuses_what_escapes() {
    let (home, outside, dest) = (
        scratch("copy-home"),
        scratch("copy-outside"),
        scratch("copy-dest"),
    );
    fs::create_dir_all(home.join(".claude")).unwrap();
    fs::write(home.join("auth.json"), "{}").unwrap();
    fs::write(home.join(".claude/.credentials.json"), "{}").unwrap();
    fs::write(outside.join("secret"), "x").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.join("secret"), home.join("link.json")).unwrap();
    let ok = |files: &[&str], skip| {
        copy_credential_files(
            &dest,
            &home,
            &files.iter().map(|f| (*f).to_owned()).collect::<Vec<_>>(),
            &CopyOptions {
                sqlite: &NoSqlite,
                skip_missing: skip,
            },
        )
    };

    assert_eq!(
        ok(&["auth.json", ".claude/.credentials.json"], false).unwrap(),
        vec!["auth.json", ".claude/.credentials.json"]
    );
    assert_eq!(
        fs::read_to_string(dest.join(".claude/.credentials.json")).unwrap(),
        "{}"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(dest.join("auth.json"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
    assert!(ok(&["../x"], false).unwrap_err().contains("without \"..\""));
    assert!(ok(&["/etc/passwd"], false).is_err());
    assert!(ok(&["absent.json"], false)
        .unwrap_err()
        .contains("is missing"));
    assert_eq!(ok(&["absent.json"], true).unwrap(), Vec::<String>::new());
    #[cfg(unix)]
    assert!(ok(&["link.json"], false)
        .unwrap_err()
        .contains("not a regular file inside the credential home"));
    for dir in [home, outside, dest] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_pending_copy_survives_an_interrupted_staging_and_is_applied_by_the_next_renewal() {
    if !fgos_process::facts::pid_ns().is_initial {
        return;
    }
    let (source, runtime) = (scratch("pending-source"), scratch("pending-runtime"));
    fs::write(source.join("auth.json"), pi_auth("old", NOW + HOUR)).unwrap();
    let account = runtime.join("account-locks/openai-codex/acct");

    // A writer died mid-staging: its half copy sits under a hidden name beside a complete pending copy.
    let pending = account.join("pending");
    fs::create_dir_all(pending.join(".tmp-4000000-deadbeef")).unwrap();
    fs::write(
        pending.join(".tmp-4000000-deadbeef/auth.json"),
        pi_auth("newer", NOW + 9.0 * HOUR),
    )
    .unwrap();
    let complete = pending.join(pending_name(NOW, None, "0a1b2c3d"));
    fs::create_dir_all(&complete).unwrap();
    fs::write(complete.join("auth.json"), pi_auth("new", NOW + 5.0 * HOUR)).unwrap();

    // The sweep keeps the staging: the source does not prove it is not newer, and it is not empty or a duplicate.
    let resolve = |_: &str, _: &str, _: Option<&str>| StoreJudgement::Judge {
        layout: Layout::PiAuthJson,
        source_home: source.clone(),
    };
    let swept = sweep_interrupted_stagings(&SweepOptions {
        runtime_dir: &runtime,
        resolve_store: Some(&resolve),
        now: NOW,
        min_age_ms: f64::NEG_INFINITY,
        locks: &Free,
        sqlite: &NoSqlite,
    });
    assert_eq!((swept.removed, swept.kept), (0, 1));
    assert!(
        pending.join(".tmp-4000000-deadbeef/auth.json").exists(),
        "the interrupted staging still holds its login"
    );
    assert!(complete.join("auth.json").exists());
    let kinds: Vec<&str> = inspect_retained_credential_copies(&runtime, NOW, 0.0, None)
        .iter()
        .map(|c| c.kind)
        .collect();
    assert!(kinds.contains(&"pending"), "{kinds:?}");

    // The next renewal applies the pending copy and removes it once the source proves it applied.
    let probe = Never;
    let now = || NOW;
    let outcome = refresh_ahead(
        &RefreshRequest {
            provider: "openai-codex",
            account_id: "acct",
            credential_source: &source_pi(&source),
            runtime_dir: &runtime,
            home_dir: None,
        },
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(outcome.status, "fresh");
    assert!(fs::read_to_string(source.join("auth.json"))
        .unwrap()
        .contains("\"refresh\": \"new\""));
    assert!(!complete.exists(), "an applied pending copy is removed");
    assert!(
        pending.join(".tmp-4000000-deadbeef/auth.json").exists(),
        "the interrupted staging is still kept"
    );
    for dir in [source, runtime] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_staging_that_is_empty_or_a_duplicate_of_a_kept_copy_is_removed_and_one_whose_writer_lives_is_not(
) {
    if !fgos_process::facts::pid_ns().is_initial {
        return;
    }
    let runtime = scratch("sweep-runtime");
    let pending = runtime.join("account-locks/openai-codex/acct/pending");
    let kept = pending.join(pending_name(NOW, None, "0a1b2c3d"));
    fs::create_dir_all(&kept).unwrap();
    fs::write(kept.join("auth.json"), pi_auth("x", NOW)).unwrap();
    let empty = pending.join(".tmp-4000001-aaaaaaaa");
    let duplicate = pending.join(".tmp-4000002-bbbbbbbb");
    let alive = pending.join(format!(".tmp-{}-cccccccc", std::process::id()));
    for dir in [&empty, &duplicate, &alive] {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(duplicate.join("auth.json"), pi_auth("x", NOW)).unwrap();
    let swept = sweep_interrupted_stagings(&SweepOptions {
        runtime_dir: &runtime,
        resolve_store: None,
        now: NOW,
        min_age_ms: f64::NEG_INFINITY,
        locks: &Free,
        sqlite: &NoSqlite,
    });
    assert_eq!(
        (swept.removed, swept.kept),
        (2, 0),
        "the live writer's staging is never considered"
    );
    assert!(!empty.exists() && !duplicate.exists() && alive.exists() && kept.exists());
    fs::remove_dir_all(runtime).unwrap();
}

#[test]
fn pending_copies_over_the_limit_drop_only_redundant_ones() {
    let (source, runtime) = (scratch("cap-source"), scratch("cap-runtime"));
    fs::write(source.join("auth.json"), pi_auth("old", NOW + HOUR)).unwrap();
    let pending = runtime.join("account-locks/openai-codex/acct/pending");
    for i in 0..7 {
        // Two logins, the second repeated: five copies hold the same pair.
        let refresh = if i < 2 {
            format!("distinct-{i}")
        } else {
            "same".to_owned()
        };
        let dir = pending.join(format!("{:015}-aaaaaaa{i}", NOW as i64 + i));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("auth.json"), pi_auth(&refresh, NOW + 5.0 * HOUR)).unwrap();
    }
    let over = inspect_pending_copies_over_limit(&runtime, None);
    assert_eq!(over.len(), 1);
    assert_eq!(over[0].count, 7);
    let target = json!({ "provider": "openai-codex", "accountId": "acct", "kind": "home-files", "home": source.to_str().unwrap(), "layout": "pi-auth-json", "runtimeDir": runtime.to_str().unwrap() });
    let home = scratch("cap-home");
    fs::write(
        home.join("auth.json"),
        pi_auth("fresh-pane", NOW + 8.0 * HOUR),
    )
    .unwrap();
    let got = write_back_renewed_credential(&home, Some(&target), NOW + 100.0, &NoSqlite, &Free);
    assert_eq!(got.status, "staged");
    let left: Vec<String> = fs::read_dir(&pending)
        .unwrap()
        .map(|e| fs::read_to_string(e.unwrap().path().join("auth.json")).unwrap())
        .collect();
    assert_eq!(
        left.len(),
        5,
        "the surplus of three went, all of them duplicates of a login another copy holds"
    );
    for distinct in ["distinct-0", "distinct-1", "fresh-pane", "same"] {
        assert!(
            left.iter()
                .any(|t| t.contains(&format!("\"refresh\": \"{distinct}\""))),
            "{distinct} must stay"
        );
    }
    for dir in [source, runtime, home] {
        fs::remove_dir_all(dir).unwrap();
    }
}

struct Never;
impl CredentialProbe for Never {
    fn run(&self, _: &ProbeRequest<'_>, _: &dyn AccountLockGuard) -> ProbeRun {
        ProbeRun::NoProbe
    }
}

/// A probe that renews the scratch copy the way the CLI would: a new pair with a later expiry.
struct Renews {
    seen: RefCell<Vec<String>>,
    renew: bool,
}
impl CredentialProbe for Renews {
    fn run(&self, request: &ProbeRequest<'_>, _: &dyn AccountLockGuard) -> ProbeRun {
        self.seen.borrow_mut().push(
            request
                .home
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        if self.renew {
            fs::write(
                request.home.join("auth.json"),
                pi_auth("renewed", NOW + 24.0 * HOUR),
            )
            .unwrap();
        }
        ProbeRun::Ran { ok: self.renew }
    }
}

#[test]
fn refresh_ahead_renews_inside_a_scratch_copy_and_applies_it_to_the_source() {
    let (source, runtime) = (scratch("renew-source"), scratch("renew-runtime"));
    fs::write(
        source.join("auth.json"),
        pi_auth("old", NOW + 10.0 * 60_000.0),
    )
    .unwrap();
    let probe = Renews {
        seen: RefCell::new(vec![]),
        renew: true,
    };
    let now = || NOW;
    let request = RefreshRequest {
        provider: "openai-codex",
        account_id: "acct",
        credential_source: &source_pi(&source),
        runtime_dir: &runtime,
        home_dir: None,
    };
    let outcome = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(
        (outcome.status, outcome.reason.as_str()),
        ("renewed", "applied")
    );
    assert!(fs::read_to_string(source.join("auth.json"))
        .unwrap()
        .contains("\"refresh\": \"renewed\""));
    assert!(
        probe.seen.borrow()[0].starts_with("scratch-"),
        "the CLI ran on a scratch copy, never on the source"
    );
    let account = runtime.join("account-locks/openai-codex/acct");
    assert!(
        fs::read_dir(&account).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("scratch-")),
        "the scratch copy is removed"
    );
    assert!(!account.join("cooldown.json").exists());

    // A login far from expiry is left alone.
    fs::write(
        source.join("auth.json"),
        pi_auth("later", NOW + 48.0 * HOUR),
    )
    .unwrap();
    assert_eq!(
        refresh_ahead(
            &request,
            &RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
        )
        .status,
        "fresh"
    );
    for dir in [source, runtime] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn refresh_ahead_leaves_an_api_key_pi_login_alone_and_still_flags_a_broken_oauth_entry() {
    let (source, runtime) = (scratch("api-key-source"), scratch("api-key-runtime"));
    let now = || NOW;
    let probe = Never;
    let request = RefreshRequest {
        provider: "openrouter",
        account_id: "acct",
        credential_source: &source_pi(&source),
        runtime_dir: &runtime,
        home_dir: None,
    };

    let api_key_only = json!({
        "openrouter": { "type": "api_key", "key": "FAKE-API-KEY-VALUE" }
    })
    .to_string();
    fs::write(source.join("auth.json"), &api_key_only).unwrap();
    let api_key_outcome = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(
        (api_key_outcome.status, api_key_outcome.reason.as_str()),
        ("skipped", "unsupported-layout")
    );
    assert_eq!(
        fs::read_to_string(source.join("auth.json")).unwrap(),
        api_key_only
    );

    let broken_oauth = json!({
        "openrouter": { "type": "oauth", "access": "FAKE-ACCESS", "refresh": "FAKE-REFRESH" }
    })
    .to_string();
    fs::write(source.join("auth.json"), &broken_oauth).unwrap();
    let broken_outcome = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(
        (broken_outcome.status, broken_outcome.reason.as_str()),
        ("skipped", "unexpected-shape")
    );

    let non_numeric_expires = json!({
        "openrouter": { "type": "oauth", "access": "FAKE-ACCESS", "refresh": "FAKE-REFRESH", "expires": "soon" }
    })
    .to_string();
    fs::write(source.join("auth.json"), &non_numeric_expires).unwrap();
    let non_numeric_outcome = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(
        (
            non_numeric_outcome.status,
            non_numeric_outcome.reason.as_str()
        ),
        ("skipped", "unexpected-shape")
    );

    for dir in [source, runtime] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_renewal_that_returns_nothing_cools_the_account_and_leaves_the_source_untouched() {
    let (source, runtime) = (scratch("cool-source"), scratch("cool-runtime"));
    let original = pi_auth("old", NOW + 10.0 * 60_000.0);
    fs::write(source.join("auth.json"), &original).unwrap();
    let probe = Renews {
        seen: RefCell::new(vec![]),
        renew: false,
    };
    let now = || NOW;
    let request = RefreshRequest {
        provider: "openai-codex",
        account_id: "acct",
        credential_source: &source_pi(&source),
        runtime_dir: &runtime,
        home_dir: None,
    };
    let first = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(
        (first.status, first.reason.as_str()),
        ("failed", "probe-failed")
    );
    assert_eq!(
        fs::read_to_string(source.join("auth.json")).unwrap(),
        original
    );
    let cooldown =
        fs::read_to_string(runtime.join("account-locks/openai-codex/acct/cooldown.json")).unwrap();
    assert!(
        cooldown.contains(&iso_from_ms(NOW)) && cooldown.contains("probe-failed"),
        "{cooldown}"
    );
    let second = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(second.status, "cooldown");
    assert_eq!(
        probe.seen.borrow().len(),
        1,
        "the cooldown stops a second call"
    );
    for dir in [source, runtime] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_busy_account_lock_skips_the_renewal_and_a_copy_without_a_probe_never_touches_the_source() {
    let (source, runtime) = (scratch("busy-source"), scratch("busy-runtime"));
    fs::write(
        source.join("auth.json"),
        pi_auth("old", NOW + 10.0 * 60_000.0),
    )
    .unwrap();
    let now = || NOW;
    let request = RefreshRequest {
        provider: "openai-codex",
        account_id: "acct",
        credential_source: &source_pi(&source),
        runtime_dir: &runtime,
        home_dir: None,
    };
    let busy = refresh_ahead(
        &request,
        &RefreshOptions::new(&NoLocks, &Never, &NoSqlite, &now),
    );
    assert_eq!(
        (busy.status, busy.reason.as_str()),
        ("skipped", "lock-busy")
    );
    // No probe exists: the scratch copy renewed nothing, so nothing is applied.
    let none = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &Never, &NoSqlite, &now),
    );
    assert_eq!(
        (none.status, none.reason.as_str()),
        ("failed", "probe-failed")
    );
    assert!(fs::read_to_string(source.join("auth.json"))
        .unwrap()
        .contains("\"refresh\": \"old\""));
    for dir in [source, runtime] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn login_dates_parse_and_print_as_iso_and_tokens_encode_as_base64url() {
    assert_eq!(parse_date_ms("2026-06-01T12:00:00Z"), Some(NOW));
    assert_eq!(parse_date_ms("2026-06-01T13:00:00+01:00"), Some(NOW));
    assert_eq!(parse_date_ms("not a date"), None);
    assert_eq!(iso_from_ms(NOW + 123.0), "2026-06-01T12:00:00.123Z");
    assert_eq!(b64url_encode(b"{\"exp\":1}"), "eyJleHAiOjF9");
}

#[test]
fn the_accounts_module_serves_the_lock_and_probe_ports_on_the_account_directory_renewal_uses() {
    // The adapters are the only path from renewal to the real account lock and probe; nothing else proves that the
    // lock they take guards the directory renewal keeps its copies in.
    let root = scratch("accounts-wiring");
    let runtime = root.join("runtime");
    let host = fgos_execution_engine::accounts::SystemHost::new();
    let accounts =
        fgos_execution_engine::accounts::Accounts::new(&runtime, root.join("locks"), &host);
    let locks = AccountsLocks(&accounts);
    let held = locks
        .acquire(&runtime, "openai-codex", "work", 1000)
        .expect("a free account lock is taken");
    assert_eq!(
        Some(held.account_dir().to_path_buf()),
        fgos_execution_engine::accounts::state::credential_store_dir(
            &runtime,
            "openai-codex",
            "work",
            None
        )
    );
    assert!(
        locks
            .try_acquire(&runtime, "openai-codex", "work")
            .is_none(),
        "a held account lock is not taken twice"
    );
    assert!(
        locks
            .try_acquire(&root.join("elsewhere"), "openai-codex", "other")
            .is_none(),
        "a runtime directory other than the accounts' own is never locked"
    );
    let source = CredentialSource {
        kind: "home-files".into(),
        home: root.to_string_lossy().into_owned(),
        files: vec!["unknown.json".into()],
        cli: None,
    };
    let probe = AccountsProbe {
        home_dir: None,
        inherited: BTreeMap::new(),
    };
    let request = ProbeRequest {
        source: &source,
        home: &root,
        no_tools: true,
        timeout_ms: 1000,
    };
    assert!(matches!(
        probe.run(&request, held.as_ref()),
        ProbeRun::NoProbe
    ));
    drop(held);
    assert!(locks
        .try_acquire(&runtime, "openai-codex", "work")
        .is_some());
    fs::remove_dir_all(root).unwrap();
}

// ------------------------------------------------------------------------------------------ live seats

fn claude_auth(refresh: &str, expires: f64) -> String {
    json!({ "claudeAiOauth": { "accessToken": format!("FAKE-ACCESS-{refresh}"), "refreshToken": refresh, "expiresAt": expires }, "mcpOAuth": { "kept": true } }).to_string()
}

fn source_claude(home: &Path) -> CredentialSource {
    CredentialSource {
        kind: "home-files".into(),
        home: home.to_string_lossy().into_owned(),
        files: vec![".credentials.json".into()],
        cli: None,
    }
}

/// The seat homes the host records name, as given.
struct Seats(Vec<PathBuf>);
impl LiveSeatHomes for Seats {
    fn homes(&self, _: &Value) -> Vec<PathBuf> {
        self.0.clone()
    }
}

/// A call that renews nothing and answers `ok`: a good access token is used as it is.
struct Answers {
    seen: RefCell<Vec<String>>,
    ok: bool,
}
impl CredentialProbe for Answers {
    fn run(&self, request: &ProbeRequest<'_>, _: &dyn AccountLockGuard) -> ProbeRun {
        self.seen.borrow_mut().push(
            request
                .home
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        ProbeRun::Ran { ok: self.ok }
    }
}

fn seat(dir: &Path, name: &str, login: &str) -> PathBuf {
    let home = dir.join(name);
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join(".credentials.json"), login).unwrap();
    home
}

const SEAT_TIMEOUT_MS: f64 = 15.0 * 60_000.0;

#[test]
fn a_store_whose_refresh_token_a_running_seat_spent_takes_the_newest_valid_seat_login_and_the_seat_may_start(
) {
    let (source, runtime, seats) = (
        scratch("seat-source"),
        scratch("seat-runtime"),
        scratch("seats"),
    );
    fs::write(
        source.join(".credentials.json"),
        claude_auth("spent", NOW - 60_000.0),
    )
    .unwrap();
    let newest = seat(&seats, "a", &claude_auth("seat-newest", NOW + 7.0 * HOUR));
    seat(&seats, "b", &claude_auth("seat-older", NOW + 3.0 * HOUR));
    let seat_bytes = fs::read_to_string(newest.join(".credentials.json")).unwrap();
    let credential_source = source_claude(&source);
    assert!(login_life_problem(
        &credential_source,
        None,
        Some(SEAT_TIMEOUT_MS),
        None,
        NOW,
        &NoSqlite
    )
    .is_some());
    let probe = Answers {
        seen: RefCell::new(vec![]),
        ok: true,
    };
    let now = || NOW;
    let homes = Seats(vec![newest.clone(), seats.join("b")]);
    let outcome = refresh_ahead(
        &RefreshRequest {
            provider: "claude-miu",
            account_id: "acct",
            credential_source: &credential_source,
            runtime_dir: &runtime,
            home_dir: None,
        },
        &RefreshOptions {
            live_seat_homes: &homes,
            ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
        },
    );
    assert_eq!(
        (outcome.status, outcome.reason.as_str()),
        ("renewed", "live-seat")
    );
    assert_eq!(
        probe.seen.borrow().len(),
        1,
        "one call, on the copy taken, and no renewal of the spent pair"
    );
    assert!(
        probe.seen.borrow()[0].starts_with(".tmp-"),
        "the call ran on an isolated copy, never on the seat home"
    );
    let store = fs::read_to_string(source.join(".credentials.json")).unwrap();
    assert!(
        store.contains("\"seat-newest\"") && store.contains("\"kept\":true"),
        "the newest login is installed, the rest kept"
    );
    assert_eq!(
        fs::read_to_string(newest.join(".credentials.json")).unwrap(),
        seat_bytes,
        "the seat home is only read"
    );
    assert_eq!(
        login_life_problem(
            &credential_source,
            None,
            Some(SEAT_TIMEOUT_MS),
            None,
            NOW,
            &NoSqlite
        ),
        None
    );
    for dir in [source, runtime, seats] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_seat_login_older_than_the_store_or_whose_call_fails_is_never_installed_and_the_seat_is_still_refused(
) {
    let now = || NOW;
    // Older than the store: no call on it; the only call is the store's own renewal.
    let (source, runtime, seats) = (
        scratch("older-source"),
        scratch("older-runtime"),
        scratch("older-seats"),
    );
    let store = claude_auth("store", NOW + 30.0 * 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();
    let homes = Seats(vec![seat(
        &seats,
        "a",
        &claude_auth("seat", NOW + 20.0 * 60_000.0),
    )]);
    let probe = Answers {
        seen: RefCell::new(vec![]),
        ok: false,
    };
    let credential_source = source_claude(&source);
    let request = RefreshRequest {
        provider: "claude-miu",
        account_id: "acct",
        credential_source: &credential_source,
        runtime_dir: &runtime,
        home_dir: None,
    };
    let options = RefreshOptions {
        live_seat_homes: &homes,
        ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
    };
    assert_eq!(refresh_ahead(&request, &options).reason, "probe-failed");
    assert_eq!(probe.seen.borrow().len(), 1);
    assert!(probe.seen.borrow()[0].starts_with("scratch-"));
    assert_eq!(
        fs::read_to_string(source.join(".credentials.json")).unwrap(),
        store
    );
    for dir in [source, runtime, seats] {
        fs::remove_dir_all(dir).unwrap();
    }

    // A newer seat login whose call fails: nothing installed, and the life check still refuses the seat.
    let (source, runtime, seats) = (
        scratch("fail-source"),
        scratch("fail-runtime"),
        scratch("fail-seats"),
    );
    let store = claude_auth("spent", NOW - 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();
    let homes = Seats(vec![seat(
        &seats,
        "a",
        &claude_auth("seat", NOW + 7.0 * HOUR),
    )]);
    let probe = Answers {
        seen: RefCell::new(vec![]),
        ok: false,
    };
    let credential_source = source_claude(&source);
    let request = RefreshRequest {
        provider: "claude-miu",
        account_id: "acct",
        credential_source: &credential_source,
        runtime_dir: &runtime,
        home_dir: None,
    };
    let options = RefreshOptions {
        live_seat_homes: &homes,
        ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
    };
    let outcome = refresh_ahead(&request, &options);
    assert_eq!(
        (outcome.status, outcome.reason.as_str()),
        ("failed", "probe-failed")
    );
    assert_eq!(
        fs::read_to_string(source.join(".credentials.json")).unwrap(),
        store
    );
    assert!(login_life_problem(
        &credential_source,
        None,
        Some(SEAT_TIMEOUT_MS),
        None,
        NOW,
        &NoSqlite
    )
    .is_some_and(|p| p.starts_with("login-expires-before-seat-timeout")));
    for dir in [source, runtime, seats] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_running_seat_login_near_its_own_expiry_is_never_probed() {
    let (source, runtime, seats) = (
        scratch("near-source"),
        scratch("near-runtime"),
        scratch("near-seats"),
    );
    let store = claude_auth("spent", NOW - 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();
    // Ahead of now, but not by one probe call plus the margin.
    let homes = Seats(vec![seat(
        &seats,
        "a",
        &claude_auth("seat", NOW + 5.0 * 60_000.0),
    )]);
    let probe = Answers {
        seen: RefCell::new(vec![]),
        ok: false,
    };
    let credential_source = source_claude(&source);
    let now = || NOW;
    refresh_ahead(
        &RefreshRequest {
            provider: "claude-miu",
            account_id: "acct",
            credential_source: &credential_source,
            runtime_dir: &runtime,
            home_dir: None,
        },
        &RefreshOptions {
            live_seat_homes: &homes,
            ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
        },
    );
    assert!(
        probe
            .seen
            .borrow()
            .iter()
            .all(|home| home.starts_with("scratch-")),
        "no call ran on a copy of the seat login"
    );
    assert_eq!(
        fs::read_to_string(source.join(".credentials.json")).unwrap(),
        store
    );
    for dir in [source, runtime, seats] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn while_a_running_seat_shares_the_store_refresh_token_nothing_renews_it_and_its_renewed_pair_is_taken_later(
) {
    let (source, runtime, seats) = (
        scratch("share-source"),
        scratch("share-runtime"),
        scratch("share-seats"),
    );
    // 70 minutes left: outside base threshold (60 min), inside widened seat window.
    let store = claude_auth("shared", NOW + 70.0 * 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();
    let home = seat(&seats, "a", &store);
    let homes = Seats(vec![home.clone()]);
    let credential_source = source_claude(&source);
    let request = RefreshRequest {
        provider: "claude-miu",
        account_id: "acct",
        credential_source: &credential_source,
        runtime_dir: &runtime,
        home_dir: None,
    };
    let now = || NOW;
    let probe = Answers {
        seen: RefCell::new(vec![]),
        ok: true,
    };
    let options = RefreshOptions {
        live_seat_homes: &homes,
        seat_timeout_ms: Some(90.0 * 60_000.0),
        ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
    };
    let shared = refresh_ahead(&request, &options);
    assert_eq!(
        (shared.status, shared.reason.as_str()),
        ("skipped", "live-seat-owns-renewal")
    );
    assert!(
        probe.seen.borrow().is_empty(),
        "the shared refresh token is not spent"
    );
    assert_eq!(
        fs::read_to_string(source.join(".credentials.json")).unwrap(),
        store
    );

    // The seat renews inside its home: the store's refresh token is spent, the seat holds the new pair.
    fs::write(
        home.join(".credentials.json"),
        claude_auth("seat-renewed", NOW + 7.0 * HOUR),
    )
    .unwrap();
    let taken = refresh_ahead(&request, &options);
    assert_eq!(
        (taken.status, taken.reason.as_str()),
        ("renewed", "live-seat")
    );
    assert!(fs::read_to_string(source.join(".credentials.json"))
        .unwrap()
        .contains("\"seat-renewed\""));
    let owner =
        read_renewal_owner(&runtime.join("account-locks/claude-miu/acct")).expect("owner recorded");
    assert_eq!(owner.seat, home.to_string_lossy());
    assert_eq!(owner.last_renewed_at, iso_from_ms(NOW));
    let reported = format!("{shared:?}{taken:?}");
    assert!(
        !reported.contains("FAKE-ACCESS") && !reported.contains("seat-renewed"),
        "no credential value in a result"
    );
    for dir in [source, runtime, seats] {
        fs::remove_dir_all(dir).unwrap();
    }
}

/// A probe that renews a claude scratch copy the way the CLI would: a new pair with a later expiry.
struct RenewsClaude(RefCell<Vec<String>>);
impl CredentialProbe for RenewsClaude {
    fn run(&self, request: &ProbeRequest<'_>, _: &dyn AccountLockGuard) -> ProbeRun {
        self.0.borrow_mut().push(
            request
                .home
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        fs::write(
            request.home.join(".credentials.json"),
            claude_auth("renewed", NOW + 8.0 * HOUR),
        )
        .unwrap();
        ProbeRun::Ran { ok: true }
    }
}

#[test]
fn a_live_seat_near_expiry_is_renewed_and_recorded() {
    let (source, runtime, seats) = (
        scratch("near-expiry-source"),
        scratch("near-expiry-runtime"),
        scratch("near-expiry-seats"),
    );
    // 10 minutes left: below the base threshold (60 min).
    let store = claude_auth("shared", NOW + 10.0 * 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();
    let home = seat(&seats, "a", &store);
    let homes = Seats(vec![home.clone()]);
    let credential_source = source_claude(&source);
    let request = RefreshRequest {
        provider: "claude-miu",
        account_id: "acct",
        credential_source: &credential_source,
        runtime_dir: &runtime,
        home_dir: None,
    };
    let now = || NOW;
    let probe = RenewsClaude(RefCell::new(vec![]));
    let options = RefreshOptions {
        live_seat_homes: &homes,
        ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
    };
    let outcome = refresh_ahead(&request, &options);
    assert_eq!(
        (outcome.status, outcome.reason.as_str()),
        ("renewed", "applied")
    );
    assert_eq!(probe.0.borrow().len(), 1, "scratch renewal was executed");

    // The store holds the renewed pair.
    assert!(fs::read_to_string(source.join(".credentials.json"))
        .unwrap()
        .contains("\"renewed\""));

    // The live seat home also received the renewed pair so it does not end on a spent token.
    assert!(fs::read_to_string(home.join(".credentials.json"))
        .unwrap()
        .contains("\"renewed\""));

    // The renewal owner is recorded in the account directory.
    let account_dir = runtime.join("account-locks/claude-miu/acct");
    let owner = read_renewal_owner(&account_dir).expect("renewal owner recorded");
    assert_eq!(owner.seat, "fgOS refresh-ahead");
    assert_eq!(owner.last_renewed_at, iso_from_ms(NOW));

    for dir in [source, runtime, seats] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_seat_ending_leaves_a_recorded_attempt() {
    let (source, runtime, seats) = (
        scratch("ending-source"),
        scratch("ending-runtime"),
        scratch("ending-seats"),
    );
    // 10 minutes left: below the base threshold (60 min).
    let store = claude_auth("shared", NOW + 10.0 * 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();
    let home = seat(&seats, "a", &store);
    let homes = Seats(vec![home.clone()]);
    let credential_source = source_claude(&source);
    let request = RefreshRequest {
        provider: "claude-miu",
        account_id: "acct",
        credential_source: &credential_source,
        runtime_dir: &runtime,
        home_dir: None,
    };
    let now = || NOW;
    let probe = Answers {
        seen: RefCell::new(vec![]),
        ok: false, // renewal fails
    };
    let options = RefreshOptions {
        live_seat_homes: &homes,
        ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
    };
    let outcome = refresh_ahead(&request, &options);
    assert_eq!(
        (outcome.status, outcome.reason.as_str()),
        ("failed", "probe-failed")
    );

    // The failure and cooldown are recorded in account_dir.
    let account_dir = runtime.join("account-locks/claude-miu/acct");
    assert!(in_cooldown(&account_dir, DEFAULT_RENEWAL_COOLDOWN_MS, NOW));

    // The seat ends (e.g. stopped, home removed).
    fs::remove_dir_all(&home).unwrap();
    let empty_homes = Seats(vec![]);
    let post_options = RefreshOptions {
        live_seat_homes: &empty_homes,
        ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
    };

    // The next refresh / start attempt sees the recorded attempt and cooldown.
    let next_outcome = refresh_ahead(&request, &post_options);
    assert_eq!(
        (next_outcome.status, next_outcome.reason.as_str()),
        ("cooldown", "recent-failure")
    );
    let problem = login_life_problem(
        &credential_source,
        None,
        Some(15.0 * 60_000.0),
        Some(&next_outcome),
        NOW,
        &NoSqlite,
    );
    assert!(problem.is_some_and(|p| p.ends_with("; refresh-ahead: cooldown recent-failure")));

    for dir in [source, runtime, seats] {
        if dir.exists() {
            fs::remove_dir_all(dir).unwrap();
        }
    }
}

#[test]
fn the_owner_record_is_readable_for_probe_account() {
    let runtime = scratch("probe-owner-runtime");
    let account_dir = runtime.join("account-locks/claude-miu/acct");
    fs::create_dir_all(&account_dir).unwrap();

    // No record yet.
    assert_eq!(read_renewal_owner(&account_dir), None);
    assert_eq!(
        find_account_renewal_owner(&runtime, "claude-miu", "acct"),
        None
    );

    // Record an owner with a live seat directory.
    let seat_dir = scratch("probe-owner-seat");
    record_renewal_owner(&account_dir, &seat_dir.to_string_lossy(), NOW).unwrap();

    // Read back while seat is live.
    let owner = read_renewal_owner(&account_dir).expect("owner record present");
    assert_eq!(owner.seat, seat_dir.to_string_lossy());
    assert_eq!(owner.last_renewed_at, iso_from_ms(NOW));

    let found = find_account_renewal_owner(&runtime, "claude-miu", "acct").expect("found owner");
    assert_eq!(found.seat, seat_dir.to_string_lossy());
    assert_eq!(found.last_renewed_at, iso_from_ms(NOW));

    // When the seat ends (directory removed), it is shown as ended.
    fs::remove_dir_all(&seat_dir).unwrap();
    let owner_ended = read_renewal_owner(&account_dir).expect("owner record still present");
    assert_eq!(owner_ended.seat, format!("{} (ended)", seat_dir.display()));

    let found_ended =
        find_account_renewal_owner(&runtime, "claude-miu", "acct").expect("found owner");
    assert_eq!(found_ended.seat, format!("{} (ended)", seat_dir.display()));

    // Also verify display in refresh-ahead line.
    let note = refresh_ahead_note_with_owner(
        "skipped",
        Some("live-seat-owns-renewal"),
        Some(&owner_ended.seat),
    );
    assert_eq!(
        note,
        format!(
            "; refresh-ahead: skipped live-seat-owns-renewal; owner: {} (ended)",
            seat_dir.display()
        )
    );

    // Test multiple stores in account directory (deterministic choice).
    let store_b = account_dir.join("stores/b");
    let store_a = account_dir.join("stores/a");
    fs::create_dir_all(&store_b).unwrap();
    fs::create_dir_all(&store_a).unwrap();
    clear_renewal_owner(&account_dir);
    record_renewal_owner(&store_b, "fgOS refresh-ahead", NOW + 10_000.0).unwrap();
    record_renewal_owner(&store_a, "fgOS refresh-ahead", NOW + 20_000.0).unwrap();
    // store_a has newer last_renewed_at
    let chosen = find_account_renewal_owner(&runtime, "claude-miu", "acct").expect("chosen owner");
    assert_eq!(chosen.last_renewed_at, iso_from_ms(NOW + 20_000.0));

    fs::remove_dir_all(runtime).unwrap();
}

#[test]
fn renewal_with_unwritable_or_missing_seat_home_records_left_behind() {
    let (source, runtime, seats) = (
        scratch("unwritable-source"),
        scratch("unwritable-runtime"),
        scratch("unwritable-seats"),
    );
    // 10 minutes left: below base threshold (60 min)
    let store = claude_auth("shared", NOW + 10.0 * 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();

    let missing_home = seats.join("missing-seat/home");
    // Write valid credentials to missing_home first so seat_shares_refresh matches it
    fs::create_dir_all(&missing_home).unwrap();
    fs::write(missing_home.join(".credentials.json"), &store).unwrap();

    let unwritable_home = seat(&seats, "unwritable-seat", &store);

    let homes = Seats(vec![missing_home.clone(), unwritable_home.clone()]);
    let credential_source = source_claude(&source);
    let request = RefreshRequest {
        provider: "claude-miu",
        account_id: "acct",
        credential_source: &credential_source,
        runtime_dir: &runtime,
        home_dir: None,
    };
    let now = || NOW;

    // Probe that renews claude and ALSO removes missing_home mid-flight to simulate a seat ending / missing home!
    #[cfg_attr(not(unix), allow(dead_code))]
    struct RenewsAndRemoves(RefCell<Vec<PathBuf>>, PathBuf, PathBuf);
    impl CredentialProbe for RenewsAndRemoves {
        fn run(&self, request: &ProbeRequest<'_>, _: &dyn AccountLockGuard) -> ProbeRun {
            self.0.borrow_mut().push(request.home.to_owned());
            fs::write(
                request.home.join(".credentials.json"),
                claude_auth("renewed", NOW + 7.0 * HOUR),
            )
            .unwrap();
            // missing_home is deleted during renewal!
            let _ = fs::remove_dir_all(&self.1);
            // unwritable_home is made unwritable on unix
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let cred_file = self.2.join(".credentials.json");
                if cred_file.exists() {
                    let mut perms = fs::metadata(&cred_file).unwrap().permissions();
                    perms.set_mode(0o444);
                    let _ = fs::set_permissions(&cred_file, perms);
                }
                let mut perms = fs::metadata(&self.2).unwrap().permissions();
                perms.set_mode(0o555);
                let _ = fs::set_permissions(&self.2, perms);
            }
            ProbeRun::Ran { ok: true }
        }
    }

    let probe = RenewsAndRemoves(
        RefCell::new(vec![]),
        missing_home.clone(),
        unwritable_home.clone(),
    );
    let options = RefreshOptions {
        live_seat_homes: &homes,
        ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
    };
    let outcome = refresh_ahead(&request, &options);

    // It must NEVER report a clean ("renewed", "applied") when seats were left behind!
    assert_eq!(outcome.status, "renewed");
    assert_ne!(outcome.reason, "applied");
    assert!(outcome.reason.starts_with("applied left-behind:"));
    assert!(!outcome.left_behind.is_empty());

    // Both the missing home and unwritable home are recorded in left_behind with reason codes
    let left_behind_names: Vec<&str> = outcome
        .left_behind
        .iter()
        .map(|(s, _)| s.as_str())
        .collect();
    assert!(left_behind_names.contains(&missing_home.to_string_lossy().as_ref()));
    let missing_entry = outcome
        .left_behind
        .iter()
        .find(|(s, _)| s == missing_home.to_string_lossy().as_ref())
        .unwrap();
    assert_eq!(missing_entry.1, "missing-file");

    // Outcome note contains the left-behind record
    let note = outcome.note();
    assert!(note.contains("applied left-behind:"));
    assert!(note.contains(&missing_home.to_string_lossy().to_string()));

    // Store is renewed despite seats failing
    assert!(fs::read_to_string(source.join(".credentials.json"))
        .unwrap()
        .contains("\"renewed\""));

    // Cleanup permissions
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if unwritable_home.exists() {
            let mut perms = fs::metadata(&unwritable_home).unwrap().permissions();
            perms.set_mode(0o755);
            let _ = fs::set_permissions(&unwritable_home, perms);
            let cred_file = unwritable_home.join(".credentials.json");
            if cred_file.exists() {
                let mut perms = fs::metadata(&cred_file).unwrap().permissions();
                perms.set_mode(0o644);
                let _ = fs::set_permissions(&cred_file, perms);
            }
        }
    }

    for dir in [source, runtime, seats] {
        if dir.exists() {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

#[test]
fn a_login_that_cannot_outlive_the_seat_is_renewed_before_its_life_check_unless_a_running_seat_owns_its_renewal_or_no_fresh_token_could_cover_the_seat(
) {
    const SEAT: f64 = 90.0 * 60_000.0;
    let (source, runtime, seats) = (
        scratch("seat-window-source"),
        scratch("seat-window-runtime"),
        scratch("seat-window-seats"),
    );
    // 72 minutes left: outside the plain window, shorter than the seat may run.
    let store = claude_auth("short", NOW + 72.0 * 60_000.0);
    fs::write(source.join(".credentials.json"), &store).unwrap();
    let credential_source = source_claude(&source);
    let request = RefreshRequest {
        provider: "claude-miu",
        account_id: "acct",
        credential_source: &credential_source,
        runtime_dir: &runtime,
        home_dir: None,
    };
    let now = || NOW;
    let probe = RenewsClaude(RefCell::new(vec![]));
    let life = |outcome: &RefreshOutcome| {
        login_life_problem(
            &credential_source,
            None,
            Some(SEAT),
            Some(outcome),
            NOW,
            &NoSqlite,
        )
    };

    // Without the seat's timeout the login looks fresh, and the refusal says so.
    let plain = refresh_ahead(
        &request,
        &RefreshOptions::new(&Free, &probe, &NoSqlite, &now),
    );
    assert_eq!(
        (plain.status, plain.reason.as_str()),
        ("fresh", "outside-window")
    );
    assert!(
        life(&plain).is_some_and(|p| p.starts_with("login-expires-before-seat-timeout")
            && p.ends_with("; refresh-ahead: fresh outside-window"))
    );

    // A login that outlives the seat window is answered before any account lock is taken: a launch outside the
    // window never waits on another seat's lock.
    let outside = refresh_ahead(
        &request,
        &RefreshOptions {
            seat_timeout_ms: Some(30.0 * 60_000.0),
            ..RefreshOptions::new(&Busy, &probe, &NoSqlite, &now)
        },
    );
    assert_eq!(
        (outside.status, outside.reason.as_str()),
        ("fresh", "outside-window")
    );
    assert!(
        probe.0.borrow().is_empty(),
        "no renewal is spent while the login covers the seat"
    );

    // A running seat that shares the store's refresh token still owns its renewal, however long the new seat.
    let homes = Seats(vec![seat(&seats, "a", &store)]);
    let shared = refresh_ahead(
        &request,
        &RefreshOptions {
            seat_timeout_ms: Some(SEAT),
            live_seat_homes: &homes,
            ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
        },
    );
    assert_eq!(
        (shared.status, shared.reason.as_str()),
        ("skipped", "live-seat-owns-renewal")
    );
    assert!(
        probe.0.borrow().is_empty(),
        "the shared refresh token is not spent"
    );
    assert!(life(&shared)
        .is_some_and(|p| p.ends_with("; refresh-ahead: skipped live-seat-owns-renewal")));

    // A seat that even a token issued at the end of one renewal call could not cover: no renewal is spent, and the
    // refusal says why.
    const AT_CUTOFF: f64 = CLAUDE_TOKEN_LIFETIME_MS - DEFAULT_CREDENTIAL_PROBE_TIMEOUT_MS as f64;
    let at_cutoff = refresh_ahead(
        &request,
        &RefreshOptions {
            seat_timeout_ms: Some(AT_CUTOFF),
            ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
        },
    );
    assert_eq!(
        (at_cutoff.status, at_cutoff.reason.as_str()),
        ("skipped", "seat-longer-than-token-lifetime")
    );
    assert!(
        probe.0.borrow().is_empty(),
        "no renewal is spent on a seat no token can cover"
    );
    assert!(login_life_problem(
        &credential_source,
        None,
        Some(AT_CUTOFF),
        Some(&at_cutoff),
        NOW,
        &NoSqlite,
    )
    .is_some_and(|p| p.starts_with("login-expires-before-seat-timeout")
        && p.ends_with("; refresh-ahead: skipped seat-longer-than-token-lifetime")));

    // Just under that cutoff, though the window's margin keeps the window open, the login is renewed and the seat
    // is admitted.
    const JUST_UNDER: f64 = AT_CUTOFF - 60_000.0;
    let renewed = refresh_ahead(
        &request,
        &RefreshOptions {
            seat_timeout_ms: Some(JUST_UNDER),
            ..RefreshOptions::new(&Free, &probe, &NoSqlite, &now)
        },
    );
    assert_eq!(
        (renewed.status, renewed.reason.as_str()),
        ("renewed", "applied")
    );
    assert_eq!(probe.0.borrow().len(), 1);
    assert_eq!(
        login_life_problem(
            &credential_source,
            None,
            Some(JUST_UNDER),
            Some(&renewed),
            NOW,
            &NoSqlite,
        ),
        None
    );
    for dir in [source, runtime, seats] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_renewal_that_gets_a_shorter_token_than_the_assumed_lifetime_is_noticed() {
    let renewed_at = NOW;
    assert_eq!(
        Layout::ClaudeConfig.observed_lifetime_shortfall(renewed_at + 6.0 * HOUR, renewed_at),
        Some(6.0 * HOUR)
    );
    assert_eq!(
        Layout::ClaudeHome
            .observed_lifetime_shortfall(renewed_at + CLAUDE_TOKEN_LIFETIME_MS, renewed_at),
        None
    );
    // A layout with no assumed lifetime has nothing to fall short of.
    assert_eq!(
        Layout::PiAuthJson.observed_lifetime_shortfall(renewed_at + HOUR, renewed_at),
        None
    );
}

// ------------------------------------------------------------------------------------------ push into live homes

struct PushRun {
    source: PathBuf,
    runtime: PathBuf,
    seats: PathBuf,
}

impl PushRun {
    fn new(tag: &str, store_login: &str) -> Self {
        let run = Self {
            source: scratch(&format!("{tag}-source")),
            runtime: scratch(&format!("{tag}-runtime")),
            seats: scratch(&format!("{tag}-seats")),
        };
        fs::write(run.source.join(".credentials.json"), store_login).unwrap();
        run
    }

    fn refresh(&self, homes: &Seats, probe: &dyn CredentialProbe) -> RefreshOutcome {
        let credential_source = source_claude(&self.source);
        let now = || NOW;
        refresh_ahead(
            &RefreshRequest {
                provider: "claude-miu",
                account_id: "acct",
                credential_source: &credential_source,
                runtime_dir: &self.runtime,
                home_dir: None,
            },
            &RefreshOptions {
                live_seat_homes: homes,
                ..RefreshOptions::new(&Free, probe, &NoSqlite, &now)
            },
        )
    }

    fn finish(self) {
        for dir in [self.source, self.runtime, self.seats] {
            fs::remove_dir_all(dir).unwrap();
        }
    }
}

fn login_of(home: &Path) -> String {
    fs::read_to_string(home.join(".credentials.json")).unwrap()
}

fn no_renewal() -> Answers {
    Answers {
        seen: RefCell::new(vec![]),
        ok: true,
    }
}

#[test]
fn one_renewal_puts_the_stores_login_into_every_live_home_of_the_account_and_renews_the_store_once()
{
    let run = PushRun::new("push-two", &claude_auth("shared", NOW + 10.0 * 60_000.0));
    let a = seat(&run.seats, "a", &claude_auth("old-a", NOW + 5.0 * 60_000.0));
    let b = seat(&run.seats, "b", &claude_auth("old-b", NOW + 8.0 * 60_000.0));
    let probe = RenewsClaude(RefCell::new(vec![]));
    let outcome = run.refresh(&Seats(vec![a.clone(), b.clone()]), &probe);
    assert_eq!(
        (outcome.status, outcome.reason.as_str()),
        ("renewed", "applied")
    );
    assert_eq!(probe.0.borrow().len(), 1, "the store is renewed once");
    for home in [&a, &b] {
        let login = login_of(home);
        assert!(
            login.contains("\"renewed\""),
            "the home got the store's login"
        );
        assert!(!login.contains("old-"), "the home's old pair is gone");
    }
    run.finish();
}

#[test]
fn a_store_already_newer_than_a_home_updates_that_home_without_any_renewal() {
    let run = PushRun::new(
        "push-no-renewal",
        &claude_auth("store-new", NOW + 7.0 * HOUR),
    );
    let home = seat(&run.seats, "a", &claude_auth("home-old", NOW + 2.0 * HOUR));
    let probe = no_renewal();
    let outcome = run.refresh(&Seats(vec![home.clone()]), &probe);
    assert_eq!(outcome.status, "fresh");
    assert!(probe.seen.borrow().is_empty(), "nothing was renewed");
    assert!(login_of(&home).contains("\"store-new\""));
    assert!(!login_of(&home).contains("home-old"));
    assert!(login_of(&run.source).contains("\"store-new\""));
    run.finish();
}

#[test]
fn a_home_whose_own_cli_refreshed_to_a_later_login_is_left_alone() {
    // The later login is near its own expiry, so it is not taken into the store; the push must still not overwrite it.
    let run = PushRun::new("push-later", &claude_auth("store-new", NOW + 60_000.0));
    let later = claude_auth("home-later", NOW + 5.0 * 60_000.0);
    let home = seat(&run.seats, "a", &later);
    let older = seat(&run.seats, "b", &claude_auth("home-old", NOW + 10_000.0));
    run.refresh(&Seats(vec![home.clone(), older.clone()]), &no_renewal());
    assert_eq!(login_of(&home), later, "the later login is untouched");
    assert!(login_of(&older).contains("\"store-new\""));
    run.finish();
}

#[test]
fn a_home_that_is_not_one_of_the_accounts_live_homes_is_untouched() {
    let run = PushRun::new("push-other", &claude_auth("store-new", NOW + 7.0 * HOUR));
    let ours = seat(&run.seats, "ours", &claude_auth("old", NOW + 2.0 * HOUR));
    let other_login = claude_auth("other-account", NOW + 2.0 * HOUR);
    let other = seat(&run.seats, "other", &other_login);
    run.refresh(&Seats(vec![ours.clone()]), &no_renewal());
    assert!(login_of(&ours).contains("\"store-new\""));
    assert_eq!(login_of(&other), other_login);
    run.finish();
}

#[test]
fn a_home_removed_during_the_run_is_skipped_without_error_and_never_recreated() {
    let run = PushRun::new("push-vanished", &claude_auth("store-new", NOW + 7.0 * HOUR));
    let kept = seat(&run.seats, "kept", &claude_auth("old", NOW + 2.0 * HOUR));
    let gone = run.seats.join("gone");
    let outcome = run.refresh(&Seats(vec![gone.clone(), kept.clone()]), &no_renewal());
    assert!(login_of(&kept).contains("\"store-new\""));
    assert!(!gone.exists(), "a vanished home is never recreated");
    assert_eq!(outcome.left_behind.len(), 1);
    assert_eq!(outcome.left_behind[0].0, gone.to_string_lossy());
    run.finish();
}

#[test]
fn the_push_replaces_only_the_provider_entry_and_keeps_the_homes_other_keys() {
    let run = PushRun::new("push-keys", &claude_auth("store-new", NOW + 7.0 * HOUR));
    let login = json!({
        "claudeAiOauth": { "accessToken": "FAKE-ACCESS-old", "refreshToken": "old", "expiresAt": NOW + 2.0 * HOUR },
        "mcpOAuth": { "home-only": true }
    })
    .to_string();
    let home = seat(&run.seats, "a", &login);
    run.refresh(&Seats(vec![home.clone()]), &no_renewal());
    let after: Value = serde_json::from_str(&login_of(&home)).unwrap();
    assert_eq!(after["claudeAiOauth"]["refreshToken"], "store-new");
    assert_eq!(after["mcpOAuth"], json!({ "home-only": true }));
    run.finish();
}

#[cfg(unix)]
#[test]
fn a_home_whose_login_file_is_a_symlink_is_left_untouched_named_and_does_not_block_other_homes() {
    let run = PushRun::new("push-symlink", &claude_auth("store-new", NOW + 7.0 * HOUR));
    let target = run.seats.join("elsewhere.json");
    let target_login = claude_auth("elsewhere", NOW + 2.0 * HOUR);
    fs::write(&target, &target_login).unwrap();
    let linked = run.seats.join("linked");
    fs::create_dir_all(&linked).unwrap();
    std::os::unix::fs::symlink(&target, linked.join(".credentials.json")).unwrap();
    let good = seat(&run.seats, "good", &claude_auth("old", NOW + 2.0 * HOUR));
    let outcome = run.refresh(&Seats(vec![linked.clone(), good.clone()]), &no_renewal());
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        target_login,
        "the link's target is untouched"
    );
    assert!(fs::symlink_metadata(linked.join(".credentials.json"))
        .unwrap()
        .file_type()
        .is_symlink());
    assert!(login_of(&good).contains("store-new"));
    assert_eq!(outcome.left_behind.len(), 1);
    assert_eq!(outcome.left_behind[0].0, linked.to_string_lossy());
    run.finish();
}

#[test]
fn outside_the_window_a_fresh_store_still_updates_an_older_home_and_spares_a_later_one() {
    let run = PushRun::new("push-outside", &claude_auth("store-new", NOW + 7.0 * HOUR));
    let later = claude_auth("home-later", NOW + 7.0 * HOUR);
    let ahead = seat(&run.seats, "ahead", &later);
    let older = seat(
        &run.seats,
        "older",
        &claude_auth("home-old", NOW + 2.0 * HOUR),
    );
    let probe = no_renewal();
    let outcome = run.refresh(&Seats(vec![ahead.clone(), older.clone()]), &probe);
    assert!(probe.seen.borrow().is_empty(), "no renewal call");
    assert!(outcome.left_behind.is_empty());
    assert_eq!(login_of(&ahead), later);
    assert!(login_of(&older).contains("store-new"));
    run.finish();
}
