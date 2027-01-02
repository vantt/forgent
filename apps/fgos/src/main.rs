//! `apps/fgos` binary.
//!
//! Entry point for the fgOS platform host CLI.
//!
//! Scans arguments for host-global options (only `--version`, mapped to the
//! `version` verb), embeds
//! the checked `command-routes.json` routing descriptor, runs `hook` kinds
//! before the composition root, and routes every other verb's native
//! operation through the `fgos-host-runtime` `InvocationService` kernel
//! pipeline; a domain pack's verb (`fgos coding ...`) runs in the pack's binary
//! (`pack_exec`). `legacy_exec` locates the active release's payload.

mod cli_presenter;
mod cli_projector;
mod help;
mod invocation_doors;
mod legacy_exec;
mod pack_exec;
mod routing;
mod wiring;
use fgos_distribution::suggest::suggest;
use fgos_git::store_admission::StoreMode;
use fgos_host_runtime::exit_codes;
use fgos_host_runtime::invocation_service::NoopEventSink;
use fgos_host_runtime::{build_snapshot, InvocationService, ProviderDescriptor, CATALOG};
use invocation_doors::{Ended, Entered};
use routing::{command_routes, Call, HookKind, Lane};
use std::sync::Arc;

/// Whether a native invocation consumes a payload from stdin. `cli_args[0]` is
/// the selector, `cli_args[1]` the subcommand. Keep in step with the
/// providers that read `ObserveRequest.stdin`.
fn native_invocation_reads_stdin(op_id: &str, cli_args: &[std::ffi::OsString]) -> bool {
    let arg = |i: usize| cli_args.get(i).and_then(|a| a.to_str());
    match op_id {
        "observe.metrics" => match arg(1) {
            Some("ping") => true,
            Some("eval") => arg(2) == Some("record"),
            Some("record") | Some("query") => metrics_reads_stdin(arg(1), &cli_args[2..]),
            _ => false,
        },
        "observe.friction" => cli_args.iter().any(|a| a == "--detail-stdin"),
        // `questions ask --input -` carries the question on stdin.
        "questions.write" => {
            use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
            let call = Call::new(cli_args);
            call.sub_word() == Some("ask")
                && call.parsed().flag("input")
                    == Some(&FlagValue::One(FlagScalar::Str("-".to_owned())))
        }
        // `gate ask|grant|require|risk` read a `-` file flag from stdin.
        "gate.read" | "gate.write" => wiring::human_gate::reads_stdin(cli_args),
        // `backlog add --input -` carries the row on stdin, and a text command of `backlog set` its text.
        "backlog.write" => {
            use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
            let call = Call::new(cli_args);
            let parsed = call.parsed();
            parsed.flag("input") == Some(&FlagValue::One(FlagScalar::Str("-".to_owned())))
                || call.sub_word() == Some("set")
                    && ["append-note", "replace", "rewrite"]
                        .iter()
                        .any(|flag| parsed.flag(flag).is_some())
        }
        _ => false,
    }
}

/// `metrics record` reads stdin when its file (`--json <file>` or a bare word) is `-` or absent; `metrics query`
/// only for `--query -`. Read with the one CLI parser the verbs use.
fn metrics_reads_stdin(sub: Option<&str>, rest: &[std::ffi::OsString]) -> bool {
    use fgos_host_runtime::cli_args::{parse_args, FlagScalar, FlagValue};
    let Ok(parsed) = parse_args(rest) else {
        return false;
    };
    let text = |flag: &str| match parsed.flag(flag) {
        Some(FlagValue::One(FlagScalar::Str(value))) => Some(value.as_str()),
        _ => None,
    };
    match sub {
        Some("record") => {
            let file = text("json").or(parsed.positional.first().map(String::as_str));
            file.is_none_or(|file| file == "-")
        }
        _ => text("query") == Some("-"),
    }
}

/// Whether an exact `--help` or `-h` token follows the selector: a help
/// request, which the host answers from the verb manifest (`help.rs`).
fn wants_help_token(cli_args: &[std::ffi::OsString]) -> bool {
    cli_args.iter().skip(1).any(|a| a == "--help" || a == "-h")
}

/// Printed when `fgos` runs with no arguments: the three steps of a first run
/// (the same three `fgctl` and the README print) and the agent path.
const GET_STARTED: &str = "\
fgos - the foundation for generative agents

Get started:
  1. Install fgctl:      curl -fsSL https://github.com/vantt/forgent/releases/latest/download/install.sh | sh
  2. In your project:    fgctl init
  3. Run a task:         fgos run \"<prompt>\"

Agents / automation:
  Run `fgctl init`, then `fgos doctor --json` and run each `next` command it lists.

More: `fgos --help` lists every command, `fgos <command> --help` describes one,
`fgos --version` prints the version.
";

