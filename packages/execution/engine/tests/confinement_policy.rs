//! Proof of the confinement policy module against the vectors the Node originals recorded
//! (`packages/execution/contracts/confinement-policy/`, a fixed corpus: its recorder and the Node modules it ran are deleted).
//!
//! One test per behaviour; each replays every recorded case of that behaviour and reports all that differ at once.
//! Fixtures are built in a fresh temp directory and `$ROOT` in a vector stands for it.

use crate::common;

use std::fs;
use std::path::{Path, PathBuf};

use fgos_execution_engine::confinement::policy::*;
use fgos_run_supervisor::machine_capacity::inbox_dir;
use serde_json::{json, Value};

// ------------------------------------------------------------------ vectors and helpers

fn vectors(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../contracts/confinement-policy")
        .join(name);
    serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
    )
    .expect("vector file is JSON")
}

fn cases<'a>(file: &'a Value, group: &str) -> &'a Vec<Value> {
    file[group]
        .as_array()
        .unwrap_or_else(|| panic!("vector group {group}"))
}

/// Collects mismatches so one run names every case that differs.
#[derive(Default)]
struct Report(Vec<String>);

impl Report {
    fn expect(&mut self, case: &Value, actual: Value, expected: &Value) {
        if &actual != expected {
            self.0.push(format!(
                "{}\n  expected {expected}\n  actual   {actual}",
                case["name"]
            ));
        }
    }
    fn finish(self, behaviour: &str) {
        assert!(
            self.0.is_empty(),
            "{behaviour}: {} case(s) differ\n{}",
            self.0.len(),
            self.0.join("\n")
        );
    }
}

/// What a recorded run answered, as `{ ok }` or `{ error, code? }`.
fn answer(case: &Value) -> Value {
    match case.get("error") {
        Some(error) => json!({ "error": error }),
        None => json!({ "ok": case.get("ok").cloned().unwrap_or(Value::Null) }),
    }
}

fn policy_error(result: Result<(), ConfinementPolicyError>) -> Value {
    match result {
        Ok(()) => json!({ "ok": null }),
        Err(err) => json!({ "error": err.0 }),
    }
}

/// Runs a policy validator on a case input and compares both its answer and the document it leaves behind.
/// `returns_input`: the Node validator hands the checked document back as its answer.
fn check_mutating(
    report: &mut Report,
    case: &Value,
    input: &str,
    returns_input: bool,
    run: impl FnOnce(&mut Value) -> Result<(), ConfinementPolicyError>,
) {
    let mut value = case[input].clone();
    let got = policy_error(run(&mut value));
    let shown = if returns_input && got.get("error").is_none() {
        json!({ "ok": value.clone() })
    } else {
        got.clone()
    };
    report.expect(case, shown, &answer(case));
    if got.get("error").is_none() {
        report.expect(case, value, &case["after"]);
    }
}

// ------------------------------------------------------------------ policy: vocabulary and shape

#[test]
fn vocabulary_names_match_what_the_node_originals_export() {
    let file = vectors("policy.v1.json");
    let c = &file["constants"];
    let strings = |v: &Value| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(strings(&c["builtinPolicyIds"]), BUILTIN_POLICY_IDS);
    for id in BUILTIN_POLICY_IDS {
        assert_eq!(
            builtin_policy(id).as_ref(),
            Some(&c["builtinPolicies"][id]),
            "built-in policy {id}"
        );
    }
    assert_eq!(builtin_policy("nope"), None);
    assert_eq!(strings(&c["confinementModes"]), CONFINEMENT_MODES);
    let axes: Value = CONTROL_AXES
        .iter()
        .map(|(name, values)| (name.to_string(), json!(values)))
        .collect();
    assert_eq!(axes, c["controlAxes"]);
    assert_eq!(
        strings(
            &c["controlAxes"]
                .as_object()
                .unwrap()
                .keys()
                .map(|k| json!(k))
                .collect()
        ),
        CONTROL_AXES.map(|(n, _)| n)
    );
    let levels: Value = GRANT_ACCESS_LEVELS
        .iter()
        .map(|(name, level)| (name.to_string(), json!(level)))
        .collect();
    assert_eq!(levels, c["grantAccessLevels"]);
    assert_eq!(c["workspacePathsResource"], WORKSPACE_PATHS_RESOURCE);
    assert_eq!(c["mailboxRecordResource"], MAILBOX_RECORD_RESOURCE);
    assert_eq!(c["peerSessionsResource"], PEER_SESSIONS_RESOURCE);
    assert_eq!(
        c["projectTranscriptsResource"],
        PROJECT_TRANSCRIPTS_RESOURCE
    );
    assert_eq!(strings(&c["blindHiddenRoots"]), BLIND_HIDDEN_ROOTS);
    assert_eq!(strings(&c["machinePrivateRoots"]), MACHINE_PRIVATE_ROOTS);
    assert_eq!(c["defaultSeatTimeoutMs"], DEFAULT_SEAT_TIMEOUT_MS);
    assert_eq!(c["sessionSocketDir"], SESSION_SOCKET_DIR);
}

#[test]
fn network_filter_rules_refuse_what_node_refused_and_canonicalise_cidrs_the_same_way() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "networkFilter") {
        let frozen = case["frozen"].as_bool().unwrap();
        check_mutating(&mut report, case, "input", false, |v| {
            validate_network_filter_shape(v, "networkFilter", frozen)
        });
    }
    report.finish("network filter shape");
}

#[test]
fn policy_document_shape_is_closed_and_judged_like_node_judged_it() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "policyShape") {
        let frozen = case["frozen"].as_bool().unwrap();
        check_mutating(&mut report, case, "input", true, |v| {
            validate_confinement_policy_shape(v, "policy", frozen)
        });
    }
    report.finish("policy shape");
}

/// No existing test proves this: the recorded shape vectors predate the `project-transcripts` grant and its `drafts`.
#[test]
fn project_transcripts_grant_may_name_its_drafts_directory_and_no_other_grant_may() {
    let policy = |grant: Value| {
        let mut doc = builtin_policy("host-write-denied").unwrap();
        doc["grants"].as_array_mut().unwrap().push(grant);
        validate_confinement_policy_shape(&mut doc, "policy", false)
    };
    assert!(policy(json!({ "resource": PROJECT_TRANSCRIPTS_RESOURCE, "access": "read", "scope": "dispatch", "optional": false, "drafts": "coach" })).is_ok());
    let refused = policy(json!({ "resource": MAILBOX_RECORD_RESOURCE, "access": "read-write", "scope": "dispatch", "drafts": "coach" }))
        .unwrap_err();
    assert!(
        refused.0.contains("unknown key \"drafts\""),
        "{}",
        refused.0
    );
}

#[test]
fn workspace_paths_grant_refuses_absolute_climbing_fgos_and_glob_entries_by_name() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "workspacePaths") {
        let got = policy_error(validate_workspace_paths(Some(&case["input"]), "grant"));
        report.expect(case, got, &answer(case));
    }
    report.finish("workspace paths");
}

#[test]
fn capability_confinement_shape_accepts_only_the_declared_modes_and_keys() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "capabilityShape") {
        let got = match validate_capability_confinement_shape(&case["input"], "cap") {
            Ok(()) => json!({ "ok": case["input"] }),
            Err(err) => json!({ "error": err.0 }),
        };
        report.expect(case, got, &answer(case));
    }
    report.finish("capability confinement shape");
}

#[test]
fn invocation_override_may_only_harden_controls_narrow_grants_and_shrink_the_filter() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "overrideShape") {
        let base = case["base"]
            .as_str()
            .map(|name| file["overrideBases"][name].clone());
        let mode = case["baseMode"].as_str().unwrap().to_string();
        check_mutating(&mut report, case, "override", true, |v| {
            validate_override_confinement_shape(v, base.as_ref(), "override", &mode)
        });
    }
    report.finish("override shape");
}

#[test]
fn legacy_flags_and_loose_controls_normalise_into_one_policy_document() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "legacyNormalization") {
        let got = json!({ "ok": normalize_legacy_confinement(&case["input"]) });
        report.expect(case, got, &answer(case));
    }
    report.finish("legacy normalization");
}

