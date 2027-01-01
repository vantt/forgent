//! The pack's own reading of a call: its manifest (`domains/coding/pack.yaml`, embedded, so the binary and the
//! host's doors read one flag table), the verb a call names and the flags that verb's sub-command declares. The host
//! refuses a call outside the table before the pack runs; the pack checks again for a direct run.

use fgos_host_runtime::child_env::{ONLY_TESTS_VAR, ONLY_TEST_IDS_VAR};
use fgos_host_runtime::cli_args::Call;
use fgos_host_runtime::packs::{self, PackManifest};
use fgos_host_runtime::verify_contract::{
    TestIdentity, BASE_ENV, BRANCH_SCOPE, CHANGED_FILES_ENV, ENV_NAMES, MOMENT_ENV, REPORT_ENV,
    SCOPE_ENV, UNIT_SCOPE, WAIT_FILE_ENV,
};
use fgos_run_supervisor::ticket_progress::HEAD_TICKET_PROGRESS_ENV;
use std::ffi::OsString;

/// The pack's name: the host's selector and the `domains/<name>/` directory.
pub const PACK: &str = "coding";

/// The manifest text, as shipped beside the binary.
const MANIFEST: &str = include_str!("../../pack.yaml");

/// The personas the pack's permission rows name. The host judges the rows; the pack only parses past them.
const ROW_PERSONAS: [&str; 2] = ["head", "lead"];

/// The embedded manifest.
pub fn manifest() -> PackManifest {
    packs::parse(MANIFEST, PACK, &ROW_PERSONAS)
        .expect("the embedded pack.yaml is a valid domain pack")
}

/// Why a call is not one the manifest declares: the usage line printed with exit `validation`.
pub fn refusal(manifest: &PackManifest, args: &[OsString]) -> Option<String> {
    // `args[0]` is the verb, as a host verb's selector is.
    let call = Call::new(args);
    let verbs = manifest.verb_names();
    let verb = args.first().map(|verb| verb.to_string_lossy());
    let Some(verb) = verb.as_deref().filter(|verb| verbs.contains(verb)) else {
        return Some(format!(
            "pack-verb-unknown: fgos {PACK} takes one of: {}",
            verbs.join(", ")
        ));
    };
    let subs = manifest.subs(verb);
    let sub = call.sub_word();
    if !subs.is_empty() && !sub.is_some_and(|sub| subs.contains(&sub)) {
        return Some(format!(
            "pack-verb-unknown: fgos {PACK} {verb} takes one of: {}",
            subs.join(", ")
        ));
    }
    let flags = manifest.flags(verb, sub.filter(|_| !subs.is_empty()));
    let allowed: Vec<&str> = flags.iter().map(String::as_str).collect();
    call.flag_outside(&allowed).map(|flag| {
        format!(
            "pack-verb-unknown: unknown flag \"--{flag}\" for \"fgos {PACK} {verb}{}\"",
            sub.map(|sub| format!(" {sub}")).unwrap_or_default()
        )
    })
}

/// The base a change is judged against: `--base`, else the release base the closing gate sets
/// (`FGOS_RELEASE_BASE`), else `main`.
pub fn base_of(flag: Option<String>, release_base: Option<String>) -> String {
    flag.or(release_base.filter(|b| !b.is_empty()))
        .unwrap_or_else(|| "main".to_owned())
}

/// `fgos coding test <plan|run|refresh|report>`, `fgos coding verify` and `fgos coding plan check`: read the call,
/// run it, print its answer
/// and give its exit. A refusal by code prints `fgos: error: <code>: <detail>` with the `precondition` exit; a bad
/// flag value prints the usage refusal with the `validation` exit.
pub fn run_pack_verb(args: &[OsString], root: Result<std::path::PathBuf, String>) -> i32 {
    use fgos_host_runtime::exit_codes;
    let call = Call::new(args);
    let outcome = (|| -> Result<i32, Failure> {
        let base = base_of(
            call.value("base").map_err(Failure::Usage)?,
            std::env::var(BASE_ENV)
                .ok()
                .filter(|b| !b.is_empty())
                .or_else(|| std::env::var("FGOS_RELEASE_BASE").ok()),
        );
        let json = call.switch("json").map_err(Failure::Usage)?;
        let root = root.map_err(Failure::Unexpected)?;
        let main =
            crate::authority::model_dir::main_checkout(&root).map_err(Failure::Unexpected)?;
        match (args[0].to_string_lossy().as_ref(), call.sub_word()) {
            ("verify", _) => verify_verb(&call, &root, &main, &base, json),
            ("test", Some("report")) => {
                let (text, summary) = crate::test::run::report(&main);
                print_answer(json, &summary, &text)
            }
            ("test", Some(sub)) => test_verb(&call, sub, &root, &main, base, json),
            ("plan", Some("check")) => plan_check_verb(&call, &root, &main, json),
            (verb, _) => Err(Failure::Usage(format!("{verb} requires a sub-command"))),
        }
    })();
    match outcome {
        Ok(code) => code,
        Err(Failure::Usage(message)) => {
            eprintln!("fgos: error: {message}");
            exit_codes::validation()
        }
        Err(Failure::Refused(refusal)) => {
            eprintln!("fgos: error: {}: {}", refusal.code, refusal.detail);
            exit_codes::precondition()
        }
        Err(Failure::Unexpected(message)) => {
            eprintln!("fgos: error: {message}");
            exit_codes::unexpected()
        }
    }
}