/// Refuses an unlisted selector: the exit-4 usage error, with the nearest verb
/// when the input looks like a typo of one, and the fault record of a malformed call.
fn refuse_unknown_verb(selector: &str, cli_args: &[std::ffi::OsString]) -> ! {
    // The old name of `ticket`: a head started before the rename still has it in its context, so it is answered
    // with the new name, not as an unknown word.
    let renamed = selector == "request";
    let message = if renamed {
        "`request result` is now: fgos ticket wait <id> [--timeout <seconds>] | fgos ticket list"
            .to_owned()
    } else {
        format!(
            "unknown verb \"{selector}\". Usage: fgos <{}> ...",
            help::verb_names().join("|")
        )
    };
    eprintln!("fgos: {message}");
    let mut verbs: Vec<&str> = command_routes().keys().map(String::as_str).collect();
    verbs.sort_unstable();
    if let Some(near) = suggest(selector, verbs.into_iter()).filter(|_| !renamed) {
        eprintln!("did you mean `fgos {near}`?");
    }
    if let Some(path) = invocation_doors::record_unknown_verb(selector, cli_args, &message) {
        eprintln!("fgos: invocation fault recorded to {}", path.display());
    }
    std::process::exit(exit_codes::validation());
}

/// Prints a help answer and ends the process: the text on stdout and exit 0,
/// or one stderr line and exit 4 with nothing on stdout.
fn answer_help(answer: Result<String, help::Refusal>) -> ! {
    match answer {
        Ok(text) => {
            use std::io::Write;
            // A closed pipe (`fgos --help | head`) is the reader's choice, not a failure.
            let mut stdout = std::io::stdout().lock();
            let _ = stdout.write_all(text.as_bytes());
            let _ = stdout.flush();
            std::process::exit(exit_codes::ok());
        }
        Err(help::Refusal(message)) => {
            eprintln!("fgos: {message}");
            std::process::exit(exit_codes::validation());
        }
    }
}

/// Static provider table for the composition root.
static COMPOSITION_PROVIDERS: &[ProviderDescriptor] = &[
    fgos_distribution::DISTRIBUTION_BUILD_SHOW_DESCRIPTOR,
    wiring::gate_level::LEVEL_SHOW_DESCRIPTOR,
    fgos_observe::OBSERVE_METRICS_DESCRIPTOR,
    fgos_observe::OBSERVE_FRICTION_DESCRIPTOR,
    fgos_convention::CONVENTION_DESCRIPTOR,
    fgos_identity::IDENTITY_DESCRIPTOR,
    fgos_identity::IDENTITY_READ_DESCRIPTOR,
    fgos_identity::IDENTITY_WRITE_DESCRIPTOR,
    wiring::mailbox_verbs::SEND_DESCRIPTOR,
    wiring::mailbox_verbs::INBOX_DESCRIPTOR,
    wiring::mailbox_verbs::INBOX_CLAIM_DESCRIPTOR,
    wiring::mailbox_verbs::LIST_DESCRIPTOR,
    wiring::mailbox_verbs::STATUS_DESCRIPTOR,
    fgos_config::provider::CONFIG_READ_DESCRIPTOR,
    fgos_config::provider::CONFIG_WRITE_DESCRIPTOR,
    wiring::gateway_control::START_DESCRIPTOR,
    wiring::gateway_control::STOP_DESCRIPTOR,
    wiring::gateway_control::STATUS_DESCRIPTOR,
    wiring::store::SYNC_DESCRIPTOR,
    wiring::store::STATUS_DESCRIPTOR,
    wiring::store::SEAL_DESCRIPTOR,
    wiring::store::EXPORT_DESCRIPTOR,
    wiring::store::REVERT_DESCRIPTOR,
    wiring::store::DECLARE_LOST_DESCRIPTOR,
    wiring::store::REBUILD_DESCRIPTOR,
    wiring::questions::READ_DESCRIPTOR,
    wiring::questions::WRITE_DESCRIPTOR,
    wiring::git_incidents::STATUS_DESCRIPTOR,
    wiring::git_incidents::RECOVER_DESCRIPTOR,
    wiring::git_incidents::COMPACT_DESCRIPTOR,
    wiring::lock_status::DESCRIPTOR,
    wiring::choose::DESCRIPTOR,
    wiring::scheduler::DESCRIPTOR,
    wiring::daemon::STATUS_DESCRIPTOR,
    wiring::daemon::RUN_DESCRIPTOR,
    wiring::head_relay::DESCRIPTOR,
    wiring::resource_check::DESCRIPTOR,
    wiring::lock_fence::DESCRIPTOR,
    wiring::main_checkout_reset::DESCRIPTOR,
    wiring::plan_branch_push::DESCRIPTOR,
    wiring::plan_lint::DESCRIPTOR,
    wiring::doctor::DESCRIPTOR,
    wiring::wire_agents::DESCRIPTOR,
    wiring::uninstall::DESCRIPTOR,
    wiring::init::DESCRIPTOR,
    wiring::dispatch_decide::DECIDE_DESCRIPTOR,
    wiring::dispatch_decide::EXPLAIN_DESCRIPTOR,
    wiring::dispatch_subs::SHOW_RUN_DESCRIPTOR,
    wiring::dispatch_subs::WATCH_DESCRIPTOR,
    wiring::dispatch_subs::RECOVER_DESCRIPTOR,
    wiring::dispatch_subs::INSPECT_DESCRIPTOR,
    wiring::dispatch_subs::RECONCILE_DESCRIPTOR,
    wiring::dispatch_subs::PROBE_ACCOUNT_DESCRIPTOR,
    wiring::dispatch_subs::PROBE_SESSION_DESCRIPTOR,
    wiring::agents::DESCRIPTOR,
    wiring::can_i::DESCRIPTOR,
    wiring::human_gate::READ_DESCRIPTOR,
    wiring::human_gate::WRITE_DESCRIPTOR,
    wiring::run::DESCRIPTOR,
    wiring::worktree::CREATE_DESCRIPTOR,
    wiring::worktree::REMOVE_DESCRIPTOR,
    wiring::worktree::RESYNC_DESCRIPTOR,
    wiring::supervision::TICK_DESCRIPTOR,
    wiring::supervision::SUPERVISOR_READ_DESCRIPTOR,
    wiring::supervision::SUPERVISOR_WRITE_DESCRIPTOR,
    wiring::land::DESCRIPTOR,
    wiring::supervision::SLOTS_DESCRIPTOR,
    wiring::migrate::DESCRIPTOR,
    wiring::doc_locate::LOCATE_DESCRIPTOR,
    wiring::doc_check::DESCRIPTOR,
    wiring::doc_ticket::DESCRIPTOR,
    wiring::knowledge::DESCRIPTOR,
    wiring::knowledge::READ_DESCRIPTOR,
    wiring::knowledge::INDEX_DESCRIPTOR,
    wiring::workflow::DESCRIPTOR,
    wiring::search_space::DESCRIPTOR,
    wiring::portfolio::READ_DESCRIPTOR,
    wiring::portfolio::WRITE_DESCRIPTOR,
];