#[test]
fn policy_lookup_prefers_built_ins_and_ignores_blank_or_unknown_ids() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "resolvePolicy") {
        let found = case["id"].as_str().and_then(|id| {
            resolve_confinement_policy(id, case.get("custom").filter(|c| !c.is_null()))
        });
        report.expect(case, json!({ "ok": found }), &answer(case));
    }
    report.finish("policy lookup");
}

#[test]
fn posture_maps_to_one_policy_and_anything_but_workspace_write_is_read_only() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "posture") {
        let custom = case["ctx"]
            .get("runnerConfig")
            .and_then(|r| r.get("confinementPolicies"));
        let posture = resolve_posture(
            case["binding"].get("posture").and_then(Value::as_str),
            custom,
        );
        let got = json!({ "ok": {
            "posture": posture.posture, "policyId": posture.policy_id, "policy": posture.policy, "requirement": posture.requirement(),
        } });
        report.expect(case, got, &answer(case));
    }
    report.finish("posture");
}

#[test]
fn bypass_mode_names_every_missing_confinement_control_in_a_fixed_order() {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "bypassPairing") {
        let flag = |name: &str| case["input"][name].as_bool().unwrap();
        let got = evaluate_bypass_pairing(
            flag("isBypass"),
            flag("hasOwnWorktree"),
            flag("hasPrivateHome"),
            flag("hasIsolatedSession"),
        );
        report.expect(
            case,
            json!({ "ok": { "satisfied": got.satisfied, "missing": got.missing } }),
            &answer(case),
        );
    }
    report.finish("bypass pairing");
}

#[test]
fn control_delivery_lets_a_head_stay_in_the_main_checkout_only_under_a_required_backend_that_denies_host_writes(
) {
    let file = vectors("policy.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "controlDelivery") {
        let input = &case["input"];
        let backend = match input.get("backend") {
            None | Some(Value::Null) => false,
            Some(Value::String(s)) => !s.is_empty(),
            Some(_) => true,
        };
        let got = control_delivery(
            input["launchKind"].as_str(),
            input.get("requirement"),
            backend,
        );
        report.expect(
            case,
            json!({ "ok": { "backendDelivers": got.backend_delivers, "rootWorkspaceAllowed": got.root_workspace_allowed } }),
            &answer(case),
        );
    }
    report.finish("control delivery");
}

// ------------------------------------------------------------------ resources: fixtures

struct Fixture {
    root: String,
}

impl Fixture {
    /// A fixture under the process's temp directory (`std::env::temp_dir`, so `TMPDIR`). A vector whose expected
    /// answer names a root that depends on where the fixture sits builds its own root with [`Fixture::at_root`].
    fn in_temp_dir(spec: &Value) -> Self {
        Self::at_root(&std::env::temp_dir(), spec)
    }