enum Failure {
    Usage(String),
    Refused(crate::test::run::Refusal),
    Unexpected(String),
}

fn settings_refusal(detail: String) -> Failure {
    Failure::Refused(crate::test::run::Refusal {
        code: "settings-invalid",
        detail,
    })
}

/// `fgos coding plan check`: named plans, `--diff <base>` or `--all`, judged against the plan contract; exit 1 when a
/// plan fails.
fn plan_check_verb(
    call: &Call,
    root: &std::path::Path,
    main: &std::path::Path,
    json: bool,
) -> Result<i32, Failure> {
    use crate::plan::{port::HostPort, run, Request, Selection};
    let diff = call.value("diff").map_err(Failure::Usage)?;
    let all = call.switch("all").map_err(Failure::Usage)?;
    let as_status = call.value("as").map_err(Failure::Usage)?;
    let only = call.value("only").map_err(Failure::Usage)?;
    let input = call.value("input").map_err(Failure::Usage)?;
    let paths = call.arguments();
    let usage = |message: &str| Err(Failure::Usage(format!("plan check: {message}")));
    let selection = match (paths.is_empty(), diff, all) {
        (false, None, false) => Selection::Paths(
            paths
                .iter()
                .map(|p| std::fs::canonicalize(p).unwrap_or_else(|_| std::path::PathBuf::from(p)))
                .collect(),
        ),
        (true, Some(base), false) => Selection::Diff(base),
        (true, None, true) => Selection::All,
        _ => return usage("give plan paths, --diff <base> or --all, exactly one of them"),
    };
    let one_plan = matches!(&selection, Selection::Paths(p) if p.len() == 1);
    if let Some(status) = &as_status {
        if !one_plan {
            return usage("--as judges one named plan");
        }
        if !crate::plan::read::vocabulary().statuses.contains(status) {
            return usage(&format!("--as takes a plan status, got \"{status}\""));
        }
    }
    let only_fast_lane = match only.as_deref() {
        None => false,
        Some("fast-lane") if one_plan && as_status.is_none() => true,
        Some("fast-lane") => return usage("--only fast-lane judges one named plan"),
        Some(other) => return usage(&format!("--only takes fast-lane, got \"{other}\"")),
    };
    let input = match input.as_deref() {
        None => None,
        Some(_) if !only_fast_lane => return usage("--input goes with --only fast-lane"),
        Some("-") => Some(read_stdin_text().map_err(Failure::Usage)?),
        Some(file) => Some(
            std::fs::read_to_string(file)
                .map_err(|e| Failure::Usage(format!("--input {file}: {e}")))?,
        ),
    };
    let host = crate::host::host_bin(main, &fgos_holder_lock::state_root::release_root());
    let port = HostPort::new(host, root.to_path_buf(), main.to_path_buf());
    let answer = run(
        &Request {
            root: root.to_path_buf(),
            selection,
            as_status,
            only_fast_lane,
            input,
        },
        &port,
    )
    .map_err(Failure::Refused)?;
    print_answer(json, &answer.data, &answer.text)?;
    Ok(answer.exit)
}

/// The longest stdin payload a pack verb reads (the host's own bound).
pub const STDIN_MAX_BYTES: usize = 1024 * 1024;