/// The payload root of the running release, for the verbs that read what it ships (its skills, its scripts).
pub(crate) fn active_payload_root() -> Result<std::path::PathBuf, String> {
    legacy_exec::resolve_payload().map(|payload| payload.root)
}

/// Every ref family the host's own doors publish outside the Store.
const REF_FAMILIES: &[fgos_git::RefFamily] = &[
    wiring::backlog_door::PLAN_CLAIMS,
    wiring::backlog_door::DISCUSSION_CLAIMS,
    wiring::presence::FAMILY,
    wiring::allocator_seat::FAMILY,
    #[cfg(unix)]
    wiring::mailbox_body::FAMILY,
];

/// How long the way back waits for each lock: a sync of the previous release can hold `event-seal` across its
/// transfers.
const DRAIN_LOCK_WAIT_MS: u64 = 60_000;

/// Finishes and compacts the recovery records of every claim, presence and mail-body ref of the clone at `root`, so a
/// release that guards them with `event-seal` finds none of this one's in its way.
fn drain_ref_chains(
    root: &std::path::Path,
    state: &std::path::Path,
) -> Result<fgos_git::RefDrain, String> {
    let failed = |e: fgos_git::OperationError| e.cause;
    let driver = fgos_git::GitDriver::new(state).map_err(failed)?;
    let repo = match driver.resolve_repo(root, root).map_err(failed)? {
        fgos_git::ResolveRepo::Repository(repo) => repo,
        _ => return Err("not a repository".into()),
    };
    let layout = fgos_store_open::Layout::new(repo.common_dir()).map_err(|e| e.to_string())?;
    fgos_git::drain_ref_chains(
        &driver,
        &repo,
        REF_FAMILIES,
        &fgos_store_open::publication_lock(&layout.common_dir).path,
        None,
        DRAIN_LOCK_WAIT_MS,
    )
    .map_err(failed)
}

/// `fgos internal git drain-ref-chains`: [`drain_ref_chains`] of the working directory's main checkout. Exit 0 when
/// nothing is left, 1 when a record stays or the drain failed.
fn drain_ref_chains_main(args: &[String]) -> i32 {
    if !args.is_empty() {
        eprintln!("usage: fgos internal git drain-ref-chains");
        return 2;
    }
    let drained = std::env::current_dir()
        .map_err(|e| e.to_string())
        .and_then(|cwd| {
            fgos_git::main_checkout_root(&cwd)
                .map_err(|e| e.cause)?
                .ok_or_else(|| "not inside a repository".to_owned())
        })
        .and_then(|main| drain_ref_chains(&main, &fgos_holder_lock::state_root().0));
    match drained {
        Ok(drain) => {
            println!(
                "{}",
                serde_json::to_string(&drain).expect("RefDrain serializes")
            );
            i32::from(!drain.left.is_empty())
        }
        Err(why) => {
            eprintln!("drain-ref-chains: {why}");
            1
        }
    }
}