    /// A fixture built under `placement`. Only for a vector whose recorded answer is about the placement itself:
    /// `herdr socket directory that is /tmp is refused` names `/tmp` as the broad root holding the fixture's home,
    /// so the fixture has to live under `/tmp` whatever `TMPDIR` says, or the resolver would correctly name the
    /// temp root instead and the case would answer differently on every machine.
    fn at_root(placement: &Path, spec: &Value) -> Self {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        common::pin_recorded_umask();
        let unique = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = placement.join(format!("cp-vec-{}-{unique}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let root = fs::canonicalize(&dir)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let fixture = Fixture { root };
        fixture.build(spec);
        fixture
    }

    fn at(&self, rel: &str) -> PathBuf {
        PathBuf::from(format!(
            "{}/{}",
            self.root,
            rel.replace("$UID", &self.uid_text())
        ))
    }

    fn uid_text(&self) -> String {
        owner_of(Path::new(&self.root))
            .map(|u| u.to_string())
            .unwrap_or_default()
    }

    fn build(&self, spec: &Value) {
        for dir in spec["dirs"].as_array().into_iter().flatten() {
            make_dirs(&self.at(dir.as_str().unwrap()), 0o755);
        }
        for (file, content) in spec["files"].as_object().into_iter().flatten() {
            let path = self.at(file);
            make_dirs(path.parent().unwrap(), 0o755);
            fs::write(&path, content.as_str().unwrap()).unwrap();
        }
        for (link, target) in spec["symlinks"].as_object().into_iter().flatten() {
            let path = self.at(link);
            make_dirs(path.parent().unwrap(), 0o755);
            symlink(
                &target.as_str().unwrap().replace("$ROOT", &self.root),
                &path,
            );
        }
        for (entry, mode) in spec["modes"].as_object().into_iter().flatten() {
            set_mode(&self.at(entry), mode.as_u64().unwrap() as u32);
        }
    }

    /// `$ROOT` in a vector value becomes this fixture's root.
    fn subst(&self, value: &Value) -> Value {
        let uid = self.uid_text();
        let next = uid
            .parse::<u64>()
            .map(|u| (u + 1).to_string())
            .unwrap_or_default();
        let text = value
            .to_string()
            .replace("$ROOT", &self.root)
            .replace("\"$UID+1\"", &next)
            .replace("\"$UID\"", &uid)
            .replace("$UID", &uid);
        serde_json::from_str(&text).unwrap()
    }

    fn uid(&self) -> Option<u32> {
        owner_of(&self.at("."))
    }

    /// Everything under the root (relative path, kind, and the mode of a directory), sorted.
    fn tree(&self) -> Value {
        let mut out = Vec::new();
        self.walk(Path::new(&self.root), &mut out);
        Value::Array(out)
    }

    fn walk(&self, dir: &Path, out: &mut Vec<Value>) {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names {
            let full = dir.join(&name);
            let meta = fs::symlink_metadata(&full).unwrap();
            let rel = full
                .strip_prefix(&self.root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if meta.file_type().is_symlink() {
                out.push(json!({ "path": rel, "kind": "link" }));
            } else if meta.is_dir() {
                out.push(json!({ "path": rel, "kind": "dir", "mode": mode_of(&meta) & 0o777 }));
                self.walk(&full, out);
            } else {
                out.push(json!({ "path": rel, "kind": "file" }));
            }
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // Directories a case made unreadable on purpose are opened up first so the removal cannot fail.
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn make_dirs(path: &Path, mode: u32) {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(mode);
    }
    #[cfg(not(unix))]
    let _ = mode;
    builder.create(path).unwrap();
}

#[cfg(unix)]
fn symlink(target: &str, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}
#[cfg(not(unix))]
fn symlink(_target: &str, _link: &Path) {
    panic!("the vectors build symbolic links; they run on unix hosts");
}
#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}
#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) {}
#[cfg(unix)]
fn mode_of(meta: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode()
}
#[cfg(not(unix))]
fn mode_of(_meta: &fs::Metadata) -> u32 {
    0
}
#[cfg(unix)]
fn owner_of(path: &Path) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(path).ok().map(|m| m.uid())
}
#[cfg(not(unix))]
fn owner_of(_path: &Path) -> Option<u32> {
    None
}

fn opt(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

fn list(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|s| {
                    s.as_str()
                        .map(str::to_string)
                        .unwrap_or_else(|| s.to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A recorded resource run's answer: `{ ok }`, or `{ error, code }` where the message holds no operating-system text.
fn resource_answer(
    result: Result<Value, ConfinementResourceError>,
    expected: &Value,
) -> (Value, Value) {
    match result {
        Ok(ok) => (json!({ "ok": ok }), answer(expected)),
        Err(err) => {
            let system_text = err.code == "mailbox-record-unavailable";
            let got = if system_text {
                json!({ "code": err.code })
            } else {
                json!({ "error": err.message, "code": err.code })
            };
            let want = match expected.get("error") {
                Some(_) if system_text => json!({ "code": expected["code"] }),
                Some(error) => json!({ "error": error, "code": expected["code"] }),
                None => answer(expected),
            };
            (got, want)
        }
    }
}

fn machine_input(fixture: &Fixture, input: &Value) -> MachineRootsInput {
    MachineRootsInput {
        home_dir: opt(input, "homeDir").unwrap(),
        claude_socket_base: opt(input, "claudeSocketBase").unwrap(),
        xdg_runtime_dir: opt(input, "xdgRuntimeDir"),
        xdg_config_home: opt(input, "xdgConfigHome"),
        herdr_socket_path: opt(input, "herdrSocketPath"),
        login_stores: list(input, "loginStores"),
        confinement_roots: list(input, "confinementRoots"),
        uid: fixture.uid(),
    }
}

// ------------------------------------------------------------------ resources: machine roots and helpers

#[test]
fn machine_private_roots_hide_every_listed_root_that_exists_and_refuse_the_unsafe_ones_by_name() {
    let file = vectors("resources.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "machinePrivateRoots") {
        let fixture = if case["input"]["herdrSocketPath"] == "/tmp/herdr.sock" {
            // `herdr socket directory that is /tmp is refused`: the recorded answer names `/tmp` as the broad root
            // holding the fixture's home, which is true only when the fixture itself is under `/tmp`.
            Fixture::at_root(Path::new("/tmp"), &case["fixture"])
        } else {
            Fixture::in_temp_dir(&case["fixture"])
        };
        let input = fixture.subst(&case["input"]);
        let result = resolve_machine_private_roots(&machine_input(&fixture, &input))
            .map(|roots| json!(roots));
        let expected = fixture.subst(case);
        let (got, want) = resource_answer(result, &expected);
        report.expect(&expected, got, &want);
        if case.get("tree").is_some() {
            report.expect(&expected, fixture.tree(), &expected["tree"]);
        }
    }
    report.finish("machine private roots");
}

#[test]
fn runtime_directory_to_mask_is_xdg_else_the_users_own_0700_systemd_directory() {
    let file = vectors("resources.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "runtimeDirForMask") {
        let fixture = Fixture::in_temp_dir(&case["fixture"]);
        let input = fixture.subst(&case["input"]);
        let xdg = input["env"]["XDG_RUNTIME_DIR"].as_str().map(str::to_string);
        let uid = input["uid"].as_u64().map(|u| u as u32);
        let got = runtime_dir_for_mask(xdg.as_deref(), uid, input["runUserBase"].as_str().unwrap());
        let expected = fixture.subst(case);
        report.expect(&expected, json!(got), &expected["ok"]);
    }
    report.finish("runtime directory to mask");
}

#[test]
fn claude_socket_base_follows_claude_codes_own_order_and_skips_relative_values() {
    let file = vectors("resources.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "claudeSocketBase") {
        let env = &case["env"];
        let got = resolve_claude_socket_base(&|name| {
            env.get(name).and_then(Value::as_str).map(str::to_string)
        });
        report.expect(case, json!(got), &case["ok"]);
    }
    report.finish("claude socket base");
}

#[test]
fn blind_hidden_roots_list_only_the_roots_that_exist_and_need_a_state_directory() {
    let file = vectors("resources.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "blindHiddenRoots") {
        let fixture = Fixture::in_temp_dir(&case["fixture"]);
        let input = fixture.subst(&case["input"]);
        let config = &input["backendConfig"];
        let temp = opt(config, "privateHomeRoot")
            .or_else(|| opt(config, "tempRoot"))
            .unwrap_or_else(|| "/nonexistent-default".into());
        let result = resolve_blind_hidden_roots(input["fgosDir"].as_str().unwrap(), &temp)
            .map(|roots| json!(roots));
        let expected = fixture.subst(case);
        let (got, want) = resource_answer(result, &expected);
        report.expect(&expected, got, &want);
    }
    report.finish("blind hidden roots");
}

#[test]
fn blind_launch_creates_the_mailbox_directory_owner_only_and_leaves_what_it_cannot_create() {
    let file = vectors("resources.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "createBlindRoots") {
        let fixture = Fixture::in_temp_dir(&case["fixture"]);
        let input = fixture.subst(&case["input"]);
        let outcome = create_blind_roots_when_missing(input["fgosDir"].as_str().unwrap());
        let expected = fixture.subst(case);
        report.expect(&expected, json!(outcome.is_ok()), &json!(true));
        report.expect(&expected, fixture.tree(), &expected["tree"]);
    }
    report.finish("blind roots creation");
}

#[test]
fn a_grant_target_must_stay_inside_its_declared_root_through_links_and_dot_dot() {
    let file = vectors("resources.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "canonicalizeSubpath") {
        let fixture = Fixture::in_temp_dir(&case["fixture"]);
        let args = fixture.subst(&case["input"]["args"]);
        let target = args[0].as_str().unwrap_or("");
        let root = args[1].as_str().unwrap_or("");
        let result = canonicalize_and_verify_subpath(target, root, args[2].as_str().unwrap())
            .map(|c| json!({ "hostTarget": c.host_target, "declaredRoot": c.declared_root }));
        let expected = fixture.subst(case);
        let (got, want) = resource_answer(result, &expected);
        report.expect(&expected, got, &want);
    }
    report.finish("canonical subpath");
}

#[test]
fn containment_treats_a_root_and_its_children_as_inside_and_a_name_prefix_as_outside() {
    let file = vectors("resources.v1.json");
    let mut report = Report::default();
    for case in cases(&file, "isInsideRoot") {
        report.expect(
            case,
            json!(is_inside_root(
                case["target"].as_str().unwrap(),
                case["root"].as_str().unwrap()
            )),
            &case["ok"],
        );
    }
    report.finish("containment");
}

#[test]
fn workspace_git_metadata_is_the_checkouts_own_git_directory_or_nothing() {
    let file = vectors("resources.v1.json");
    for case in cases(&file, "gitMetadata") {
        let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["repo"] }));
        match case["layout"].as_str().unwrap() {
            "checkout" => make_dirs(&fixture.at("repo/.git"), 0o755),
            "linked-worktree" => {
                // Git's own registration: the admin directory names the checkout back and the shared directory.
                make_dirs(&fixture.at("main/.git/worktrees/repo"), 0o755);
                fs::write(
                    fixture.at("main/.git/worktrees/repo/gitdir"),
                    format!("{}/repo/.git\n", fixture.root),
                )
                .unwrap();
                fs::write(fixture.at("main/.git/worktrees/repo/commondir"), "../..\n").unwrap();
                fs::write(
                    fixture.at("repo/.git"),
                    format!("gitdir: {}/main/.git/worktrees/repo\n", fixture.root),
                )
                .unwrap();
            }
            _ => {}
        }
        let got = resolve_workspace_git_metadata(&format!("{}/repo", fixture.root)).unwrap();
        let want = fixture.subst(&case["ok"]);
        assert_eq!(
            got.map(Value::from).unwrap_or(Value::Null),
            want,
            "{}",
            case["name"]
        );
    }
}

#[test]
fn workspace_git_metadata_refuses_a_git_file_the_main_checkout_does_not_register() {
    // Node asks the Git port, which trusts a `.git` file only when the main checkout's registration names it back;
    // a forged one must refuse rather than point the grant at the directory it names.
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["repo", "elsewhere"] }));
    fs::write(
        fixture.at("repo/.git"),
        format!("gitdir: {}/elsewhere\n", fixture.root),
    )
    .unwrap();
    let err = resolve_workspace_git_metadata(&format!("{}/repo", fixture.root)).unwrap_err();
    assert_eq!(err.code, "confinement-grant-invalid", "{}", err.message);
}

// ------------------------------------------------------------------ resources: the resolver

fn resolve_input(fixture: &Fixture, input: &Value, lock_template: &str) -> ResolveInput {
    let context = &input["context"];
    let fgos_dir = opt(context, "fgosDir");
    ResolveInput {
        dispatch_id: opt(input, "dispatchId").unwrap_or_default(),
        context: ResolveContext {
            run_dir: opt(context, "runDir"),
            fgos_dir: fgos_dir.clone(),
            repo_root: opt(context, "repoRoot"),
            cwd: opt(context, "cwd"),
            adapter: opt(context, "adapter"),
            assignment_launch_context: context["assignmentLaunchContext"].as_bool() == Some(true),
            launch_command: opt(context, "launchCommand"),
            launch_path: opt(context, "launchPath"),
            head_key: opt(context, "headKey"),
            launch_cargo_target_dir: opt(context, "launchCargoTargetDir"),
        },
        grants: input["grants"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| Grant {
                resource: opt(g, "resource").unwrap(),
                access: opt(g, "access").unwrap(),
                subpath: opt(g, "subpath"),
                paths: g.get("paths").cloned(),
                drafts: opt(g, "drafts"),
            })
            .collect(),
        private_home_root: opt(&input["backendConfig"], "privateHomeRoot"),
        temp_root: opt(&input["backendConfig"], "tempRoot"),
        default_temp_root: "/nonexistent-default-temp-root".to_string(),
        credentials_path: opt(&input["providerSources"], "credentialsPath"),
        credentials_dir: opt(&input["providerSources"], "credentialsDir"),
        default_credentials_dir: "/nonexistent-default-credentials".to_string(),
        blind: input["blind"].as_bool() == Some(true),
        home_dir: opt(input, "homeDir").unwrap(),
        claude_socket_base: opt(input, "claudeSocketBase").unwrap(),
        xdg_runtime_dir: opt(input, "xdgRuntimeDir"),
        xdg_config_home: opt(input, "xdgConfigHome"),
        herdr_socket_path: opt(input, "herdrSocketPath"),
        login_stores: list(input, "loginStores"),
        confinement_roots: list(input, "confinementRoots"),
        // The lock path comes from the holder-lock registry's own row, never a path of this module's.
        mailbox_lock_path: fgos_dir
            .map(|dir| lock_template.replace("<fgosDir>", dir.trim_end_matches('/')))
            .unwrap_or_default(),
        uid: fixture.uid(),
        cargo_home: opt(input, "cargoHome"),
        rustup_home: opt(input, "rustupHome"),
    }
}

fn mailbox_lock_template() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../holder-lock/contracts/lock-registry.v1.json");
    let registry: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    registry["locks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["name"] == "mailbox")
        .and_then(|l| l["v3Path"].as_str())
        .expect("the lock registry has a mailbox row")
        .to_string()
}

#[test]
fn resolver_turns_each_grant_into_the_resources_node_resolved_and_refuses_the_same_grants() {
    let file = vectors("resources.v1.json");
    let template = mailbox_lock_template();
    let mut report = Report::default();
    for case in cases(&file, "resolveResources") {
        let fixture = Fixture::in_temp_dir(&case["fixture"]);
        let input = fixture.subst(&case["input"]);
        let result = resolve_confinement_resources(&resolve_input(&fixture, &input, &template))
            .map(|r| serde_json::to_value(r).unwrap());
        let expected = fixture.subst(case);
        let (got, want) = resource_answer(result, &expected);
        report.expect(&expected, got, &want);
        if case.get("tree").is_some() {
            report.expect(&expected, fixture.tree(), &expected["tree"]);
        }
    }
    report.finish("resource resolver");
}

/// No existing test proves this: the `toolchain-cache` resource is new, and the recorded vectors use homes without a
/// cargo or rustup directory, so they never reach it.
#[test]
fn a_confined_launch_reads_the_owners_cargo_and_rustup_caches_read_only_and_runs_cargo_offline() {
    let template = mailbox_lock_template();
    let toolchain = |fixture: &Fixture, extra: Value| {
        let mut input = json!({
            "dispatchId": "d1",
            "context": {},
            "grants": [],
            "homeDir": format!("{}/home", fixture.root),
            "claudeSocketBase": format!("{}/sock", fixture.root),
        });
        for (key, value) in extra.as_object().unwrap() {
            input[key] = value.clone();
        }
        let resolved = resolve_confinement_resources(&resolve_input(fixture, &input, &template))
            .expect("the toolchain cache never refuses a launch");
        resolved
            .into_iter()
            .filter(|r| r.resource == "toolchain-cache")
            .collect::<Vec<_>>()
    };
    let env_of = |r: &ResolvedResource| serde_json::to_value(&r.env).unwrap();

    // Both directories under the home: two read-only mounts on their real paths, with the four variables.
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["home/.cargo", "home/.rustup"] }));
    let home = format!("{}/home", fixture.root);
    let found = toolchain(&fixture, json!({}));
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(
        found[0].host_target.as_deref(),
        Some(&*format!("{home}/.cargo"))
    );
    assert_eq!(
        found[1].host_target.as_deref(),
        Some(&*format!("{home}/.rustup"))
    );
    assert!(found
        .iter()
        .all(|r| r.delivery == "mount" && r.access == "read"));
    assert_eq!(
        env_of(&found[0]),
        json!({
            "CARGO_HOME": format!("{home}/.cargo"),
            "CARGO_NET_OFFLINE": "true",
            "GIT_TERMINAL_PROMPT": "0",
        })
    );
    assert_eq!(
        env_of(&found[1]),
        json!({ "RUSTUP_HOME": format!("{home}/.rustup") })
    );

    // An absolute CARGO_HOME wins over <home>/.cargo; a relative one is ignored.
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["home/.cargo", "elsewhere/cargo"] }));
    let elsewhere = format!("{}/elsewhere/cargo", fixture.root);
    let found = toolchain(&fixture, json!({ "cargoHome": elsewhere }));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].host_target.as_deref(), Some(&*elsewhere));
    assert_eq!(env_of(&found[0])["CARGO_HOME"], json!(elsewhere));
    let found = toolchain(&fixture, json!({ "cargoHome": "relative/cargo" }));
    assert_eq!(
        found[0].host_target.as_deref(),
        Some(&*format!("{}/home/.cargo", fixture.root))
    );

    // A missing directory, or one that is a file, gives no resource and no variable.
    let fixture =
        Fixture::in_temp_dir(&json!({ "dirs": ["home"], "files": { "home/.rustup": "x" } }));
    assert!(toolchain(&fixture, json!({})).is_empty());

    // A cache inside a machine-private root or a confinement root is never bound.
    let fixture = Fixture::in_temp_dir(&json!({
        "dirs": ["home/.fgos/private/cargo", "conf/rustup"],
    }));
    let found = toolchain(
        &fixture,
        json!({
            "cargoHome": format!("{}/home/.fgos/private/cargo", fixture.root),
            "rustupHome": format!("{}/conf/rustup", fixture.root),
            "confinementRoots": [format!("{}/conf", fixture.root)],
        }),
    );
    assert!(found.is_empty(), "{found:?}");

    // Exactly one ort prebuilt lib directory under <home>/.cache/ort.pyke.io/dfbin/<triple>/<hash>: the cache is bound
    // read-only on its own path and ORT_LIB_PATH names that lib directory, because ort-sys reads CARGO_NET_OFFLINE as
    // "skip download" and never links the binary it already unpacked.
    let fixture = Fixture::in_temp_dir(&json!({
        "dirs": ["home/.cache/ort.pyke.io/dfbin/x86_64-unknown-linux-gnu/5c5f3a1f"],
    }));
    let ort_cache = format!("{}/home/.cache/ort.pyke.io", fixture.root);
    let ort_lib = format!("{ort_cache}/dfbin/x86_64-unknown-linux-gnu/5c5f3a1f");
    let found = toolchain(&fixture, json!({}));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].identity, "toolchain-cache:ort");
    assert_eq!(found[0].host_target.as_deref(), Some(&*ort_cache));
    assert_eq!(
        found[0].execution_target.path, ort_cache,
        "the cache is bound on its own path"
    );
    assert!(found[0].delivery == "mount" && found[0].access == "read");
    assert_eq!(env_of(&found[0]), json!({ "ORT_LIB_PATH": ort_lib }));

    // Two lib directories, or no cache directory at all: no ort mount and no ORT_LIB_PATH.
    let fixture = Fixture::in_temp_dir(&json!({
        "dirs": [
            "home/.cache/ort.pyke.io/dfbin/x86_64-unknown-linux-gnu/5c5f3a1f",
            "home/.cache/ort.pyke.io/dfbin/aarch64-unknown-linux-gnu/9d2b7c04",
        ],
    }));
    assert!(toolchain(&fixture, json!({})).is_empty());
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["home/.cargo"] }));
    let found = toolchain(&fixture, json!({}));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found.iter().all(|r| r.identity != "toolchain-cache:ort"));
    assert!(found
        .iter()
        .all(|r| env_of(r).get("ORT_LIB_PATH").is_none()));
}