/// Standard input read to its end, refused `stdin-overflow` past [`STDIN_MAX_BYTES`]: the one stdin reader of the
/// pack's verbs.
pub fn read_stdin_bounded() -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut buf = Vec::new();
    std::io::stdin()
        .take(STDIN_MAX_BYTES as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("stdin: {e}"))?;
    if buf.len() > STDIN_MAX_BYTES {
        return Err("stdin payload exceeds 1 MiB limit [stdin-overflow]".to_owned());
    }
    Ok(buf)
}

/// The text of plan.md on stdin.
fn read_stdin_text() -> Result<String, String> {
    String::from_utf8(read_stdin_bounded()?).map_err(|e| format!("stdin: {e}"))
}

fn print_answer(json: bool, data: &serde_json::Value, text: &str) -> Result<i32, Failure> {
    use std::io::Write;
    let printed = if json {
        fgos_host_runtime::envelope::wrap_envelope(data, None).map_err(Failure::Unexpected)?
    } else {
        text.to_owned()
    };
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(printed.as_bytes());
    let _ = stdout.flush();
    Ok(0)
}

fn test_verb(
    call: &Call,
    sub: &str,
    root: &std::path::Path,
    main: &std::path::Path,
    base: String,
    json: bool,
) -> Result<i32, Failure> {
    use crate::test::{adapter, plan, run};
    let settings = crate::settings::test_settings(root).map_err(settings_refusal)?;
    let languages = adapter::project_languages(root).map_err(settings_refusal)?;
    let adapters = adapter::registry(&languages, &settings);
    let mut listed = std::collections::BTreeMap::new();
    for one in &adapters {
        let units = adapter::listed_units(one.as_ref(), root, &settings).map_err(|detail| {
            Failure::Refused(crate::test::run::Refusal {
                code: "tests-not-listed",
                detail,
            })
        })?;
        if let Some(units) = units {
            listed.insert(one.name().to_owned(), units);
        }
    }
    // The runner's arguments are the tokens after `--`, passed unchanged; nothing else is positional.
    let before = call.flags().positional.len().saturating_sub(1);
    if before > 0 {
        return Err(Failure::Usage(format!(
            "test {sub} takes runner arguments only after --"
        )));
    }
    let rest = call.arguments();
    // Read before the contract is scrubbed. A unit's verify names the file; a gate under a ticket inherits it.
    let wait_file = [WAIT_FILE_ENV, HEAD_TICKET_PROGRESS_ENV]
        .iter()
        .find_map(|name| std::env::var_os(name).filter(|v| !v.is_empty()))
        .map(std::path::PathBuf::from);
    let machine = crate::settings::machine_settings(main).map_err(settings_refusal)?;
    let seats = crate::test::seats::TestSeats::of_env(&machine, wait_file.as_deref());
    let queue = |seat| run::full_suite_queue(seat, machine.compiles_at_once, wait_file.as_deref());
    // The cache is the check's choice (`--compile-cache`), within what the machine allows.
    let cached = sub == "run" && call.switch("compile-cache").map_err(Failure::Usage)?;
    let compile_cache =
        || cached.then(|| crate::test::adapters::rust::compile_cache(root, main, &machine))?;
    let ports = run::RunPorts {
        spawn: &run::spawn_child,
        queue: &queue,
        pressure: &run::pressure_now,
        agents: &run::agents_now,
        root: root.to_path_buf(),
        main: main.to_path_buf(),
        compile_cache: &compile_cache,
        adapters: &adapters,
        seats: &seats,
    };
    let caught = || fgos_process::interrupt::catch();
    let scope = match call.value("scope").map_err(Failure::Usage)?.as_deref() {
        None | Some("affected") => plan::Scope::Affected,
        Some("own") => plan::Scope::Own,
        Some("all") => plan::Scope::All,
        Some(other) => {
            return Err(Failure::Usage(format!(
                "--scope takes own, affected or all, got \"{other}\""
            )))
        }
    };
    let defer_over = match call.value("defer-over").map_err(Failure::Usage)? {
        None => settings.defer_over_seconds as f64,
        Some(raw) => raw
            .parse::<f64>()
            .ok()
            .filter(|s| s.is_finite() && *s >= 0.0)
            .ok_or_else(|| Failure::Usage(format!("--defer-over takes seconds, got \"{raw}\"")))?,
    };
    let weights = crate::settings::weights(main, &settings).map_err(settings_refusal)?;
    // The names a comparison narrows to, and the changed paths of the branch it compares, when it gives both.
    let only_tests = std::env::var(ONLY_TESTS_VAR)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .unwrap_or_default();
    let only_ids = std::env::var(ONLY_TEST_IDS_VAR)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<TestIdentity>>(&text).ok())
        .unwrap_or_default();
    let named_paths = std::env::var_os(CHANGED_FILES_ENV)
        .filter(|_| !only_tests.is_empty())
        .and_then(|file| std::fs::read_to_string(file).ok())
        .map(|list| {
            list.lines()
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect()
        });
    let outcome = plan::plan(&plan::PlanInput {
        root,
        main,
        base: &base,
        scope,
        defer_over,
        weights: &weights,
        adapters: &adapters,
        settings: &settings,
        listed: &listed,
        named_paths,
        only_names: &only_tests,
        only_ids: &only_ids,
    });
    if sub == "plan" {
        return print_answer(json, &outcome.to_json(), &plan::render_text(&outcome));
    }
    let only = call.value("only").map_err(Failure::Usage)?;
    let known = adapter::names(&adapters);
    if let Some(only) = only.as_deref().filter(|o| !known.contains(o)) {
        return Err(Failure::Usage(format!(
            "--only takes the name of an adapter ({}), got \"{only}\"",
            known.join(", ")
        )));
    }
    let record = call.switch("record").map_err(Failure::Usage)?;
    // Read above and removed, so no test this run starts narrows its own nested runs.
    std::env::remove_var(ONLY_TESTS_VAR);
    std::env::remove_var(ONLY_TEST_IDS_VAR);
    // The verify contract is this run's: the tests it starts neither narrow by it nor report into it.
    let report = std::env::var_os(REPORT_ENV).map(std::path::PathBuf::from);
    // Either names a verify: an older harness sets the scope only.
    let shared = std::env::var(SCOPE_ENV)
        .is_ok_and(|scope| scope == UNIT_SCOPE || scope == BRANCH_SCOPE)
        || std::env::var_os(MOMENT_ENV).is_some();
    for name in ENV_NAMES {
        std::env::remove_var(name);
    }
    let args = run::RunArgs {
        record,
        shared,
        only_tests,
        base,
        only,
        rest,
        report,
    };
    let _caught = caught();
    run::run(&outcome, &args, &settings, &ports).map_err(Failure::Refused)
}