fn main() {
    // The head permission table takes the rows of the packs the active release ships; installed before any route,
    // the `fgos internal` ones included, so the run supervisor's request socket reads the same table.
    fgos_session_host::permissions::install_pack_loader(pack_exec::load_pack_rows);
    // The backlog door and the widen judge ask the pack whose declared plan model covers a plan to check it.
    wiring::backlog_host::install_plan_check(pack_exec::ask_plan_check);
    fgos_workflow::digests::install_authored_content(
        fgos_work_item::render::artifact::authored_content,
    );
    wiring::backlog_host::install_flow_facts(wiring::supervision::flow_facts);
    // Every claim won or given back through the door is running work on the allocation ledger.
    wiring::backlog_host::install_after_claim(wiring::allocator::entries::after_claim);
    wiring::backlog_host::install_start_gate(wiring::allocator::holds::by_hand);
    wiring::backlog_host::install_placement(wiring::backlog_host::Placement {
        concerns: wiring::allocator::words::concerns,
        words: wiring::allocator::words::placement,
    });
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();

    // `fgos internal ...`: host routes for the Node payload (lock-fd,
    // lock-hold, quiesce-scan, lock-borrow-vectors). Dispatched before the
    // route table, composition and any spawn, so no child of this process
    // can inherit a descriptor handed to a route; not listed in
    // command-routes.json or help.
    if args.get(1).is_some_and(|a| a == "internal") {
        // `holder-lock-helper <role>`: the roles a re-executed binary plays
        // for the holder-lock port (see `fgos_holder_lock::helper`).
        if args.get(2).is_some_and(|a| a == "holder-lock-helper") {
            std::process::exit(fgos_holder_lock::helper::main(&args[3..]));
        }
        // `terminal-control <op>`: the key-addressed terminal port, one
        // operation per process (see `fgos_terminal_control::route`).
        // `store convert`: what the installer runs, as this release, after it activated it.
        if args.get(2).is_some_and(|a| a == "store") && args.get(3).is_some_and(|a| a == "convert")
        {
            let rest: Vec<String> = args[4..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::store_host::convert_main(&rest));
        }
        if args.get(2).is_some_and(|a| a == "terminal-control") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(fgos_terminal_control::route::main(&rest));
        }
        // `session-host <op>`: the placement port for worker and head sessions, one operation per
        // process (see `fgos_session_host::route`).
        if args.get(2).is_some_and(|a| a == "session-host") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(fgos_session_host::route::main(&rest));
        }
        // `claim-head (--discussion <dir> | --row <id>) --head <head role> --json`: takes a head's claim through the
        // work-item door before a planner or shaper head is placed (see `wiring::head_claim::claim_head`).
        if args.get(2).is_some_and(|a| a == "claim-head") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::head_claim::claim_head(&rest));
        }
        // `head-questions --run-dir <dir>`: a confined head's owner-question writes, asked over its request
        // socket and served here with the caller taken from the head's envelope (see `wiring::head_questions`).
        if args.get(2).is_some_and(|a| a == "head-questions") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::head_questions::main(&rest));
        }
        // `session-rotate --request <file>`: the detached executor of one head rotation (see
        // `wiring::head_session::rotate`).
        if args.get(2).is_some_and(|a| a == "session-rotate") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::head_session::rotate::executor_main(&rest));
        }
        // `head-relay --protocol 1 --run-dir <dir>`: a confined head's relay verbs (`land`, `run`, ...), and
        // `head-ticket --ticket <file>`: the detached runner of their tickets (see `wiring::head_relay`).
        if args
            .get(2)
            .is_some_and(|a| a == "head-relay" || a == "head-ticket")
        {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(if args[2] == "head-relay" {
                wiring::head_relay::main(&rest)
            } else {
                wiring::head_relay::ticket_main(&rest)
            });
        }
        // `head-request ...`: the retired route name a head started on an older release still calls; refused, never
        // served (see `fgos_run_supervisor::head_request::restart_required`).
        if args.get(2).is_some_and(|a| a == "head-request") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            let (code, answer) = fgos_run_supervisor::head_request::restart_required(&rest);
            println!("{answer}");
            std::process::exit(code);
        }
        // `daemon-move --dir <project>` and `daemon-replace <release dir> <digest>`: the detached processes of the
        // machine daemon's install door (see `wiring::daemon`).
        if let Some(route @ ("daemon-move" | "daemon-replace")) =
            args.get(2).and_then(|a| a.to_str())
        {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::daemon::internal(route, &rest));
        }
        // `message-bus deliver`: the items that arrived from another machine, handed to their receivers (see
        // `wiring::message_bus`).
        if args.get(2).is_some_and(|a| a == "message-bus") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::message_bus::internal(&rest));
        }
        // `fleet run --dir <project> --sender <machine> --id <call>`: the detached runner of one command another
        // machine sent (see `wiring::fleet::runner`).
        if args.get(2).is_some_and(|a| a == "fleet") && args.get(3).is_some_and(|a| a == "run") {
            let rest: Vec<String> = args[4..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::fleet::runner::main(&rest));
        }
        // `git drain-ref-chains`: the way back of the claim, presence and mail-body ref locks (see
        // `wiring::backlog_door::drain_ref_chains`).
        if args.get(2).is_some_and(|a| a == "git")
            && args.get(3).is_some_and(|a| a == "drain-ref-chains")
        {
            let rest: Vec<String> = args[4..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(drain_ref_chains_main(&rest));
        }
        // `source-payload <root>`: the one source-payload rule, for the release builder (see
        // `fgos_distribution::source_payload`).
        if args.get(2).is_some_and(|a| a == "source-payload") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(fgos_distribution::source_payload::route_main(&rest));
        }
        // `execution <op> --protocol 1`: the long or effectful Execution operations of the Node payload's
        // Execution seam (see `wiring::execution_routes`).
        if args.get(2).is_some_and(|a| a == "execution") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::execution_routes::main(&rest));
        }
        // `start-context compose --protocol 1`: the start text of an agent (see `wiring::start_context`).
        if args.get(2).is_some_and(|a| a == "start-context") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::start_context::main(&rest));
        }
        // `context-engine <op> --protocol 1`: the rule units checked and compiled (see `wiring::context_engine`).
        if args.get(2).is_some_and(|a| a == "context-engine") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::context_engine::main(&rest));
        }
        // `outside-text <op> --protocol 1`: the outside instruction text of a project, scanned, held and cut (see
        // `wiring::outside_text`).
        if args.get(2).is_some_and(|a| a == "outside-text") {
            let rest: Vec<String> = args[3..]
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            std::process::exit(wiring::outside_text::main(&rest));
        }
        // The run supervisor's routes: supervise, gate, adopt, attempt-step, head-request.
        let rest: Vec<String> = args[2..]
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        // A head's `session write` is published through the paths land, handed to the supervisor route as its port.
        let publisher = wiring::session_write_publish::publisher();
        // A post-receipt step runs from the Execution engine, handed to the supervisor route as its step runner.
        if let Some(route) = rest.first() {
            if let Some(code) = fgos_run_supervisor::route::main(
                route,
                &rest[1..],
                &publisher,
                &wiring::attempt_step::run_step,
            ) {
                std::process::exit(code);
            }
        }
        std::process::exit(fgos_holder_lock::route::main(&args[2..]));
    }

    // `fgos --version` prints one line, `fgos <version>`, like `fgctl --version`; the `version`
    // verb keeps the envelope for callers that read it.
    let owned_args: Vec<std::ffi::OsString> = args.iter().skip(1).cloned().collect();
    if owned_args.first().is_some_and(|a| a == "--version") {
        println!("fgos {}", env!("CARGO_PKG_VERSION"));
        std::process::exit(exit_codes::ok());
    }
    let cli_args = &owned_args[..];

    // No arguments: the first-run guide, not an error.
    if cli_args.is_empty() {
        print!("{GET_STARTED}");
        std::process::exit(exit_codes::ok());
    }

    // R1: No host-global options besides `--version` (answered above) -- the first positional
    // token is always the selector, dash-prefixed or not. `--help` and `-h`
    // are selectors in the route table like any verb (the manifest door);
    // every other dash-prefixed token has no route. Do NOT skip past a
    // leading dash-prefixed token while searching for "the real" selector:
    // that would let an unlisted option in front of a real selector (e.g.
    // `fgos --made-up version`) slip past R3's unknown-verb rejection and
    // fall through to whatever route the token after it happens to name.
    let selector = match cli_args.first().and_then(|a| a.to_str()) {
        Some(s) if !s.is_empty() => s,
        // R3: an empty or non-UTF-8 selector fails closed with the table's validation status.
        other => refuse_unknown_verb(other.unwrap_or(""), cli_args),
    };

    // `fgos --help|-h [<verb> [<sub>]] [--json]`: the manifest door, answered
    // here before any route lookup, composition or spawn.
    if selector == "--help" || selector == "-h" {
        answer_help(help::top_level(&cli_args[1..]));
    }

    let routes = command_routes();
    let route = match routes.get(selector) {
        Some(r) => r,
        // R3: Unknown/unlisted selector fails closed with exit code 4.
        None => refuse_unknown_verb(selector, cli_args),
    };

    // `fgos <verb> [<sub>] --help|-h [--json]` for a listed selector, `hook`
    // included: the verb's
    // manifest entry, never the operation. Only an exact help token counts,
    // even where the verb's own parser would take it as a flag value.
    if wants_help_token(cli_args) {
        answer_help(help::for_verb(cli_args));
    }

    // A `hook` kind (`hook mailbox`) runs here, before the composition root: the hook protocol needs exact stdout
    // bytes, exit 0 on every path, and no snapshot or async runtime on its
    // hot path.
    // A confined caller reaches the verbs of the head request contract only through its supervisor's request
    // socket, whatever route their selector has (PS-20). `session rotate` and `questions` keep the
    // doors they have.
    #[cfg(unix)]
    if wiring::supervision::is_confined() {
        let head_socket = wiring::supervision::head_socket().is_some();
        if let Some(confined) = routing::confined_head_call(cli_args, head_socket) {
            std::process::exit(wiring::supervision::send_confined(confined));
        }
    }

    let call = Call::new(cli_args);
    let lane = routing::decide(route, &call);
    if let Lane::HookRefused(kind) = &lane {
        let (text, to_stderr, code) = routing::hook_refusal(kind.as_deref());
        if to_stderr {
            eprint!("{text}");
        } else {
            print!("{text}");
        }
        std::process::exit(code);
    }
    if let Lane::HookProtocol(kind) = lane {
        match kind {
            HookKind::MailboxSync => wiring::mailbox_sync::main(&cli_args[2..]),
            HookKind::Mailbox => wiring::mailbox_hook::main(&cli_args[2..]),
            HookKind::SessionRotation => wiring::session_rotation_hook::main(&cli_args[2..]),
            HookKind::DispatchDecide => wiring::dispatch_decide::hook_main(&cli_args[2..]),
            HookKind::Questions => wiring::questions_hook::main(&cli_args[2..]),
            HookKind::MainCheckoutDeleteGuard => wiring::delete_guard_hook::main(&cli_args[2..]),
            HookKind::DecisionQuestion => wiring::decision_question_hook::main(&cli_args[2..]),
            HookKind::OwnerReaction => wiring::owner_reaction_hook::main(&cli_args[2..]),
        }
    }
    // A domain pack's verb runs in the pack's own binary, after the same doors as a native verb.
    if let Lane::Pack { pack } = &lane {
        std::process::exit(pack_exec::run(route, pack, cli_args));
    }

    // Composition root: build snapshot and InvocationService.
    let snapshot = build_snapshot(CATALOG, COMPOSITION_PROVIDERS, "fgos-composition-root-v1");
    let service = InvocationService::new(snapshot);
    service.register_provider(Arc::new(fgos_distribution::BuildShowProvider::new()));
    service.register_provider(Arc::new(wiring::gate_level::LevelShowProvider::new()));
    let observe_wiring = Arc::new(fgos_observe::ObserveWiring {
        sources: wiring::metrics_sources::build_metrics_sources(),
        work_source: wiring::metrics_sources::build_work_observation_source(),
        coverage_scanner: fgos_run_result::scan_coverage,
        unit_summary_scanner: wiring::metrics_sources::build_unit_summary_scanner(),
        record_environment: Box::new(wiring::observe_query::HostRecordEnvironment {
            payload_root: active_payload_root,
        }),
    });
    for descriptor in [
        fgos_observe::OBSERVE_METRICS_DESCRIPTOR,
        fgos_observe::OBSERVE_FRICTION_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(fgos_observe::ObserveProvider::for_descriptor(
            descriptor,
            Arc::clone(&observe_wiring),
        )));
    }
    service.register_provider(Arc::new(fgos_convention::ConventionProvider::new()));
    for descriptor in [
        fgos_identity::IDENTITY_DESCRIPTOR,
        fgos_identity::IDENTITY_READ_DESCRIPTOR,
        fgos_identity::IDENTITY_WRITE_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            fgos_identity::IdentityProvider::for_descriptor(descriptor)
                .with_log_door(Arc::new(wiring::identity_log::StoreLogDoor))
                .with_terminal(Arc::new(wiring::terminal_tabs::HerdrTabs))
                .with_presence_door(Arc::new(wiring::presence::OriginPresence::here())),
        ));
    }
    for descriptor in [
        wiring::mailbox_verbs::SEND_DESCRIPTOR,
        wiring::mailbox_verbs::INBOX_DESCRIPTOR,
        wiring::mailbox_verbs::INBOX_CLAIM_DESCRIPTOR,
        wiring::mailbox_verbs::LIST_DESCRIPTOR,
        wiring::mailbox_verbs::STATUS_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::mailbox_verbs::MailboxProvider::for_descriptor(descriptor),
        ));
    }
    for descriptor in [
        fgos_config::provider::CONFIG_READ_DESCRIPTOR,
        fgos_config::provider::CONFIG_WRITE_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            fgos_config::provider::ConfigProvider::for_descriptor(descriptor),
        ));
    }
    for descriptor in [
        wiring::gateway_control::START_DESCRIPTOR,
        wiring::gateway_control::STOP_DESCRIPTOR,
        wiring::gateway_control::STATUS_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::gateway_control::GatewayProvider::for_descriptor(descriptor),
        ));
    }
    for descriptor in [
        wiring::store::SYNC_DESCRIPTOR,
        wiring::store::STATUS_DESCRIPTOR,
        wiring::store::SEAL_DESCRIPTOR,
        wiring::store::EXPORT_DESCRIPTOR,
        wiring::store::REVERT_DESCRIPTOR,
        wiring::store::DECLARE_LOST_DESCRIPTOR,
        wiring::store::REBUILD_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(wiring::store::StoreProvider::for_descriptor(
            descriptor,
        )));
    }
    for descriptor in [
        wiring::questions::READ_DESCRIPTOR,
        wiring::questions::WRITE_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::questions::QuestionsProvider::for_descriptor(descriptor),
        ));
    }
    for descriptor in [
        wiring::git_incidents::STATUS_DESCRIPTOR,
        wiring::git_incidents::RECOVER_DESCRIPTOR,
        wiring::git_incidents::COMPACT_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::git_incidents::GitIncidentsProvider::for_descriptor(descriptor),
        ));
    }
    for descriptor in [
        wiring::worktree::CREATE_DESCRIPTOR,
        wiring::worktree::REMOVE_DESCRIPTOR,
        wiring::worktree::RESYNC_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::worktree::WorktreeProvider::for_descriptor(descriptor),
        ));
    }
    for descriptor in [
        wiring::supervision::TICK_DESCRIPTOR,
        wiring::supervision::SUPERVISOR_READ_DESCRIPTOR,
        wiring::supervision::SUPERVISOR_WRITE_DESCRIPTOR,
        wiring::supervision::SLOTS_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::supervision::SupervisionProvider::for_descriptor(
                descriptor,
                active_payload_root,
            ),
        ));
    }
    service.register_provider(Arc::new(wiring::land::LandProvider::new(
        active_payload_root,
    )));
    service.register_provider(Arc::new(wiring::lock_status::LockStatusProvider::new()));
    service.register_provider(Arc::new(wiring::choose::ChooseProvider::new()));
    service.register_provider(Arc::new(wiring::scheduler::SchedulerProvider::new()));
    for descriptor in [
        wiring::daemon::STATUS_DESCRIPTOR,
        wiring::daemon::RUN_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(wiring::daemon::DaemonProvider::for_descriptor(
            descriptor,
        )));
    }
    service.register_provider(Arc::new(wiring::head_relay::TicketProvider::new()));
    service.register_provider(Arc::new(
        wiring::resource_check::ResourceCheckProvider::new(),
    ));
    service.register_provider(Arc::new(wiring::lock_fence::LockFenceProvider::new()));
    service.register_provider(Arc::new(
        wiring::main_checkout_reset::MainCheckoutResetProvider::new(),
    ));
    service.register_provider(Arc::new(
        wiring::plan_branch_push::PlanBranchPushProvider::new(),
    ));
    service.register_provider(Arc::new(wiring::plan_lint::PlanLintProvider::new()));
    service.register_provider(Arc::new(wiring::doctor::DoctorProvider::new()));
    service.register_provider(Arc::new(wiring::wire_agents::WireAgentsProvider::new()));
    service.register_provider(Arc::new(wiring::uninstall::UninstallProvider::new(
        active_payload_root,
    )));
    service.register_provider(Arc::new(wiring::init::InitProvider::new()));
    service.register_provider(Arc::new(wiring::migrate::MigrateProvider::new(|root| {
        wiring::backlog_host::index_inputs(root)
            .1
            .items
            .into_keys()
            .collect()
    })));
    for descriptor in [
        wiring::dispatch_decide::DECIDE_DESCRIPTOR,
        wiring::dispatch_decide::EXPLAIN_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::dispatch_decide::DispatchProvider::for_descriptor(descriptor),
        ));
    }
    for descriptor in wiring::dispatch_subs::DESCRIPTORS {
        service.register_provider(Arc::new(
            wiring::dispatch_subs::DispatchSubProvider::for_descriptor(descriptor),
        ));
    }
    service.register_provider(Arc::new(wiring::agents::AgentsProvider::new(
        active_payload_root,
    )));
    service.register_provider(Arc::new(wiring::can_i::CanIProvider::new()));
    for descriptor in [
        wiring::human_gate::READ_DESCRIPTOR,
        wiring::human_gate::WRITE_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(wiring::human_gate::GateProvider::for_descriptor(
            descriptor,
        )));
    }
    service.register_provider(Arc::new(wiring::run::RunProvider::new()));
    service.register_provider(Arc::new(wiring::doc_locate::DocProvider::new(
        active_payload_root,
    )));
    service.register_provider(Arc::new(wiring::doc_check::DocCheckProvider::new(
        active_payload_root,
    )));
    service.register_provider(Arc::new(wiring::doc_ticket::DocTicketProvider::new()));
    service.register_provider(Arc::new(wiring::search_space::SearchSpaceProvider::new()));
    for descriptor in [
        wiring::knowledge::DESCRIPTOR,
        wiring::knowledge::READ_DESCRIPTOR,
        wiring::knowledge::INDEX_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::knowledge::KnowledgeProvider::for_descriptor(descriptor),
        ));
    }
    service.register_provider(Arc::new(wiring::workflow::WorkflowProvider::new()));
    for descriptor in [
        wiring::portfolio::READ_DESCRIPTOR,
        wiring::portfolio::WRITE_DESCRIPTOR,
    ] {
        service.register_provider(Arc::new(
            wiring::portfolio::BacklogProvider::for_descriptor(
                descriptor,
                wiring::backlog_host::add_env(active_payload_root),
            )
            .with_door(Arc::new(|root, call, caller| {
                // The print takes the merge slot in its own land, so it is not a door call either.
                if call.sub == "print" {
                    return wiring::backlog_print::run(root);
                }
                wiring::backlog_host::run_call(root, active_payload_root, call, caller)
            })),
        ));
    }

    match lane {
        Lane::HookProtocol(_) | Lane::HookRefused(_) | Lane::Pack { .. } => {
            unreachable!("a hook or pack call ends the process above")
        }
        Lane::Native { operation_id } => {
            let doors = invocation_doors::Doors::new(
                route,
                &call,
                cli_args,
                &invocation_doors::StoreLifecycle,
            );
            let entered = match doors.enter() {
                Ok(entered) => entered,
                Err(refused) => std::process::exit(refused.report()),
            };
            let ended = run_native(
                &service,
                &operation_id,
                cli_args,
                project_of(route, &entered),
            );
            doors.leave(&entered, &ended);
            std::process::exit(ended.code);
        }
    }
}