/// The existing build-directory test asserts the mount and the env only; this one owns the marker cargo requires
/// before `cargo clean --target-dir` will touch a directory (cargo never writes it into a directory that exists).
#[test]
fn a_heads_cargo_build_directory_is_created_with_the_cachedir_tag_cargo_requires() {
    let template = mailbox_lock_template();
    let fixture =
        Fixture::in_temp_dir(&json!({ "dirs": ["proj/.fgos", "proj/.git", "home/.cache"] }));
    let root = fixture.root.clone();
    let resolve_head = |dispatch: &str| {
        let input = json!({
            "dispatchId": dispatch,
            "context": {
                "fgosDir": format!("{root}/proj/.fgos"),
                "assignmentLaunchContext": true,
                "headKey": "supervisor",
            },
            "grants": [],
            "homeDir": format!("{root}/home"),
            "claudeSocketBase": format!("{root}/sock"),
        });
        resolve_confinement_resources(&resolve_input(&fixture, &input, &template))
            .expect("a build directory never refuses a launch")
            .into_iter()
            .find(|r| r.resource == "head-cargo-target")
            .expect("a head role has a build directory")
    };
    let signature = fgos_git::CACHEDIR_TAG_SIGNATURE;
    let resource = resolve_head("attempt-1");
    let dir = resource.env.as_ref().unwrap()["CARGO_TARGET_DIR"].clone();
    let tag = Path::new(&dir).join("CACHEDIR.TAG");
    assert_eq!(std::fs::read_to_string(&tag).unwrap(), signature);

    // A rotated head finds the directory the previous one left, possibly built before the marker existed.
    std::fs::remove_file(&tag).unwrap();
    resolve_head("attempt-2");
    assert_eq!(std::fs::read_to_string(&tag).unwrap(), signature);
}