/// The order of the moment the caller names (`before-land` when none is); a name nobody writes is refused. The old
/// name `land`, from a caller or a configuration, is read as `before-land`, and the note says so.
fn moments_of<'a>(
    root: &std::path::Path,
    asked: &'a str,
) -> Result<(crate::checks::Moments<'a>, Option<String>), Failure> {
    use crate::settings::{declared_moments, moment, BEFORE_LAND, LAND, MOMENTS};
    let declared = declared_moments(root).map_err(settings_refusal)?;
    let name = if asked == LAND { BEFORE_LAND } else { asked };
    if !MOMENTS.contains(&name) && !declared.iter().any(|known| known == name) {
        let own = declared
            .iter()
            .map(String::as_str)
            .filter(|known| *known != LAND && !MOMENTS.contains(known));
        let known: Vec<&str> = MOMENTS.into_iter().chain(own).collect();
        return Err(Failure::Refused(crate::test::run::Refusal {
            code: "verify-moment-unknown",
            detail: format!(
                "no moment is named \"{asked}\"; verify.moments has: {}",
                known.join(", ")
            ),
        }));
    }
    let mut order = moment(root, name).map_err(settings_refusal)?;
    let mut old_key = false;
    if name == BEFORE_LAND && order.is_none() {
        order = moment(root, LAND).map_err(settings_refusal)?;
        old_key = order.is_some();
    }
    let note = (old_key || asked == LAND).then(|| {
        format!("\"{LAND}\" is the old name of the moment {BEFORE_LAND}; write {BEFORE_LAND}")
    });
    let moments = crate::checks::Moments {
        name,
        order,
        old_key,
        others: declared
            .iter()
            .filter(|other| *other != name && !(name == BEFORE_LAND && *other == LAND))
            .filter_map(|other| moment(root, other).ok().flatten())
            .collect(),
    };
    Ok((moments, note))
}

/// One host call for the branch-point checkout, on the project's activated host.
fn host_call(main: &std::path::Path, words: &[&str]) -> Result<(), String> {
    let host = crate::host::host_bin(main, &fgos_holder_lock::state_root::release_root())?;
    let output = crate::host::ask(&host, words, main)?;
    if output.status.success() {
        return Ok(());
    }
    Err(format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
    .trim()
    .to_owned())
}