/// The project a native operation acts on. A verb that declares a store (`open`, `read`, `require`) acts on the
/// root the doors resolved and admitted, found or not: admission already judged a missing `.fgos` for its mode.
/// A verb that declares none reads a project only when one was found, or says why not.
fn project_of(
    route: &routing::CommandRouteDescriptor,
    entered: &Entered,
) -> Result<std::path::PathBuf, String> {
    let mode = StoreMode::parse(route.store.as_deref().unwrap_or("none"));
    if mode == StoreMode::None {
        entered.project.clone()
    } else {
        Ok(entered.root.root.clone())
    }
}

/// Runs one native operation of the composition root and presents its answer; returns how it ended.
/// `project` is the root the doors resolved, or why there is none: only the operations that read a project
/// consume it.
fn run_native(
    service: &InvocationService,
    route_operation: &str,
    cli_args: &[std::ffi::OsString],
    project: Result<std::path::PathBuf, String>,
) -> Ended {
    let op_id_owned = match cli_projector::native_operation_id(route_operation, cli_args) {
        Ok(id) => id,
        Err(err) => return cli_presenter::present_projection_error(&err),
    };
    let op_id_str = op_id_owned.as_str();

    // Only the invocations that take a payload on stdin read it, and
    // they read it to EOF. Every other native verb never touches
    // stdin, so an inherited-but-open stdin (heredoc, agent Bash tool,
    // pipe with a live writer) cannot block it.
    let stdin_data = if native_invocation_reads_stdin(op_id_str, cli_args) {
        use std::io::IsTerminal;
        if !std::io::stdin().is_terminal() {
            use std::io::Read;
            let mut buf = Vec::new();
            let max_bytes = 1024 * 1024;
            let mut handle = std::io::stdin().take(max_bytes as u64 + 1);
            handle.read_to_end(&mut buf).unwrap_or_default();
            if buf.len() > max_bytes {
                let message = "error: stdin payload exceeds 1 MiB limit [stdin-overflow]";
                eprintln!("fgos: {message}");
                return Ended {
                    code: exit_codes::validation(),
                    failure: Some(message.to_owned()),
                };
            }
            if !buf.is_empty() {
                Some(buf)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    let (invocation, request) =
        match cli_projector::project_cli_invocation(op_id_str, cli_args, project, stdin_data) {
            Ok(pair) => pair,
            Err(err) => return cli_presenter::present_projection_error(&err),
        };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("failed to build current-thread tokio runtime");

    let (res, record) = rt.block_on(async {
        service
            .invoke_with_record(invocation, request, &NoopEventSink)
            .await
    });

    legacy_exec::emit_invocation_record(&record);

    match res {
        Ok(outcome) => {
            let failure =
                cli_presenter::refusal_of(&outcome).map(|refusal| refusal.message.clone());
            let code = cli_presenter::present_outcome(
                &outcome,
                cli_args.iter().any(|arg| arg == "--json"),
            );
            Ended { code, failure }
        }
        Err(err) => Ended {
            code: cli_presenter::present_error(&err),
            failure: Some(err.to_string()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_production_composition_carries_no_test_fixture_provider() {
        for descriptor in COMPOSITION_PROVIDERS {
            assert!(
                !descriptor.operation_id.as_str().starts_with("test."),
                "production composition wires fixture operation {}",
                descriptor.operation_id.as_str()
            );
        }
    }
}