/// No existing test proves this: the recorded vectors carry no head role, so they never reach the build directory.
#[test]
fn a_head_gets_one_writable_cargo_build_directory_per_role_beside_the_worktrees_never_inside_the_project_state(
) {
    let template = mailbox_lock_template();
    let fixture =
        Fixture::in_temp_dir(&json!({ "dirs": ["proj/.fgos", "proj/.git", "home/.cache"] }));
    let root = fixture.root.clone();
    let head = |dispatch: &str, role: Option<&str>| {
        let mut context =
            json!({ "fgosDir": format!("{root}/proj/.fgos"), "assignmentLaunchContext": true });
        if let Some(role) = role {
            context["headKey"] = json!(role);
        }
        let input = json!({
            "dispatchId": dispatch,
            "context": context,
            "grants": [],
            "homeDir": format!("{root}/home"),
            "claudeSocketBase": format!("{root}/sock"),
        });
        resolve_confinement_resources(&resolve_input(&fixture, &input, &template))
            .expect("a build directory never refuses a launch")
            .into_iter()
            .find(|r| r.resource == "head-cargo-target")
    };

    // Writable, on its own path, and cargo is pointed at it (the tracked target-dir names the main `.fgos`).
    let build = head("attempt-1", Some("supervisor")).expect("a head role has a build directory");
    let dir = format!("{root}/proj-worktrees/targets/head-supervisor");
    assert_eq!(build.host_target.as_deref(), Some(&*dir));
    assert!(build.delivery == "mount" && build.access == "read-write");
    assert_eq!(
        serde_json::to_value(&build.env).unwrap(),
        json!({ "CARGO_TARGET_DIR": dir })
    );
    assert!(Path::new(&dir).is_dir());

    // Never under `.fgos`, `.git` or the release, never the owner's or the land door's target.
    for forbidden in [
        format!("{root}/proj/.fgos"),
        format!("{root}/proj/.git"),
        format!("{root}/home/.local/state/fgos"),
    ] {
        assert!(
            !is_inside_root(&dir, &forbidden),
            "{dir} is inside {forbidden}"
        );
    }
    assert_ne!(dir, format!("{root}/home/.cache/forgent-cargo-target"));
    assert_ne!(dir, format!("{root}/proj/.fgos/runtime/land/cargo-target"));

    // Keyed by role, not by attempt: the next attempt gets the same directory, another role its own, a non-head none.
    let again = head("attempt-2", Some("supervisor")).unwrap();
    assert_eq!(again.host_target, build.host_target);
    let other = head("attempt-3", Some("secretary")).unwrap();
    assert_eq!(
        other.host_target.as_deref(),
        Some(&*format!("{root}/proj-worktrees/targets/head-secretary"))
    );
    assert!(head("attempt-4", None).is_none());
    let flattened = head("attempt-5", Some("../escape")).unwrap();
    assert!(is_inside_root(
        flattened.host_target.as_deref().unwrap(),
        &format!("{root}/proj-worktrees/targets")
    ));

    // A build directory that cannot be made is skipped, never a refused launch: the head still starts without one.
    // The fixture root is the project's parent (`proj` sits under it) and goes back to its own mode before every
    // assertion, so a failure never leaves an unwritable directory behind for the rest of the run.
    #[cfg(unix)]
    {
        let parent = fixture.at("");
        let parent_mode = mode_of(&fs::metadata(&parent).unwrap()) & 0o7777;
        // Nothing of the chain exists, so making the build directory means creating it under the project's parent.
        fs::remove_dir_all(fixture.at("proj-worktrees")).unwrap();
        // Running as root ignores the mode, so the writability case can only be built as an ordinary user.
        let root_user = std::process::Command::new("id")
            .arg("-u")
            .output()
            .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).trim() == "0");
        if !root_user {
            set_mode(&parent, 0o555);
            let skipped = head("attempt-6", Some("supervisor"));
            set_mode(&parent, parent_mode);
            assert!(
                skipped.is_none(),
                "an unwritable project parent leaves the head without a build directory, not without a launch"
            );
            assert!(
                !fixture.at("proj-worktrees").exists(),
                "nothing was made under an unwritable parent"
            );
        }

        // `<project>-worktrees` as a symlink is not a real directory, so the head goes without a build directory.
        let worktrees = fixture.at("proj-worktrees");
        let real = fixture.at("real-worktrees");
        make_dirs(&real, 0o755);
        symlink(&real.to_string_lossy(), &worktrees);
        assert!(
            head("attempt-7", Some("supervisor")).is_none(),
            "a symlinked worktrees directory leaves the head without a build directory, not without a launch"
        );
        assert!(
            !real.join("targets").exists(),
            "nothing is created through the link"
        );
    }
}

/// A project with transcripts in two Claude config directories (the host's `<home>/.claude` and a login store inside
/// the masked `<home>/.fgos/private`), each beside another project's transcripts, a credential file and a store of
/// another CLI that has no `projects/`. Returns the fixture and the encoded name of the project.
fn transcripts_fixture() -> (Fixture, String) {
    let fixture = Fixture::in_temp_dir(&json!({
        "dirs": [
            "proj/.fgos",
            "home/.claude/projects/-elsewhere-other",
            "home/.fgos/private/codex",
            "home/.fgos/private/claude-a/projects/-elsewhere-other",
        ],
        "files": {
            "home/.claude/.credentials.json": "SECRET",
            "home/.fgos/private/claude-a/.credentials.json": "SECRET",
        },
    }));
    // Claude Code's encoding of the project's real path, which depends on where the fixture sits.
    let enc = format!("{}/proj", fixture.root).replace(['/', '.'], "-");
    for dir in [
        format!("home/.claude/projects/{enc}"),
        format!("home/.fgos/private/claude-a/projects/{enc}--claude-worktrees-lane"),
    ] {
        make_dirs(&fixture.at(&dir), 0o755);
        fs::write(fixture.at(&format!("{dir}/t.jsonl")), "{}\n").unwrap();
    }
    (fixture, enc)
}