/// The build variables the branch-point run of the project at `root` overrides.
fn branch_point_env(
    root: &std::path::Path,
    main: &std::path::Path,
) -> Result<crate::branch_point::BuildEnv, Failure> {
    let languages = crate::test::adapter::project_languages(root).map_err(settings_refusal)?;
    let toolchain: Vec<&str> = crate::test::adapter::registry(&languages, &Default::default())
        .iter()
        .flat_map(|a| a.cache_env().iter().copied())
        .collect();
    crate::branch_point::BuildEnv::new(
        crate::settings::branch_point_cache_env(root).map_err(settings_refusal)?,
        &toolchain,
        crate::settings::gate_build_env(main).map_err(settings_refusal)?,
    )
    .map_err(|why| settings_refusal(format!("verify.branchPoint.cacheEnv: {why}")))
}

fn verify_verb(
    call: &Call,
    root: &std::path::Path,
    main: &std::path::Path,
    base: &str,
    json: bool,
) -> Result<i32, Failure> {
    use crate::verify::{render_text, verify, VerifyInput, VerifyPorts, DEPTH_ENV};
    let moment = call.value("moment").map_err(Failure::Usage)?;
    let asked = moment.as_deref().unwrap_or(crate::settings::BEFORE_LAND);
    let (moments, old_name) = moments_of(root, asked)?;
    let moment = moments.name;
    let dirty = call.switch("dirty").map_err(Failure::Usage)?;
    let declared = crate::settings::verify_checks(root).map_err(settings_refusal)?;
    let mut ladder = crate::checks::ladder(root, declared, moments).map_err(settings_refusal)?;
    ladder.warnings.extend(old_name);
    let settings = crate::settings::test_settings(root).map_err(settings_refusal)?;
    let tests_digest = crate::settings::tests_digest(&settings);
    let now =
        || fgos_host_runtime::civil_time::format_system_time_utc(std::time::SystemTime::now());
    let _caught = fgos_process::interrupt::catch();
    let build_env = branch_point_env(root, main)?;
    let checkout = |path: &std::path::Path, tip: &str| {
        fgos_session_host::check_checkout::make_check_checkout(
            &|words| host_call(main, words),
            path,
            tip,
        )
    };
    let remove_checkout = |path: &std::path::Path, tip: &str| {
        fgos_session_host::check_checkout::remove_check_checkout(
            &|words| host_call(main, words),
            path,
            tip,
        )
    };
    let report = std::env::var_os(REPORT_ENV).map(std::path::PathBuf::from);
    let verified = verify(
        &VerifyInput {
            root,
            main,
            base,
            moment,
            dirty,
            ladder: &ladder,
            tests_digest: &tests_digest,
            build_env: &build_env,
            report: report.as_deref(),
        },
        &VerifyPorts {
            spawn: &crate::test::run::spawn_child,
            now: &now,
            nested: std::env::var_os(DEPTH_ENV).is_some(),
            checks_to_stderr: json,
            checkout: &checkout,
            remove_checkout: &remove_checkout,
        },
    )
    .map_err(Failure::Refused)?;
    let mut data = verified.evidence.clone();
    if !verified.proposals.is_empty() {
        data["proposals"] = serde_json::json!(verified.proposals);
    }
    if !verified.notes.is_empty() {
        data["notes"] = serde_json::json!(verified.notes);
    }
    if !verified.not_started.is_empty() {
        data["notStarted"] = serde_json::json!(verified.not_started);
    }
    if !verified.warnings.is_empty() {
        data["warnings"] = serde_json::json!(verified.warnings);
    }
    // The answer names the file; the evidence file itself does not.
    data["evidencePath"] = serde_json::json!(verified.path);
    print_answer(json, &data, &render_text(&verified))?;
    Ok(if verified.evidence["passed"] == true {
        0
    } else {
        1
    })
}

#[cfg(test)]
mod tests {
    use super::base_of;

    #[test]
    fn the_base_defaults_to_the_release_base_then_main_and_an_explicit_base_wins() {
        assert_eq!(base_of(None, None), "main");
        assert_eq!(base_of(None, Some(String::new())), "main");
        assert_eq!(base_of(None, Some("origin/main".into())), "origin/main");
        assert_eq!(
            base_of(Some("HEAD~1".into()), Some("origin/main".into())),
            "HEAD~1"
        );
    }
}