fn resolve_transcripts(
    fixture: &Fixture,
    grant: Option<Value>,
) -> Result<Vec<ResolvedResource>, ConfinementResourceError> {
    let root = &fixture.root;
    let input = json!({
        "dispatchId": "d-coach",
        "context": { "fgosDir": format!("{root}/proj/.fgos") },
        "grants": grant.into_iter().collect::<Vec<_>>(),
        "homeDir": format!("{root}/home"),
        "claudeSocketBase": format!("{root}/sock"),
        "loginStores": [
            format!("{root}/home/.fgos/private/claude-a"),
            format!("{root}/home/.fgos/private/codex"),
        ],
    });
    resolve_confinement_resources(&resolve_input(fixture, &input, &mailbox_lock_template()))
}

fn transcripts_grant(drafts: &str) -> Value {
    json!({ "resource": PROJECT_TRANSCRIPTS_RESOURCE, "access": "read", "drafts": drafts })
}

/// No existing test proves this: the `project-transcripts` grant is new.
#[test]
fn project_transcripts_bind_only_this_projects_transcript_directories_read_only_after_the_masks_and_the_drafts_writable(
) {
    let (fixture, enc) = transcripts_fixture();
    let root = fixture.root.clone();
    let store = format!("{root}/home/.fgos/private/claude-a");
    let host_claude = format!("{root}/home/.claude");
    let resolved = resolve_transcripts(&fixture, Some(transcripts_grant("coach")))
        .expect("the grant resolves");
    let position = |pred: &dyn Fn(&ResolvedResource) -> bool| {
        resolved
            .iter()
            .enumerate()
            .filter(|(_, r)| pred(r))
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    };
    let transcripts: Vec<&ResolvedResource> = resolved
        .iter()
        .filter(|r| r.resource == PROJECT_TRANSCRIPTS_RESOURCE && r.access == "read")
        .collect();
    let bound: Vec<&str> = transcripts
        .iter()
        .map(|r| r.host_target.as_deref().unwrap())
        .collect();
    assert_eq!(
        bound,
        [
            format!("{store}/projects/{enc}--claude-worktrees-lane"),
            format!("{host_claude}/projects/{enc}"),
        ],
        "this project's and its worktree's directories, from both config directories, nothing else"
    );
    assert!(transcripts
        .iter()
        .all(|r| r.delivery == "mount"
            && r.execution_target.path == *r.host_target.as_ref().unwrap()));
    // Nothing else of a store: no other project, no credential file, no store root.
    for r in &resolved {
        let target = r.host_target.as_deref().unwrap_or("");
        assert!(!target.contains("-elsewhere-other"), "{target}");
        assert!(!target.ends_with(".credentials.json"), "{target}");
        if r.resource != "hidden-root" {
            assert_ne!(target, store);
            assert_ne!(target, host_claude);
        }
    }
    // The store sits under the masked private root; every transcript bind comes after every machine-private mask.
    let masks = position(&|r| r.resource == "hidden-root" && r.machine_private == Some(true));
    assert!(masks.iter().any(
        |&i| resolved[i].host_target.as_deref() == Some(&*format!("{root}/home/.fgos/private"))
    ));
    let binds = position(&|r| r.resource == PROJECT_TRANSCRIPTS_RESOURCE);
    assert!(
        binds.iter().all(|b| masks.iter().all(|m| m < b)),
        "masks {masks:?} binds {binds:?}"
    );
    // The drafts directory: the private store's own child, writable, the store ignoring itself, and the env naming
    // the config directories that yielded a bind.
    let drafts = resolved
        .iter()
        .find(|r| r.identity == format!("{PROJECT_TRANSCRIPTS_RESOURCE}:drafts"))
        .expect("a drafts directory");
    let drafts_dir = format!("{root}/proj/.fgos/observe/private/coach");
    assert_eq!(drafts.host_target.as_deref(), Some(&*drafts_dir));
    assert_eq!(drafts.access, "read-write");
    assert!(Path::new(&drafts_dir).is_dir());
    assert_eq!(
        fs::read_to_string(format!("{root}/proj/.fgos/observe/private/.gitignore")).unwrap(),
        "*\n"
    );
    assert_eq!(
        serde_json::to_value(&drafts.env).unwrap(),
        json!({ "FGOS_TRANSCRIPT_CONFIG_DIRS": format!("{store}:{host_claude}") })
    );
}

/// No existing test proves this: the `project-transcripts` grant is new, and only a launch that carries it is touched.
#[test]
fn project_transcripts_without_the_grant_resolve_nothing_of_it() {
    let (fixture, _) = transcripts_fixture();
    let resolved = resolve_transcripts(&fixture, None).expect("resolves");
    assert!(resolved
        .iter()
        .all(|r| r.resource != PROJECT_TRANSCRIPTS_RESOURCE));
    assert!(resolved.iter().all(|r| r
        .env
        .as_ref()
        .is_none_or(|e| !e.contains_key("FGOS_TRANSCRIPT_CONFIG_DIRS"))));
    assert!(
        !fixture.at("proj/.fgos/observe").exists(),
        "no drafts directory is made"
    );
}

/// No existing test proves this: the refusals of the `project-transcripts` grant are new.
#[test]
fn project_transcripts_refuse_a_bad_drafts_name_a_write_access_and_a_symbolic_link_by_name() {
    let (fixture, enc) = transcripts_fixture();
    let refused = |grant: Value| {
        resolve_transcripts(&fixture, Some(grant))
            .expect_err("refused")
            .code
    };
    assert_eq!(
        refused(transcripts_grant("../coach")),
        "confinement-grant-invalid"
    );
    assert_eq!(refused(transcripts_grant("")), "confinement-grant-invalid");
    assert_eq!(
        refused(
            json!({ "resource": PROJECT_TRANSCRIPTS_RESOURCE, "access": "read-write", "drafts": "coach" })
        ),
        "confinement-grant-invalid"
    );
    // A symlinked `observe` directory: nothing is made through it.
    let elsewhere = fixture.at("elsewhere");
    make_dirs(&elsewhere, 0o755);
    symlink(
        &elsewhere.to_string_lossy(),
        &fixture.at("proj/.fgos/observe"),
    );
    assert_eq!(
        refused(transcripts_grant("coach")),
        "confinement-grant-invalid"
    );
    assert!(!elsewhere.join("private").exists());
    fs::remove_file(fixture.at("proj/.fgos/observe")).unwrap();
    // A transcript directory that is a link to somewhere else.
    let link = fixture.at(&format!(
        "home/.claude/projects/{enc}--claude-worktrees-linked"
    ));
    symlink(&elsewhere.to_string_lossy(), &link);
    assert_eq!(
        refused(transcripts_grant("coach")),
        "confinement-grant-invalid"
    );
}

#[test]
fn the_default_seat_timeout_is_the_standard_runner_timeout() {
    // `runner.timeoutMs` of the config standard: the one top-level (two-space) `timeoutMs` key of runner.yaml.
    let standard = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../core/config-standard/runner.yaml"),
    )
    .unwrap();
    let keys: Vec<&str> = standard
        .lines()
        .filter_map(|line| line.strip_prefix("  timeoutMs: "))
        .collect();
    assert_eq!(keys.len(), 1, "{keys:?}");
    assert_eq!(
        keys[0].trim().parse::<u64>().unwrap(),
        DEFAULT_SEAT_TIMEOUT_MS
    );
}

/// A main checkout at `<root>/main` with one linked worktree of each name in `<root>/main-worktrees`.
fn linked_worktrees(root: &str, names: &[&str]) {
    let main = format!("{root}/main");
    let git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(["-c", "core.hooksPath=/dev/null", "-C", &main])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["commit", "-q", "--allow-empty", "-m", "one"]);
    for name in names {
        let tree = format!("../main-worktrees/{name}");
        git(&["worktree", "add", "-q", "-b", name, &tree]);
    }
}

/// No existing test proves this: only the resolver decides which build directory a writer is bound to: its own worktree's.
#[test]
fn a_writer_binds_its_own_worktrees_build_directory_and_never_a_gates_or_the_land_target() {
    let template = mailbox_lock_template();
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["main/.fgos"] }));
    linked_worktrees(&fixture.root, &["w1", "w2", "gate-w1"]);
    let fgos = format!("{}/main/.fgos", fixture.root);
    let launch = |tree: &str, grants: Value, head: Option<&str>| {
        let mut context = json!({
            "fgosDir": fgos,
            "repoRoot": format!("{}/main-worktrees/{tree}", fixture.root),
            "assignmentLaunchContext": head.is_none(),
            "launchCargoTargetDir": "/tmp/stray/target",
        });
        if let Some(role) = head {
            context["headKey"] = json!(role);
        }
        let input = json!({
            "dispatchId": "d1",
            "context": context,
            "grants": grants,
            "homeDir": format!("{}/home", fixture.root),
            "claudeSocketBase": format!("{}/sock", fixture.root),
        });
        resolve_confinement_resources(&resolve_input(&fixture, &input, &template)).unwrap()
    };
    let seat = |tree: &str, access: &str| {
        launch(
            tree,
            json!([{ "resource": "workspace", "access": access }]),
            None,
        )
    };
    let bound = |found: &[ResolvedResource], resource: &str| -> Vec<String> {
        found
            .iter()
            .filter(|r| r.resource == resource)
            .map(|r| r.host_target.clone().unwrap())
            .collect()
    };
    let targets = format!("{}/main-worktrees/targets", fixture.root);
    let wanted = format!("{targets}/w1");

    let found = seat("w1", "read-write");
    let target: Vec<_> = found
        .iter()
        .filter(|r| r.resource == "seat-cargo-target")
        .collect();
    assert_eq!(target.len(), 1, "{found:?}");
    assert_eq!(target[0].host_target.as_deref(), Some(&*wanted));
    assert_eq!(
        (target[0].delivery, target[0].access.as_str()),
        ("mount", "read-write")
    );
    assert_eq!(
        target[0].env.as_ref().unwrap().get("CARGO_TARGET_DIR"),
        Some(&wanted)
    );
    assert!(Path::new(&wanted).is_dir());

    // Another worktree gets another directory, and one called like a gate's cannot take it.
    assert_eq!(
        bound(&seat("w2", "read-write"), "seat-cargo-target"),
        [format!("{targets}/w2")]
    );
    let named_like_a_gate = bound(&seat("gate-w1", "read-write"), "seat-cargo-target");
    assert!(
        named_like_a_gate[0].ends_with("-gate-w1"),
        "{named_like_a_gate:?}"
    );
    // A head granted the build target gets its granted worktree's directory, and without a worktree its own.
    let lead = |grants: Value| launch("w2", grants, Some("lead"));
    let granted = lead(json!([
        { "resource": "build-target", "access": "read-write" },
        { "resource": "linked-worktree", "access": "read-write",
          "paths": [format!("{}/main-worktrees/w1", fixture.root)] },
    ]));
    assert_eq!(
        bound(&granted, "seat-cargo-target"),
        std::slice::from_ref(&wanted)
    );
    assert!(bound(&granted, "head-cargo-target").is_empty());
    let without = lead(json!([{ "resource": "build-target", "access": "read-write" }]));
    assert!(bound(&without, "seat-cargo-target").is_empty());
    assert_eq!(
        bound(&without, "head-cargo-target"),
        [format!("{targets}/head-lead")]
    );

    // The land target is never bound. The fixture's own directory may sit under a
    // cargo target (its temp directory is the target's tmp), so the check names this fixture's land target exactly.
    let land_target = format!("{fgos}/runtime/land/cargo-target");
    assert!(found
        .iter()
        .all(|r| r.host_target.as_deref() != Some(land_target.as_str())));

    // A read-only seat gets nothing.
    assert!(seat("w1", "read")
        .iter()
        .all(|r| r.resource != "seat-cargo-target"));

    // The resource's variable wins over the invocation's own, so a `/tmp` target the launch carried is replaced.
    let resource_env = &target[0].env;
    assert_eq!(
        resource_env
            .as_ref()
            .and_then(|e| e.get("CARGO_TARGET_DIR")),
        Some(&wanted)
    );
    assert_eq!(target[0].replaces.as_deref(), Some("/tmp/stray/target"));
}

/// No existing test proves this: the test-run inbox is a new mount of every assignment seat, whatever its grants.
#[test]
fn every_assignment_seat_binds_the_test_run_inbox_read_write_and_a_head_or_a_linked_directory_gets_none(
) {
    let template = mailbox_lock_template();
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": [
        "main/.fgos", "main/work", "home/.fgos/private/proj/.fgos", "elsewhere",
        "linked-capacity/.fgos/runtime", "linked-inbox/.fgos/runtime/capacity",
    ] }));
    let root = fixture.root.clone();
    let resolve = |fgos: &str, access: Option<&str>, head: Option<&str>| {
        let mut context = json!({
            "fgosDir": format!("{root}/{fgos}"),
            "repoRoot": format!("{root}/main/work"),
            "assignmentLaunchContext": true,
        });
        if let Some(role) = head {
            context["headKey"] = json!(role);
        }
        let grants: Vec<Value> = access
            .map(|access| json!({ "resource": "workspace", "access": access }))
            .into_iter()
            .collect();
        let input = json!({
            "dispatchId": "d1",
            "context": context,
            "grants": grants,
            "homeDir": format!("{root}/home"),
            "claudeSocketBase": format!("{root}/sock"),
        });
        resolve_confinement_resources(&resolve_input(&fixture, &input, &template))
            .expect("the inbox never refuses a launch")
    };
    let inboxes = |found: &[ResolvedResource]| -> Vec<(String, &'static str, String)> {
        found
            .iter()
            .filter(|r| r.resource == "seat-test-inbox")
            .map(|r| (r.host_target.clone().unwrap(), r.delivery, r.access.clone()))
            .collect()
    };
    // Where the writer of test-run facts looks, so writer and mount cannot drift apart.
    let inbox = inbox_dir(Path::new(&format!("{root}/main")))
        .to_string_lossy()
        .into_owned();
    let wanted = vec![(inbox.clone(), "mount", "read-write".to_string())];

    assert_eq!(
        inboxes(&resolve("main/.fgos", Some("read-write"), None)),
        wanted
    );
    assert!(Path::new(&inbox).is_dir());
    let read_seat = resolve("main/.fgos", Some("read"), None);
    assert_eq!(inboxes(&read_seat), wanted);
    // Of a read-only seat's mounts it is the only writable one.
    assert_eq!(
        read_seat
            .iter()
            .filter(|r| r.delivery == "mount" && r.access != "read")
            .count(),
        1,
        "{read_seat:?}"
    );
    assert!(inboxes(&resolve("main/.fgos", None, Some("supervisor"))).is_empty());
    // An `.fgos` inside a machine-private root gets none.
    assert!(inboxes(&resolve("home/.fgos/private/proj/.fgos", None, None)).is_empty());

    #[cfg(unix)]
    {
        for (fgos, link) in [
            (
                "linked-capacity/.fgos",
                "linked-capacity/.fgos/runtime/capacity",
            ),
            (
                "linked-inbox/.fgos",
                "linked-inbox/.fgos/runtime/capacity/inbox",
            ),
        ] {
            symlink(&format!("{root}/elsewhere"), &fixture.at(link));
            assert!(inboxes(&resolve(fgos, None, None)).is_empty(), "{link}");
        }
        assert_eq!(
            fs::read_dir(fixture.at("elsewhere")).unwrap().count(),
            0,
            "nothing is made through a link"
        );
    }
}

/// No existing test proves this: the one `runner.confinement.seatTarget` setting gates both the seat target and the
/// dev-host binary bind; a write seat gets the binary read-only with `FGOS_HOST_BIN`, a switched-off project gets none.
#[test]
fn a_write_seat_gets_the_host_binary_bind_and_host_bin_when_the_setting_is_on_and_none_when_off() {
    let template = mailbox_lock_template();
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["main/.fgos", "main/work"] }));
    let fgos = format!("{}/main/.fgos", fixture.root);
    let seat = || {
        let input = json!({
            "dispatchId": "d1",
            "context": { "fgosDir": fgos, "repoRoot": format!("{}/main/work", fixture.root), "assignmentLaunchContext": true },
            "grants": [{ "resource": "workspace", "access": "read-write" }],
            "homeDir": format!("{}/home", fixture.root),
            "claudeSocketBase": format!("{}/sock", fixture.root),
        });
        resolve_confinement_resources(&resolve_input(&fixture, &input, &template)).unwrap()
    };
    let host_binds = |found: &[ResolvedResource]| -> Vec<ResolvedResource> {
        found
            .iter()
            .filter(|r| r.resource == "seat-host-binary")
            .cloned()
            .collect()
    };

    let on = seat();
    let binds = host_binds(&on);
    assert_eq!(binds.len(), 1, "{on:?}");
    assert_eq!(
        (binds[0].delivery, binds[0].access.as_str()),
        ("mount", "read")
    );
    let bound = binds[0].host_target.clone().unwrap();
    assert!(Path::new(&bound).is_file());
    assert_eq!(
        binds[0].env.as_ref().unwrap().get("FGOS_HOST_BIN"),
        Some(&bound)
    );

    fs::write(
        format!("{}/main/.fgos/config.yaml", fixture.root),
        "runner:\n  confinement:\n    seatTarget: false\n",
    )
    .unwrap();
    let off = seat();
    assert!(host_binds(&off).is_empty(), "{off:?}");
    assert!(off.iter().all(|r| r.resource != "seat-cargo-target"));
}

/// No existing test proves this: `runner.confinement.regenerateChain` gates both the per-segment `--allowedTools`
/// entries for `verify.regenerate.run` (only on write seats, adding nothing else) and the host-binary bind when
/// `seatTarget` is off.
#[test]
fn regenerate_chain_allows_only_the_configured_command_when_on_and_leaves_args_unchanged_when_off()
{
    use fgos_execution_engine::confinement::policy::{
        allow_regenerate_chain_in_args, apply_regenerate_chain_to_resolved_command,
        regenerate_chain_command,
    };

    let template = mailbox_lock_template();
    let fixture = Fixture::in_temp_dir(&json!({ "dirs": ["main/.fgos", "main/work"] }));
    let fgos = format!("{}/main/.fgos", fixture.root);
    let base_args: Vec<String> = [
        "-p",
        "{prompt}",
        "--permission-mode",
        "acceptEdits",
        "--allowedTools",
        "Bash(cargo:*),Bash(node:*),Bash(npm test:*)",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    let host_binds = |found: &[ResolvedResource]| -> Vec<ResolvedResource> {
        found
            .iter()
            .filter(|r| r.resource == "seat-host-binary")
            .cloned()
            .collect()
    };
    let resolve_write_seat = || {
        let input = json!({
            "dispatchId": "d1",
            "context": { "fgosDir": fgos, "repoRoot": format!("{}/main/work", fixture.root), "assignmentLaunchContext": true },
            "grants": [{ "resource": "workspace", "access": "read-write" }],
            "homeDir": format!("{}/home", fixture.root),
            "claudeSocketBase": format!("{}/sock", fixture.root),
        });
        resolve_confinement_resources(&resolve_input(&fixture, &input, &template)).unwrap()
    };

    // Standard default (false) and explicit false: nothing added to args or resources when seatTarget is false.
    fs::write(
        format!("{}/main/.fgos/config.yaml", fixture.root),
        "runner:\n  confinement:\n    seatTarget: false\n    regenerateChain: false\nverify:\n  regenerate:\n    run: \"cargo fmt --all && npm run build:skills && fgos coding authority render\"\n    files: [\"AGENTS.md\"]\n",
    )
    .unwrap();
    let off_cmd = regenerate_chain_command(&fgos);
    assert_eq!(off_cmd, None);
    assert_eq!(
        allow_regenerate_chain_in_args(&base_args, off_cmd.as_deref()),
        base_args
    );
    assert!(host_binds(&resolve_write_seat()).is_empty());

    // Enabled: emits one `Bash(<segment>)` allow entry per `&&` segment (Claude Code checks each segment
    // separately) and nothing else; host binary is still bound.
    fs::write(
        format!("{}/main/.fgos/config.yaml", fixture.root),
        "runner:\n  confinement:\n    seatTarget: false\n    regenerateChain: true\nverify:\n  regenerate:\n    run: \"cargo fmt --all && npm run build:skills && fgos coding authority render\"\n    files: [\"AGENTS.md\"]\n",
    )
    .unwrap();
    let on_cmd = regenerate_chain_command(&fgos);
    assert_eq!(
        on_cmd.as_deref(),
        Some("cargo fmt --all && npm run build:skills && fgos coding authority render")
    );
    let updated = allow_regenerate_chain_in_args(&base_args, on_cmd.as_deref());
    let expected_args = vec![
        "-p",
        "{prompt}",
        "--permission-mode",
        "acceptEdits",
        "--allowedTools",
        "Bash(cargo:*),Bash(node:*),Bash(npm test:*),Bash(cargo fmt --all),Bash(npm run build:skills),Bash(fgos coding authority render)",
    ];
    assert_eq!(updated, expected_args);
    assert_eq!(
        allow_regenerate_chain_in_args(&base_args, Some("echo \"a && b\" && fgos coding authority render")),
        vec![
            "-p",
            "{prompt}",
            "--permission-mode",
            "acceptEdits",
            "--allowedTools",
            "Bash(cargo:*),Bash(node:*),Bash(npm test:*),Bash(echo \"a && b\"),Bash(fgos coding authority render)",
        ]
    );
    // Splitter edge cases: '||', ';', '|' stay inside one segment; empty segments and trailing `&&` are dropped;
    // a segment containing a comma is appended as its own `--allowedTools` argument so Claude Code does not split it.
    assert_eq!(
        allow_regenerate_chain_in_args(
            &base_args,
            Some("echo a || echo b; echo c | cat && fgos coding authority render")
        ),
        vec![
            "-p",
            "{prompt}",
            "--permission-mode",
            "acceptEdits",
            "--allowedTools",
            "Bash(cargo:*),Bash(node:*),Bash(npm test:*),Bash(echo a || echo b; echo c | cat),Bash(fgos coding authority render)",
        ]
    );
    assert_eq!(
        allow_regenerate_chain_in_args(
            &base_args,
            Some(" && cargo fmt --all &&   && npm run build:skills && ")
        ),
        vec![
            "-p",
            "{prompt}",
            "--permission-mode",
            "acceptEdits",
            "--allowedTools",
            "Bash(cargo:*),Bash(node:*),Bash(npm test:*),Bash(cargo fmt --all),Bash(npm run build:skills)",
        ]
    );
    let with_comma = allow_regenerate_chain_in_args(
        &base_args,
        Some("echo a,b && fgos coding authority render"),
    );
    assert_eq!(
        with_comma,
        vec![
            "-p",
            "{prompt}",
            "--permission-mode",
            "acceptEdits",
            "--allowedTools",
            "Bash(cargo:*),Bash(node:*),Bash(npm test:*),Bash(fgos coding authority render)",
            "Bash(echo a,b)",
        ]
    );
    assert_eq!(
        allow_regenerate_chain_in_args(
            &with_comma,
            Some("echo a,b && fgos coding authority render")
        ),
        with_comma
    );
    assert_eq!(host_binds(&resolve_write_seat()).len(), 1);

    // `apply_regenerate_chain_to_resolved_command` only applies to write seats, never read-only seats.
    let mut read_only = json!({
        "args": base_args,
        "argsTemplate": base_args,
    });
    apply_regenerate_chain_to_resolved_command(&mut read_only, Some(Path::new(&fgos)), false);
    assert_eq!(read_only["args"], json!(base_args));
    assert_eq!(read_only["argsTemplate"], json!(base_args));

    let mut write_seat = json!({
        "args": base_args,
        "argsTemplate": base_args,
    });
    apply_regenerate_chain_to_resolved_command(&mut write_seat, Some(Path::new(&fgos)), true);
    assert_eq!(write_seat["args"], json!(expected_args));
    assert_eq!(write_seat["argsTemplate"], json!(expected_args));
}
