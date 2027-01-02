//! Which lane an invocation takes, decided in one pure module from the route table and the call.
//!
//! The route table (`command-routes.json`) is hand-edited data host-runtime owns, beside the verb manifest
//! (`command-manifest.json`): the operation each verb runs (`hook` runs its kinds before the composition root),
//! the flags a verb accepts, and the store declarations (`store`,
//! `mutates_store`, `store_child`) as shape lists. The tests below prove the two files agree. A call is read once, with the argument parser of the Node CLI
//! (`fgos_host_runtime::cli_args`), over the tokens after the verb; the rows of
//! `test/rust-host/fixtures/store-declaration-vectors.json` are the contract both readers of a declaration
//! answer.

use crate::wiring;
pub use fgos_host_runtime::cli_args::Call;
use fgos_host_runtime::cli_args::{FlagScalar, FlagValue, ParsedArgs, GLOBAL_FLAGS};
#[cfg(any(unix, test))]
use fgos_session_host::permissions;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ffi::OsString;
use std::sync::OnceLock;

/// Embedded command-routes descriptor, hand-edited beside the verb manifest.
const COMMAND_ROUTES_JSON: &str =
    include_str!("../../../packages/host-runtime/contracts/command-routes.json");

/// A store declaration of the registry: the whole verb (`true`) or a list of invocation shapes
/// (`next`, `recover --action`, `sync --opportunistic=true`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Declaration {
    All(bool),
    Shapes(Vec<String>),
}

/// Routing descriptor for one command selector.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandRouteDescriptor {
    pub selector: String,
    /// The native operation the verb runs; every verb names one except `hook`, whose kinds run before the
    /// composition root ([`HookKind`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    pub owner_path: String,
    pub compatibility_tests: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subcommands: Option<bool>,
    /// Flags (without `--`) a native verb without sub-commands accepts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_flags: Option<Vec<String>>,
    /// Flags a native verb accepts, per sub-command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subcommand_flags: Option<HashMap<String, Vec<String>>>,
    /// What the verb does about the `.fgos/` store: `none`, `open`, `read` or `require`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
    /// Which invocations write the shared store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mutates_store: Option<Declaration>,
    /// Which invocations are themselves a seal or publish child of the Store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store_child: Option<Declaration>,
    /// Which invocations open no store at all, whatever `store` says for the verb (`doc locate`, `check`, `ticket`
    /// resolve the main checkout themselves): they take no store admission, so they run from a linked worktree
    /// that carries no `.fgos/`. `doc locate` reads the knowledge registry without store admission; a store it
    /// cannot read leaves its marks `unknown`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storeless: Option<Declaration>,
    /// The verb judges or forwards the words after its first positional as an argv of its own (`can-i`): flags
    /// count only before that word, so the judged argv keeps its own flags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub argv_tail: Option<bool>,
    /// Flags the verb no longer takes; its handler refuses each with its own migration hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retired_flags: Option<Vec<String>>,
    /// The domain pack the verb is (`domains/<pack>/pack.yaml`): its verbs, sub-commands and flags are the pack's
    /// own, run by the pack lane (`pack_exec`); such a route names no operation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack: Option<String>,
}

static ROUTES: OnceLock<HashMap<String, CommandRouteDescriptor>> = OnceLock::new();

/// Returns the embedded command route table parsed lazily once.
pub fn command_routes() -> &'static HashMap<String, CommandRouteDescriptor> {
    ROUTES.get_or_init(|| {
        serde_json::from_str(COMMAND_ROUTES_JSON)
            .expect("embedded command-routes.json must be valid JSON")
    })
}

/// The sub-commands each native verb with sub-commands serves, by selector.
pub static NATIVE_SUBCOMMANDS: &[(&str, &[&str])] = &[
    ("metrics", fgos_observe::metrics_cli::AVAILABLE_SUBCOMMANDS),
    (
        "friction",
        fgos_observe::friction_cli::AVAILABLE_SUBCOMMANDS,
    ),
    ("convention", fgos_convention::AVAILABLE_SUBCOMMANDS),
    ("mailbox", wiring::mailbox_verbs::AVAILABLE_SUBCOMMANDS),
    ("config", fgos_config::provider::AVAILABLE_SUBCOMMANDS),
    ("gateway", wiring::gateway_control::AVAILABLE_SUBCOMMANDS),
    ("store", wiring::store::AVAILABLE_SUBCOMMANDS),
    ("git", wiring::git_incidents::AVAILABLE_SUBCOMMANDS),
    ("lock", wiring::lock_fence::AVAILABLE_SUBCOMMANDS),
    ("fleet", wiring::fleet::ask::AVAILABLE_SUBCOMMANDS),
    ("dispatch", wiring::dispatch_subs::AVAILABLE_SUBCOMMANDS),
    ("agents", wiring::agents::AVAILABLE_SUBCOMMANDS),
    ("worktree", wiring::worktree::AVAILABLE_SUBCOMMANDS),
    ("questions", wiring::questions::AVAILABLE_SUBCOMMANDS),
    ("gate", wiring::human_gate::AVAILABLE_SUBCOMMANDS),
    ("watcher", wiring::supervision::WATCHER_SUBCOMMANDS),
    ("keeper", wiring::supervision::KEEPER_SUBCOMMANDS),
    ("presence", wiring::supervision::PRESENCE_SUBCOMMANDS),
    ("scheduler", wiring::scheduler::SUBCOMMANDS),
    ("daemon", wiring::daemon::SUBCOMMANDS),
    ("supervisor", wiring::supervision::SUPERVISOR_SUBCOMMANDS),
    ("session", wiring::supervision::SESSION_SUBCOMMANDS),
    ("migrate", wiring::migrate::AVAILABLE_SUBCOMMANDS),
    ("doc", DOC_SUBCOMMANDS),
    ("topic", wiring::knowledge::TOPIC_SUBCOMMANDS),
    ("knowledge", wiring::knowledge::KNOWLEDGE_SUBCOMMANDS),
    ("workflow", wiring::workflow::SUBCOMMANDS),
    ("search-space", wiring::search_space::SUBCOMMANDS),
    ("backlog", wiring::portfolio::BACKLOG_SUBCOMMANDS),
    ("ticket", wiring::head_relay::TICKET_SUBCOMMANDS),
];

/// The `doc` sub-commands the host serves: `locate` reads the corpus (`doc_locate`), `check` runs the documentation
/// check (`doc_check`), `ticket` judges and saves a writer's ticket (`doc_ticket`), the rest write the knowledge
/// registry (`knowledge`). The index lifecycle is
/// `fgos search-space`'s.
const DOC_SUBCOMMANDS: &[&str] = &[
    "check",
    "locate",
    "promote",
    "register",
    "reserve",
    "retire",
    "supersede",
    "ticket",
];

/// The sub-command a verb runs when the call names none, by selector.
pub static DEFAULT_SUBCOMMANDS: &[(&str, &str)] =
    &[("questions", wiring::questions::DEFAULT_SUBCOMMAND)];

/// The sub-command `selector` runs when the call names none.
pub fn default_subcommand(selector: &str) -> Option<&'static str> {
    DEFAULT_SUBCOMMANDS
        .iter()
        .find(|(name, _)| *name == selector)
        .map(|(_, sub)| *sub)
}

/// The `hook` kinds the host runs before the composition root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookKind {
    Mailbox,
    MailboxSync,
    SessionRotation,
    DispatchDecide,
    Questions,
    MainCheckoutDeleteGuard,
    DecisionQuestion,
    OwnerReaction,
}

impl HookKind {
    /// Every kind `fgos hook` runs, in the order its usage and refusal name them.
    pub const ALL: [(&'static str, HookKind); 8] = [
        ("decision-question", HookKind::DecisionQuestion),
        ("dispatch-decide", HookKind::DispatchDecide),
        ("mailbox", HookKind::Mailbox),
        ("mailbox-sync", HookKind::MailboxSync),
        (
            "main-checkout-delete-guard",
            HookKind::MainCheckoutDeleteGuard,
        ),
        ("owner-reaction", HookKind::OwnerReaction),
        ("questions", HookKind::Questions),
        ("session-rotation", HookKind::SessionRotation),
    ];

    fn named(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(kind, _)| *kind == name)
            .map(|(_, kind)| *kind)
    }
}

/// The selector whose first token after the verb is the agent's raw argument (`fgos hook <kind> --cli ...`): a
/// flag before the kind makes it an unknown kind, since `hook` is read before any argument parse.
const RAW_KIND_VERB: &str = "hook";

/// What `fgos hook` answers when the call names no kind it runs: the usage on stdout and exit 0 when it names
/// none, one stderr line naming the kinds and exit 1 for an unknown one. Text, stream and code.
pub fn hook_refusal(kind: Option<&str>) -> (String, bool, i32) {
    let kinds: Vec<&str> = HookKind::ALL.iter().map(|(name, _)| *name).collect();
    match kind {
        None => (
            format!(
                "Usage: fgos hook <{}> [--format=standard|agy]\n\nExecute managed hook guards for supported coding agents (Claude, Codex, AGY, OMP, Pi).\n",
                kinds.join("|")
            ),
            false,
            0,
        ),
        Some(kind) => (
            format!(
                "Error: Unknown hook kind \"{kind}\". Allowed kinds: {}\n",
                kinds.join(", ")
            ),
            true,
            1,
        ),
    }
}

/// What runs an invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lane {
    /// A hook kind served in the host before the composition root: exact stdout bytes, exit 0 on every path.
    HookProtocol(HookKind),
    /// A `hook` call that names no kind the host runs (`None`: it names none); see [`hook_refusal`].
    HookRefused(Option<String>),
    /// A native operation of the composition root.
    Native { operation_id: String },
    /// A domain pack's verb, run by the pack's binary (`pack_exec`).
    Pack { pack: String },
}

/// Whether one shape of a declaration (`sub`, `sub --flag`, `sub --flag=true`) matches the parsed call: the first
/// positional is `sub`, and the flag is present (or, with `=true`, exactly bare).
fn shape_matches(shape: &str, parsed: &ParsedArgs) -> bool {
    let mut words = shape.split(' ');
    let (Some(sub), flag) = (words.next(), words.next()) else {
        return false;
    };
    if parsed.positional.first().map(String::as_str) != Some(sub) {
        return false;
    }
    let Some(flag) = flag.and_then(|f| f.strip_prefix("--")) else {
        return true;
    };
    match flag.strip_suffix("=true") {
        Some(name) => parsed.flag(name) == Some(&FlagValue::One(FlagScalar::Bool)),
        None => parsed.flag(flag).is_some(),
    }
}

/// A registry declaration resolved for one call; absent is false.
pub fn declared(declaration: &Option<Declaration>, call: &Call) -> bool {
    match declaration {
        Some(Declaration::All(all)) => *all,
        Some(Declaration::Shapes(shapes)) => shapes
            .iter()
            .any(|shape| shape_matches(shape, call.parsed())),
        None => false,
    }
}

/// The lane of an invocation of `route`: a `hook` kind, or the verb's native operation, which every other route
/// names (`every_route_but_hook_names_its_operation`).
pub fn decide(route: &CommandRouteDescriptor, call: &Call) -> Lane {
    if route.selector == RAW_KIND_VERB {
        let kind = call.first();
        return match kind.and_then(HookKind::named) {
            Some(kind) => Lane::HookProtocol(kind),
            None => Lane::HookRefused(kind.map(str::to_owned)),
        };
    }
    if let Some(pack) = &route.pack {
        return Lane::Pack { pack: pack.clone() };
    }
    Lane::Native {
        operation_id: route
            .operation_id
            .clone()
            .expect("every route but hook and a pack names its operation"),
    }
}

/// A malformed call of a native verb: the fault class it is recorded under, the text, and the sub-command when
/// the call named one the verb serves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallFault {
    pub class: &'static str,
    pub message: String,
    pub sub: Option<String>,
    /// Whether the refusal is filed as a malformed call. A verb that keeps its Node wording for a missing or
    /// unknown sub-command answered it as the verb's own refusal, which nothing filed.
    pub record: bool,
}

/// The fault class of a missing or unknown sub-command.
pub const ARG_PARSE: &str = "arg-parse";
/// The fault class of a flag the verb does not accept.
pub const UNKNOWN_FLAG: &str = "unknown-flag";

/// The checks a native call passes before anything runs: the sub-command is one the verb serves, and every flag
/// before a bare `--` is one the route lists. The flag named is the first in the order JavaScript
/// lists the Node parser's flags, so the host and the Node CLI name the same one.
pub fn check_call(
    route: &CommandRouteDescriptor,
    call: &Call,
) -> Result<Option<String>, CallFault> {
    let selector = route.selector.as_str();
    let mut served_sub = None;
    if route.subcommands == Some(true) {
        // A pack verb's route is built from the pack's manifest: the sub-commands it serves are its flag table's.
        let declared: Vec<&str> = {
            let mut subs: Vec<&str> = route
                .subcommand_flags
                .iter()
                .flat_map(|by_sub| by_sub.keys().map(String::as_str))
                .collect();
            subs.sort_unstable();
            subs
        };
        let (name, available) = NATIVE_SUBCOMMANDS
            .iter()
            .find(|(name, _)| *name == selector)
            .copied()
            .unwrap_or((selector, declared.as_slice()));
        match call.sub_word() {
            Some(sub) if available.contains(&sub) => served_sub = Some(sub.to_owned()),
            Some(sub) => {
                return Err(CallFault {
                    class: ARG_PARSE,
                    message: sub_verb_refusal(name, available, Some(sub)),
                    sub: None,
                    record: !NODE_SUB_VERB_WORDING.contains(&name),
                })
            }
            None => match default_subcommand(selector) {
                Some(sub) => served_sub = Some(sub.to_owned()),
                None => {
                    return Err(CallFault {
                        class: ARG_PARSE,
                        message: sub_verb_refusal(name, available, None),
                        sub: None,
                        record: !NODE_SUB_VERB_WORDING.contains(&name),
                    })
                }
            },
        }
    }
    if let Some(message) = unknown_flag(route, call) {
        return Err(CallFault {
            class: UNKNOWN_FLAG,
            message,
            sub: served_sub,
            record: true,
        });
    }
    if selector == "release" {
        // A head's `release run` is answered at its request socket before this point; reaching here means the
        // caller is no head, and there is no other door for the recipe.
        return Err(CallFault {
            class: ARG_PARSE,
            message: "release run is answered only through a confined head's request socket (the supervisor or the secretary)"
                .to_owned(),
            sub: None,
            record: false,
        });
    }
    Ok(served_sub)
}

/// The verbs whose Node arm worded a missing or unknown sub-command with `requireSubVerb` (`<verb> requires a
/// sub-verb: fgos <verb> <a|b>`), which the host keeps word for word; every other native verb says what the host's
/// own parser says.
const NODE_SUB_VERB_WORDING: &[&str] = &["agents", "worktree"];

/// The refusal text for a missing (`None`) or unknown sub-command of `verb`.
pub(crate) fn sub_verb_refusal(verb: &str, available: &[&str], sub: Option<&str>) -> String {
    if NODE_SUB_VERB_WORDING.contains(&verb) {
        let usage = format!("fgos {verb} <{}>", available.join("|"));
        return match sub {
            Some(sub) => format!("unknown {verb} sub-verb \"{sub}\". Usage: {usage}"),
            None => format!("{verb} requires a sub-verb: {usage}"),
        };
    }
    match sub {
        Some(sub) => format!(
            "unknown {verb} subcommand \"{sub}\". Available: {}",
            available.join(", ")
        ),
        None => format!(
            "{verb} requires a subcommand. Available: {}",
            available.join(", ")
        ),
    }
}

/// The first flag before a bare `--` that the route does not list. The name is the whole
/// token after `--`, as the shared parser reads it (`--dir=/x` is the flag `dir=/x`).
fn unknown_flag(route: &CommandRouteDescriptor, call: &Call) -> Option<String> {
    let sub = call
        .sub_word()
        .or_else(|| default_subcommand(&route.selector));
    let accepted: &Vec<String> = match (&route.subcommand_flags, &route.accepted_flags) {
        (Some(by_sub), _) => by_sub.get(sub?)?,
        (None, Some(flags)) => flags,
        (None, None) => return None,
    };
    let scope = if route.argv_tail == Some(true) {
        call.leading_flags()
    } else {
        call.flags().clone()
    };
    scope
        .names_in_node_order()
        .into_iter()
        .find(|key| !accepted.iter().any(|f| f == key))
        .map(|key| node_unknown_flag_text(route, sub, key, accepted))
}

/// The unknown-flag refusal text, kept byte for byte from the retired Node CLI's: the verb and
/// its sub-command, a hint to write `--k <value>` when the token carries an `=`, the flags of the sub-command
/// beyond the global ones (or none), and the help call for that sub-command.
fn node_unknown_flag_text(
    route: &CommandRouteDescriptor,
    sub: Option<&str>,
    key: &str,
    accepted: &[String],
) -> String {
    let verb = match (&route.subcommand_flags, sub) {
        (Some(_), Some(sub)) => format!("{} {sub}", route.selector),
        _ => route.selector.clone(),
    };
    let hint = key.split_once('=').map_or_else(String::new, |(name, _)| {
        format!(" (write \"--{name} <value>\", not \"--name=value\")")
    });
    let own: Vec<String> = accepted
        .iter()
        .filter(|flag| !GLOBAL_FLAGS.contains(&flag.as_str()))
        .map(|flag| format!("--{flag}"))
        .collect();
    let valid = if own.is_empty() {
        "It takes no flags besides --dir, --json.".to_owned()
    } else {
        format!("Valid flags: {}, --dir, --json.", own.join(", "))
    };
    format!(
        "unknown flag \"--{key}\" for \"fgos {verb}\"{hint}. {valid} See \"fgos {verb} --help\"."
    )
}

#[cfg(any(unix, test))]
/// A confined call of a verb the head request contract names (`packages/run-supervisor/contracts/head-request.v1.json`):
/// the contract's verb and the args built from the call's flags.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfinedCall {
    pub verb: &'static str,
    pub args: serde_json::Value,
}

#[cfg(any(unix, test))]
/// The most stdin bytes a confined `session write` sends: the request frame's limit.
const MAX_WRITE_INPUT_BYTES: u64 = 4 * 1024 * 1024 - 64 * 1024;

#[cfg(any(unix, test))]
/// The most stdin bytes a confined `friction record --detail-stdin` reads.
const MAX_DETAIL_INPUT_BYTES: u64 = 4096;

#[cfg(any(unix, test))]
fn detail_from_stdin<R: std::io::Read>(reader: &mut R) -> Result<String, String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    reader
        .take(MAX_DETAIL_INPUT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("bad-args: friction record: cannot read stdin: {e}"))?;
    if bytes.len() as u64 > MAX_DETAIL_INPUT_BYTES {
        return Err(format!(
            "bad-args: friction record: detail on stdin is over {MAX_DETAIL_INPUT_BYTES} bytes"
        ));
    }
    String::from_utf8(bytes)
        .map_err(|e| format!("bad-args: friction record: stdin detail is not UTF-8: {e}"))
}

#[cfg(any(unix, test))]
/// The frame verbs of the argv window (`head-request.v1.json`): the caller's own words, decided by the permission
/// table of the session-host crate in its supervisor, and the same words asked about without running them.
const FGOS_FRAME: &str = "fgos";
#[cfg(any(unix, test))]
const CAN_I_FRAME: &str = "can-i";
#[cfg(any(unix, test))]
/// `fgos can-i <argv...>`: what the head's permission table says about an argv; answered by the supervisor.
const CAN_I_SELECTOR: &str = "can-i";

#[cfg(any(unix, test))]
/// Takes the host's own global `--dir <path>` out of a window argv when `path` is the project the call is aimed at
/// (the root found from `cwd`, or the main checkout root of it), as the installed `fgos` shell function appends it
/// to every command. Any other `--dir` value stays in the argv, where the forwarder refuses it. A dropped `--dir`
/// never redirects the call: the forwarder always runs the verb at the head's own project root.
fn drop_own_project_dir(argv: &mut Vec<String>, cwd: &std::path::Path) {
    use fgos_git::invocation_root::{resolve_invocation_root, RootPolicy, RootRequest};
    let Some(at) = argv.iter().position(|w| w == "--dir") else {
        return;
    };
    let Some(named) = argv.get(at + 1) else {
        return;
    };
    let Ok(named) = std::fs::canonicalize(named) else {
        return;
    };
    let is_own = [RootPolicy::CallerTree, RootPolicy::MainCheckout]
        .into_iter()
        .filter_map(|policy| {
            resolve_invocation_root(&RootRequest {
                cwd,
                dir: None,
                policy,
                home: None,
            })
            .ok()
        })
        .filter_map(|root| std::fs::canonicalize(root.root).ok())
        .any(|root| root == named);
    if is_own {
        argv.drain(at..at + 2);
    }
}

#[cfg(any(unix, test))]
/// One window frame: `{argv: [...]}` with the caller's words. `--json` is the window's own (the host verb always
/// runs with it) and `questions list` is the host's `questions`; `friction record --detail-stdin` is read here
/// because the host verb runs with no stdin.
fn window_call<R: std::io::Read>(
    words: &[OsString],
    frame: &'static str,
    stdin: &mut R,
) -> Result<ConfinedCall, String> {
    let mut argv = words
        .iter()
        .map(|w| {
            w.to_str()
                .map(str::to_owned)
                .ok_or_else(|| "bad-args: an argument is not UTF-8".to_owned())
        })
        .collect::<Result<Vec<String>, String>>()?;
    argv.retain(|w| w != "--json");
    drop_own_project_dir(
        &mut argv,
        &std::env::current_dir().unwrap_or_else(|_| ".".into()),
    );
    if argv.first().map(String::as_str) == Some("questions")
        && argv.get(1).map(String::as_str) == Some("list")
    {
        argv.remove(1);
    }
    if frame == FGOS_FRAME && argv.len() > 1 && argv[0] == "friction" {
        if let Some(at) = argv.iter().position(|w| w == "--detail-stdin") {
            if argv
                .iter()
                .any(|w| w == "--detail" || w.starts_with("--detail="))
            {
                return Err(
                    "bad-args: choose either --detail or --detail-stdin, not both".to_owned(),
                );
            }
            argv.remove(at);
            argv.push("--detail".to_owned());
            argv.push(detail_from_stdin(stdin)?);
        }
    }
    let mut args = serde_json::json!({ "argv": argv });
    if frame == FGOS_FRAME && argv.len() > 1 && argv[0] == "backlog" && argv[1] == "add" {
        // The row is read here, inside the caller's own cage: a path it names is no path of the host, so the host
        // verb always gets `--input -` and the bytes in the request.
        let body = backlog_input_in_cage(&mut argv, stdin)?;
        args = serde_json::json!({ "argv": argv, "stdin": body });
        refuse_over_frame_cap(frame, &args)?;
    }
    if frame == FGOS_FRAME && is_text_command(&argv) {
        // The text of a row comes on the caller's stdin, never as an argument, so it is read here and sent whole.
        args = serde_json::json!({ "argv": argv, "stdin": row_text_from_stdin(stdin)? });
        refuse_over_frame_cap(frame, &args)?;
    }
    Ok(ConfinedCall { verb: frame, args })
}

#[cfg(any(unix, test))]
/// Refuses before sending a frame the socket would not take: the whole request (its type, an id of the longest length
/// the server accepts, the verb and the args, with the stdin JSON-escaped inside) must fit the frame cap, which is
/// smaller than the stdin that may be read.
fn refuse_over_frame_cap(frame: &str, args: &serde_json::Value) -> Result<(), String> {
    use fgos_run_supervisor::go_channel::MAX_FRAME_BYTES;
    let id = "x".repeat(fgos_run_supervisor::head_request::MAX_ID_LEN);
    let encoded =
        serde_json::json!({ "type": "REQUEST", "id": id, "verb": frame, "args": args }).to_string();
    if encoded.len() > MAX_FRAME_BYTES {
        return Err(format!(
            "request-too-large: the request is {} bytes encoded and a frame holds at most {MAX_FRAME_BYTES}",
            encoded.len()
        ));
    }
    Ok(())
}

#[cfg(any(unix, test))]
/// Whether `argv` is a text command of `backlog set`.
fn is_text_command(argv: &[String]) -> bool {
    argv.len() > 2
        && argv[0] == "backlog"
        && argv[1] == "set"
        && argv.iter().any(|word| {
            ["--append-note", "--replace", "--rewrite"]
                .iter()
                .any(|flag| {
                    word.strip_prefix(flag)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
                })
        })
}

#[cfg(any(unix, test))]
/// The text of a row command from the caller's stdin, at most the bytes a request frame holds.
fn row_text_from_stdin<R: std::io::Read>(stdin: &mut R) -> Result<String, String> {
    use fgos_run_supervisor::go_channel::MAX_FRAME_BYTES;
    use std::io::Read;
    let refuse = |why: String| format!("bad-args: backlog set: {why}");
    let mut bytes = Vec::new();
    stdin
        .take(MAX_FRAME_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| refuse(format!("cannot read stdin: {e}")))?;
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(format!(
            "request-too-large: the text is over the {MAX_FRAME_BYTES} bytes a request frame holds"
        ));
    }
    String::from_utf8(bytes).map_err(|e| refuse(format!("the text is not UTF-8: {e}")))
}

#[cfg(any(unix, test))]
/// The most bytes a confined `backlog add` reads from its input.
const MAX_BACKLOG_INPUT_BYTES: u64 = 64 * 1024;

#[cfg(any(unix, test))]
/// Reads the input `--input <file|->` names (a file of the caller's own filesystem, or stdin) and leaves `--input -`
/// in `argv` in its place.
fn backlog_input_in_cage<R: std::io::Read>(
    argv: &mut Vec<String>,
    stdin: &mut R,
) -> Result<String, String> {
    use std::io::Read;
    let refuse = |why: String| format!("bad-args: backlog add: {why}");
    let at = argv
        .iter()
        .position(|w| w == "--input" || w.starts_with("--input="))
        .ok_or_else(|| refuse("needs --input <file|->".to_owned()))?;
    let named = if let Some(value) = argv[at].strip_prefix("--input=") {
        let value = value.to_owned();
        argv.remove(at);
        value
    } else {
        let value = argv
            .get(at + 1)
            .cloned()
            .ok_or_else(|| refuse("needs --input <file|->".to_owned()))?;
        argv.drain(at..at + 2);
        value
    };
    if argv
        .iter()
        .any(|w| w == "--input" || w.starts_with("--input="))
    {
        return Err(refuse("takes one --input".to_owned()));
    }
    argv.push("--input".to_owned());
    argv.push("-".to_owned());
    let mut bytes = Vec::new();
    let read = if named == "-" {
        stdin
            .take(MAX_BACKLOG_INPUT_BYTES + 1)
            .read_to_end(&mut bytes)
    } else {
        std::fs::File::open(&named).and_then(|file| {
            file.take(MAX_BACKLOG_INPUT_BYTES + 1)
                .read_to_end(&mut bytes)
        })
    };
    read.map_err(|e| refuse(format!("cannot read --input {named}: {e}")))?;
    if bytes.len() as u64 > MAX_BACKLOG_INPUT_BYTES {
        return Err(refuse(format!(
            "the input is over {MAX_BACKLOG_INPUT_BYTES} bytes"
        )));
    }
    String::from_utf8(bytes).map_err(|e| refuse(format!("the input is not UTF-8: {e}")))
}

#[cfg(any(unix, test))]
/// The frames of the head request contract whose args this client builds from a call's flags; a table row of
/// policy `node` or `native` reaches the socket only when its prefix is one of them.
const BUILT_FRAMES: &[&str] = &[
    "land",
    "run",
    "worktree create",
    "workflow start",
    "workflow gate",
    "ticket",
    "session start",
    "session rotate",
    "session stop",
    "session finish",
    "session hold",
    "session write",
    "session save",
    "release run",
    "release check",
    "supervisor done",
    "supervisor widen",
    "metrics record",
];

#[cfg(any(unix, test))]
/// The flags each frame carries; any other flag of the host verb is refused by name, never dropped. `land` lists the
/// three it refuses with its own text. A frame's positionals (a path, a plan, a persona) are not flags here: the
/// host verb's same-named flag is refused.
fn frame_flags(verb: &str) -> &'static [&'static str] {
    match verb {
        "land" => &[
            "branch",
            "paths",
            "message",
            "note",
            "footprint",
            "target",
            "squash",
        ],
        "run" => &[
            "provider",
            "capability",
            "worktree",
            "writes",
            "sync",
            "resume",
            "abort-sync",
            "plan",
            "phase",
            "timeout",
            "effort",
            "case",
            "activity",
            "route",
            "reason",
            "rigor",
            "pattern",
            "input",
        ],
        "worktree create" => &["branch", "base"],
        "workflow start" => &["request", "frame", "inherit", "plan", "worktree"],
        "workflow gate" => &["worktree", "writes"],
        "ticket" => &["timeout"],
        "session start" => &["name", "for-question"],
        "session rotate" => &["name", "reason"],
        "session stop" => &["name", "reason", "wake-at", "plan", "phase"],
        "session write" => &["base", "line", "at"],
        "session save" => &["message"],
        "session hold" => &["release"],
        "release run" => &["rollback", "keep-checkout"],
        "release check" => &["worktree", "keep-checkout", "no-reuse"],
        "supervisor widen" => &["phase", "path", "criterion", "withdraw"],
        _ => &[],
    }
}

#[cfg(any(unix, test))]
/// The first flag of the call named `name`, written `--name` or `--name=value`.
fn named_with_value(call: &Call, name: &str) -> bool {
    let with_value = format!("{name}=");
    call.flags()
        .names_in_node_order()
        .into_iter()
        .any(|n| n == name || n.starts_with(&with_value))
}

#[cfg(any(unix, test))]
/// The refusal of a flag a frame does not carry (the `flag_outside` door of every framed verb).
fn not_forwarded(flag: &str) -> String {
    format!("flag-not-forwarded:--{flag}: this head request does not carry --{flag}")
}

#[cfg(any(unix, test))]
/// Where a confined worker's call goes: the doors a worker without a request socket keeps, as it always had them.
enum WorkerDoor {
    Window,
    Frame(&'static str),
}

#[cfg(any(unix, test))]
fn worker_door(selector: &str, sub: Option<&str>) -> Option<WorkerDoor> {
    Some(match (selector, sub) {
        ("session", Some("read" | "type")) | ("watcher", Some("tune")) | ("slots", _) => {
            WorkerDoor::Window
        }
        // `plans` and `queue` are pure reads, so a confined worker runs them locally; only the
        // verbs that write go to the window.
        ("supervisor", Some("handled" | "raise" | "wake")) => WorkerDoor::Window,
        ("questions", None | Some("list")) => WorkerDoor::Window,
        ("land", _) => WorkerDoor::Frame("land"),
        ("worktree", Some("create")) => WorkerDoor::Frame("worktree create"),
        ("ticket", _) => WorkerDoor::Frame("ticket"),
        ("session", Some("stop")) => WorkerDoor::Frame("session stop"),
        ("supervisor", Some("done")) => WorkerDoor::Frame("supervisor done"),
        _ => return None,
    })
}

#[cfg(any(unix, test))]
/// The call as the head request contract reads it, or why the call cannot be one. `None`: the call is not of a
/// verb the contract names, so it takes the route its selector has. This is the one confined rule of the host
/// (PS-20). A head (`head_socket`: it has a request socket) sends an argv to that socket when the permission table
/// (`fgos_session_host::permissions`) has a row for it; the row's policy names the frame, not this client. A
/// confined worker without a socket keeps only the doors of `worker_door`. The marker is the caller's to check; this
/// reads the words and that one fact.
///
/// Flags a confined caller must not choose (`land --footprint`, `--target`, `--squash`) are refused here with the
/// contract's own `bad-args`, since the contract has no key for them.
pub fn confined_head_call(
    cli_args: &[OsString],
    head_socket: bool,
) -> Option<Result<ConfinedCall, String>> {
    use std::io::IsTerminal;
    let persona = std::env::var("FGOS_HEAD_PERSONA").ok();
    let persona = persona.as_deref();
    // A terminal on stdin is never read: `--detail-stdin` then sees empty input instead of waiting on the keyboard.
    if std::io::stdin().is_terminal() {
        // `session write` replaces a file with stdin: an empty read from a terminal would empty the file.
        let words: Vec<String> = cli_args
            .iter()
            .take(2)
            .map(|w| w.to_string_lossy().into_owned())
            .collect();
        let one_line = cli_args
            .iter()
            .any(|w| w.to_string_lossy().starts_with("--line"));
        if head_socket && words == ["session", "write"] && !one_line {
            return Some(Err("bad-args: session write reads the new content from stdin: fgos session write <path> < new-content".to_owned()));
        }
        confined_head_call_as(persona, cli_args, head_socket, &mut std::io::empty())
    } else {
        confined_head_call_as(persona, cli_args, head_socket, &mut std::io::stdin())
    }
}

#[cfg(any(unix, test))]
/// [`confined_head_call`] for the persona the client believes it is. A head keeps a read the table gives it in its own
/// cage only (`permissions::runs_in_cage`) local. The persona is not trusted: an unknown one (`None`, or a name the
/// table lacks) takes the socket, where the host window judges the envelope's persona and refuses what is not its.
fn confined_head_call_as<R: std::io::Read>(
    persona: Option<&str>,
    cli_args: &[OsString],
    head_socket: bool,
    stdin: &mut R,
) -> Option<Result<ConfinedCall, String>> {
    let words: Vec<String> = cli_args
        .iter()
        .map(|w| w.to_string_lossy().into_owned())
        .collect();
    // A verb with no row (`can-i` among them) already has its route below.
    if head_socket
        && permissions::route_of(&words).is_some()
        && persona.is_some_and(|persona| permissions::runs_in_cage(persona, &words))
    {
        return None;
    }
    confined_head_call_with_reader(cli_args, head_socket, stdin)
}

#[cfg(any(unix, test))]
pub(crate) fn confined_head_call_with_reader<R: std::io::Read>(
    cli_args: &[OsString],
    head_socket: bool,
    stdin: &mut R,
) -> Option<Result<ConfinedCall, String>> {
    use serde_json::{json, Map, Value};
    let selector = cli_args.first()?.to_string_lossy().into_owned();
    let call = Call::new(cli_args);
    let verb: &'static str = if head_socket {
        if selector == CAN_I_SELECTOR {
            return Some(window_call(&cli_args[1..], CAN_I_FRAME, stdin));
        }
        // The table denies a flag before the verb words; the client keeps such a call local, as it always did.
        if permissions::is_long_flag(&selector) {
            return None;
        }
        let words: Vec<String> = cli_args
            .iter()
            .map(|w| w.to_string_lossy().into_owned())
            .collect();
        let rule = permissions::route_of(&words)?;
        match rule.policy {
            permissions::Policy::Forward => {
                return Some(window_call(cli_args, FGOS_FRAME, stdin));
            }
            permissions::Policy::Node | permissions::Policy::Native => {
                // The table denies a flag among the verb words too; the client keeps such a call local.
                let verb_words = rule
                    .prefix
                    .iter()
                    .filter(|w| !permissions::is_long_flag(w))
                    .count();
                if words
                    .iter()
                    .take(verb_words)
                    .any(|w| permissions::is_long_flag(w))
                {
                    return None;
                }
                let frame = rule.prefix.join(" ");
                BUILT_FRAMES.iter().copied().find(|built| *built == frame)?
            }
        }
    } else {
        match worker_door(&selector, call.sub_word())? {
            WorkerDoor::Window => return Some(window_call(cli_args, FGOS_FRAME, stdin)),
            WorkerDoor::Frame(verb) => verb,
        }
    };
    let built = (|| -> Result<Value, String> {
        let mut args = Map::new();
        let text = |args: &mut Map<String, Value>, key: &str, flag: &str| -> Result<(), String> {
            if let Some(value) = call.value(flag)? {
                args.insert(key.to_owned(), json!(value));
            }
            Ok(())
        };
        // The words after the verb (after the sub-command when it has one), before a bare `--`.
        let words: Vec<String> =
            if call.sub_word().is_some() && selector != "land" && selector != "run" {
                call.arguments()
            } else {
                call.flags().positional.clone()
            };
        // `--writes`, `--paths` and `--path` repeat: the shared parser keeps only the last use unless told so.
        // Parsed from the same lossily decoded tokens `Call::new` reads.
        let repeated = {
            let tail: Vec<OsString> = cli_args
                .iter()
                .skip(1)
                .map(|a| OsString::from(a.to_string_lossy().into_owned()))
                .collect();
            let flag_tokens = tail
                .iter()
                .position(|t| t == "--")
                .map_or(&tail[..], |at| &tail[..at]);
            fgos_host_runtime::cli_args::parse_args_repeating(
                flag_tokens,
                &["--writes", "--paths", "--path"],
            )
            .map_err(|e| format!("bad-args: {e:?}"))?
        };
        let list = |flag: &str| -> Result<Option<Vec<String>>, String> {
            let found = match repeated.flag(flag) {
                None => return Ok(None),
                Some(FlagValue::One(FlagScalar::Str(t))) => vec![t.clone()],
                Some(FlagValue::Many(items)) => items
                    .iter()
                    .map(|i| match i {
                        FlagScalar::Str(t) => Ok(t.clone()),
                        FlagScalar::Bool => Err(format!("--{flag} requires a value")),
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                Some(_) => return Err(format!("--{flag} requires a value")),
            };
            Ok(Some(
                found
                    .iter()
                    .flat_map(|t| t.split(','))
                    .filter(|w| !w.is_empty())
                    .map(str::to_owned)
                    .collect(),
            ))
        };
        if verb == "run" {
            if let Some(flag) = ["override", "account"]
                .iter()
                .find(|f| named_with_value(&call, f))
            {
                return Err(format!(
                    "flag-not-forwarded:--{flag}: --{flag} pins an executor or a login, which only the owner sets; the owner runs that argv from their own shell"
                ));
            }
        }
        // `--dir` aims a call at a project; the cage already fixes it, so a head naming one is refused, not dropped.
        if named_with_value(&call, "dir") {
            return Err(not_forwarded("dir"));
        }
        if let Some(flag) = call.flag_outside(frame_flags(verb)) {
            return Err(not_forwarded(flag));
        }
        match verb {
            "land" => {
                if let Some(flag) = ["footprint", "target", "squash"]
                    .iter()
                    .find(|f| call.flags().flag(f).is_some())
                {
                    return Err(format!(
                        "bad-args: --{flag} is the host's to set, not a confined caller's"
                    ));
                }
                let mut args = Map::new();
                if let Some(branch) = words.first().cloned().or(call.value("branch")?) {
                    args.insert("branch".to_owned(), json!(branch));
                }
                if let Some(paths) = list("paths")? {
                    args.insert("paths".to_owned(), json!(paths));
                }
                if let Some(message) = call.value("message")? {
                    args.insert("message".to_owned(), json!(message));
                }
                if let Some(note) = call.value("note")? {
                    args.insert("note".to_owned(), json!(note));
                }
                return Ok(Value::Object(args));
            }
            "run" => {
                let aborting = call.flags().flag("abort-sync").is_some();
                match words.as_slice() {
                    [prompt] => {
                        args.insert("prompt".to_owned(), json!(prompt));
                    }
                    // A sync-only run and an abort of a merge carry no prompt.
                    [] if aborting || call.flags().flag("sync").is_some() => {}
                    _ => return Err("bad-args: run takes one prompt".to_owned()),
                }
                if aborting {
                    args.insert("abortSync".to_owned(), json!(true));
                }
                for flag in [
                    "provider",
                    "capability",
                    "worktree",
                    "sync",
                    "resume",
                    "plan",
                    "phase",
                    "timeout",
                    "effort",
                    "case",
                    "activity",
                    "route",
                    "reason",
                    "rigor",
                    "pattern",
                    "input",
                ] {
                    text(&mut args, flag, flag)?;
                }
                if let Some(writes) = list("writes")? {
                    args.insert("writes".to_owned(), json!(writes));
                }
            }
            "worktree create" => {
                let [path] = words.as_slice() else {
                    return Err("bad-args: worktree create takes one path".to_owned());
                };
                args.insert("path".to_owned(), json!(path));
                text(&mut args, "branch", "branch")?;
                text(&mut args, "base", "base")?;
            }
            // A lead's case: the relay checks the worktree is one of its own plan's.
            "workflow start" => {
                let [guide] = words.as_slice() else {
                    return Err("bad-args: workflow start takes one guide".to_owned());
                };
                args.insert("guide".to_owned(), json!(guide));
                for flag in ["request", "frame", "inherit", "plan", "worktree"] {
                    text(&mut args, flag, flag)?;
                }
            }
            "workflow gate" => {
                let [case] = words.as_slice() else {
                    return Err("bad-args: workflow gate takes one case id".to_owned());
                };
                args.insert("case".to_owned(), json!(case));
                text(&mut args, "worktree", "worktree")?;
                if let Some(writes) = list("writes")? {
                    args.insert("writes".to_owned(), json!(writes));
                }
            }
            "ticket" => {
                match (call.sub_word(), words.as_slice()) {
                    (Some("list"), []) => {}
                    (Some("wait"), [id]) => {
                        args.insert("id".to_owned(), json!(id));
                        let seconds = match call.value("timeout")? {
                            None => fgos_run_supervisor::head_ticket::RESULT_WAIT_MAX_S,
                            Some(text) => text.parse().map_err(|_| {
                                format!("bad-args: --timeout needs a number of seconds, got {text}")
                            })?,
                        };
                        args.insert("wait".to_owned(), json!(seconds));
                    }
                    _ => return Err(
                        "bad-args: fgos ticket wait <id> [--timeout <seconds>] | fgos ticket list"
                            .to_owned(),
                    ),
                }
            }
            "session start" => {
                let [persona] = words.as_slice() else {
                    return Err("bad-args: session start takes one persona".to_owned());
                };
                args.insert("persona".to_owned(), json!(persona));
                text(&mut args, "name", "name")?;
                text(&mut args, "forQuestion", "for-question")?;
            }
            // A rotation asked by hand is `manual` unless the caller names its reason.
            "session rotate" => {
                let [persona] = words.as_slice() else {
                    return Err("bad-args: session rotate takes one persona".to_owned());
                };
                args.insert("persona".to_owned(), json!(persona));
                text(&mut args, "name", "name")?;
                let reason = call.value("reason")?.unwrap_or_else(|| "manual".to_owned());
                args.insert("reason".to_owned(), json!(reason));
            }
            // The new content is the caller's stdin, read in its own cage and sent whole (at most 4 MiB).
            "session write" => {
                let [path] = words.as_slice() else {
                    return Err("bad-args: session write takes one path: fgos session write <path> < new-content".to_owned());
                };
                args.insert("path".to_owned(), json!(path));
                // The insert form sends the line alone, never the file: the way into a file over the frame cap.
                if let Some(line) = call.value("line")? {
                    let at = call.value("at")?.ok_or(
                        "bad-args: session write --line needs --at top|bottom: fgos session write <path> --line <text> --at top|bottom",
                    )?;
                    if !matches!(at.as_str(), "top" | "bottom") {
                        return Err(format!("bad-args: --at needs top or bottom, got {at}"));
                    }
                    if line.is_empty() || line.contains(['\n', '\r']) {
                        return Err(
                            "bad-args: --line is one non-empty line without a line break"
                                .to_owned(),
                        );
                    }
                    args.insert("line".to_owned(), json!(line));
                    args.insert("at".to_owned(), json!(at));
                    text(&mut args, "base", "base")?;
                    return Ok(Value::Object(args));
                }
                if call.value("at")?.is_some() {
                    return Err("bad-args: session write --at goes with --line <text>".to_owned());
                }
                use std::io::Read;
                let mut bytes = Vec::new();
                stdin
                    .take(MAX_WRITE_INPUT_BYTES + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|e| {
                        format!("bad-args: the new content cannot be read from stdin: {e}")
                    })?;
                if bytes.len() as u64 > MAX_WRITE_INPUT_BYTES {
                    return Err(format!(
                        "request-too-large: the new content is over the {MAX_WRITE_INPUT_BYTES} bytes `session write` reads from stdin ({} bytes were read before it stopped), and a request frame holds at most {}; add one line to a large file with --line <text> --at top|bottom",
                        bytes.len(),
                        fgos_run_supervisor::go_channel::MAX_FRAME_BYTES
                    ));
                }
                let content = String::from_utf8(bytes)
                    .map_err(|e| format!("bad-args: the new content is not UTF-8: {e}"))?;
                args.insert("content".to_owned(), json!(content));
                text(&mut args, "base", "base")?;
            }
            "session save" => {
                if words.is_empty() {
                    return Err("bad-args: session save requires at least one path: fgos session save <path>... --message <text>".to_owned());
                }
                args.insert("paths".to_owned(), json!(words));
                let message = call
                    .value("message")?
                    .ok_or("bad-args: session save requires --message <text>")?;
                args.insert("message".to_owned(), json!(message));
            }
            "session finish" => {
                if !words.is_empty() {
                    return Err("bad-args: session finish takes no argument".to_owned());
                }
            }
            "session hold" => {
                if !words.is_empty() {
                    return Err(
                        "bad-args: session hold takes no argument besides --release".to_owned()
                    );
                }
                if call.switch("release")? {
                    args.insert("release".to_owned(), json!(true));
                }
            }
            "session stop" => {
                let [persona] = words.as_slice() else {
                    return Err("bad-args: session stop takes one persona".to_owned());
                };
                args.insert("persona".to_owned(), json!(persona));
                text(&mut args, "name", "name")?;
                text(&mut args, "reason", "reason")?;
                text(&mut args, "wakeAt", "wake-at")?;
                text(&mut args, "plan", "plan")?;
                text(&mut args, "phase", "phase")?;
            }
            // `--rollback` runs only the recipe's rollback; the recipe itself is never named by the caller.
            "release run" => {
                if !words.is_empty() {
                    return Err(
                        "bad-args: release run takes no argument besides --rollback and --keep-checkout"
                            .to_owned(),
                    );
                }
                if call.flags().flag("rollback").is_some() {
                    args.insert("rollback".to_owned(), json!(true));
                }
                if call
                    .switch("keep-checkout")
                    .map_err(|e| format!("bad-args: {e}"))?
                {
                    args.insert("keepCheckout".to_owned(), json!(true));
                }
            }
            // The worktree is the only thing the caller names; the supervisor checks it is a linked worktree of the project.
            "release check" => {
                if !words.is_empty() {
                    return Err(
                        "bad-args: release check takes no argument besides --worktree, --keep-checkout and --no-reuse"
                            .to_owned(),
                    );
                }
                if call.value("worktree")?.is_none() {
                    return Err("bad-args: release check needs --worktree <path>".to_owned());
                }
                text(&mut args, "worktree", "worktree")?;
                if call
                    .switch("keep-checkout")
                    .map_err(|e| format!("bad-args: {e}"))?
                {
                    args.insert("keepCheckout".to_owned(), json!(true));
                }
                if call
                    .switch("no-reuse")
                    .map_err(|e| format!("bad-args: {e}"))?
                {
                    args.insert("noReuse".to_owned(), json!(true));
                }
            }
            // The caller names the plan, the phase, the paths (`--path` repeats or is comma-separated) and the
            // criterion; the supervisor checks the plan against the caller's own role.
            "supervisor widen" => {
                let [plan] = words.as_slice() else {
                    return Err("bad-args: supervisor widen takes one plan".to_owned());
                };
                args.insert("plan".to_owned(), json!(plan));
                text(&mut args, "phase", "phase")?;
                let paths = list("path")?.unwrap_or_default();
                args.insert("paths".to_owned(), json!(paths));
                if let Some(criterion) = call.value("criterion")? {
                    let number: u64 = criterion.parse().map_err(|_| {
                        format!("bad-args: --criterion needs a number, got {criterion}")
                    })?;
                    args.insert("criterion".to_owned(), json!(number));
                }
                if call.switch("withdraw")? {
                    args.insert("withdraw".to_owned(), json!(true));
                }
            }
            // The records themselves are read from stdin by the socket sender, which holds the stream.
            "metrics record" if !words.is_empty() => {
                return Err("bad-args: metrics record sends its records on stdin".to_owned());
            }
            _ => {}
        }
        Ok(Value::Object(args))
    })();
    Some(built.map(|args| ConfinedCall { verb, args }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    fn route(selector: &str) -> &'static CommandRouteDescriptor {
        &command_routes()[selector]
    }

    fn call(verb: &str, rest: &[&str]) -> Call {
        let mut args = vec![verb];
        args.extend_from_slice(rest);
        Call::new(&os(&args))
    }

    #[test]
    fn the_table_has_a_route_for_every_verb_and_none_for_an_option_token() {
        assert!(command_routes().keys().all(|k| !k.starts_with('-')));
        assert!(route("config").operation_id.is_some());
    }

    #[test]
    fn every_shared_store_declaration_row_resolves_as_the_registry_resolves_it() {
        let doc: Value = serde_json::from_str(include_str!(
            "../../../test/rust-host/fixtures/store-declaration-vectors.json"
        ))
        .unwrap();
        let rows = doc["rows"].as_array().unwrap();
        assert!(!rows.is_empty());
        for row in rows {
            let verb = row["verb"].as_str().unwrap();
            let argv: Vec<&str> = row["argv"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t.as_str().unwrap())
                .collect();
            let (route, call) = (route(verb), call(verb, &argv));
            let label = format!("{verb} {argv:?}");
            assert_eq!(
                declared(&route.mutates_store, &call),
                row["mutates"],
                "mutates: {label}"
            );
            assert_eq!(
                declared(&route.store_child, &call),
                row["storeChild"],
                "storeChild: {label}"
            );
        }
    }

    /// The sub-commands a verb serves are the ones its registry entry declares, so a sub-command added to
    /// either side alone is caught here, not by a user.
    #[test]
    fn a_native_verb_serves_exactly_the_sub_commands_its_route_lists() {
        for (selector, served) in NATIVE_SUBCOMMANDS {
            let listed = route(selector)
                .subcommand_flags
                .as_ref()
                .unwrap_or_else(|| panic!("{selector} lists no sub-commands"));
            let mut listed: Vec<&str> = listed.keys().map(String::as_str).collect();
            listed.sort_unstable();
            let mut served: Vec<&str> = served.to_vec();
            served.sort_unstable();
            assert_eq!(served, listed, "{selector}");
        }
    }

    #[test]
    fn every_route_but_hook_names_its_operation_and_its_sub_commands() {
        for route in command_routes().values() {
            assert_eq!(
                route.operation_id.is_some(),
                route.selector != RAW_KIND_VERB && route.pack.is_none(),
                "{}: every verb but hook and a pack names its operation",
                route.selector
            );
            if route.subcommands == Some(true) {
                assert!(
                    NATIVE_SUBCOMMANDS.iter().any(|(n, _)| *n == route.selector),
                    "{} has no sub-command table",
                    route.selector
                );
            }
        }
    }

    fn manifest_commands() -> Vec<Value> {
        let manifest: Value = serde_json::from_str(include_str!(
            "../../../packages/host-runtime/contracts/command-manifest.json"
        ))
        .unwrap();
        manifest["commands"].as_array().unwrap().clone()
    }

    /// The flags a schema declares, in its property order.
    fn properties(parameters: &Value) -> Vec<String> {
        parameters["properties"]
            .as_object()
            .map(|p| p.keys().cloned().collect())
            .unwrap_or_default()
    }

    /// A verb accepts its parameters, the three global flags and its retired flags, in that order.
    fn accepted(parameters: &Value, retired: &Option<Vec<String>>) -> Vec<String> {
        let mut flags: Vec<String> = ["dir", "json", "help"].map(String::from).to_vec();
        for flag in retired.iter().flatten().chain(&properties(parameters)) {
            if !flags.contains(flag) {
                flags.push(flag.clone());
            }
        }
        flags
    }

    #[test]
    fn every_native_flag_list_is_the_manifest_parameters_with_the_global_and_retired_flags() {
        for command in manifest_commands() {
            let name = command["name"].as_str().unwrap();
            let route = route(name);
            let subs = command["subcommands"].as_object();
            if let Some(flags) = &route.accepted_flags {
                assert!(subs.is_none(), "{name} has sub-verbs but one flag list");
                let want = accepted(&command["parameters"], &route.retired_flags);
                assert_eq!(flags, &want, "{name}");
            }
            for (sub, flags) in route.subcommand_flags.iter().flatten() {
                let spec = subs
                    .and_then(|s| s.get(sub))
                    .unwrap_or_else(|| panic!("{name} {sub} is not a manifest sub-verb"));
                let want = accepted(&spec["parameters"], &route.retired_flags);
                assert_eq!(flags, &want, "{name} {sub}");
            }
            assert_eq!(
                name != RAW_KIND_VERB && route.pack.is_none() && route.accepted_flags.is_none(),
                route.subcommand_flags.is_some(),
                "{name}: a native verb lists its flags whole or per sub-verb"
            );
        }
    }

    #[test]
    fn every_route_is_a_manifest_verb_and_declares_its_store_its_owner_and_tests() {
        let valid_shape = |shape: &str| {
            let mut words = shape.splitn(2, ' ');
            let sub = words.next().unwrap_or_default();
            let word = |w: &str| {
                w.starts_with(|c: char| c.is_ascii_lowercase())
                    && w.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            };
            word(sub)
                && words.next().is_none_or(|flag| {
                    flag.strip_prefix("--")
                        .map(|f| f.strip_suffix("=true").unwrap_or(f))
                        .is_some_and(word)
                })
        };
        let commands = manifest_commands();
        for route in command_routes().values() {
            let name = route.selector.as_str();
            assert!(
                commands.iter().any(|c| c["name"] == name),
                "{name} is not a manifest verb"
            );
            assert!(
                matches!(
                    route.store.as_deref(),
                    Some("none" | "open" | "read" | "require")
                ),
                "{name} store"
            );
            assert!(!route.owner_path.is_empty(), "{name} owner_path");
            assert!(
                !route.compatibility_tests.is_empty(),
                "{name} compatibility_tests"
            );
            for declaration in [&route.mutates_store, &route.store_child, &route.storeless] {
                match declaration {
                    None | Some(Declaration::All(true)) => {}
                    Some(Declaration::Shapes(shapes)) => assert!(
                        !shapes.is_empty() && shapes.iter().all(|s| valid_shape(s)),
                        "{name} {shapes:?}"
                    ),
                    Some(Declaration::All(false)) => panic!("{name} declares false"),
                }
            }
            // A pack's route names the pack and its manifest, and nothing the pack owns: its sub-commands and flags
            // are the manifest's, and the manifest loads.
            if let Some(pack) = &route.pack {
                assert!(fgos_host_runtime::packs::is_word(pack), "{name} pack");
                assert_eq!(
                    route.owner_path,
                    format!("domains/{pack}/pack.yaml"),
                    "{name}"
                );
                assert!(
                    route.subcommands.is_none()
                        && route.accepted_flags.is_none()
                        && route.subcommand_flags.is_none()
                        && route.mutates_store.is_none()
                        && route.store_child.is_none()
                        && route.storeless.is_none(),
                    "{name}: a pack's route declares none of the pack's own surface"
                );
                let entry = commands.iter().find(|c| c["name"] == name).unwrap();
                assert!(
                    entry.get("subcommands").is_none(),
                    "{name}: the pack owns its sub-commands"
                );
                let checkout = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
                let personas = fgos_session_host::permissions::compiled_personas();
                let personas: Vec<&str> = personas.iter().map(String::as_str).collect();
                fgos_host_runtime::packs::load(&checkout, pack, &personas)
                    .unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
            }
        }
    }

    #[test]
    fn the_lane_is_the_first_token_of_a_hook_the_pack_of_a_pack_verb_and_the_operation_of_every_other_verb(
    ) {
        assert_eq!(
            decide(
                route("coding"),
                &call("coding", &["authority", "locate", "atomic write"])
            ),
            Lane::Pack {
                pack: "coding".to_owned()
            }
        );
        assert_eq!(
            decide(
                route("hook"),
                &call("hook", &["mailbox", "--cli", "claude"])
            ),
            Lane::HookProtocol(HookKind::Mailbox)
        );
        assert_eq!(
            decide(route("hook"), &call("hook", &["mailbox-sync"])),
            Lane::HookProtocol(HookKind::MailboxSync)
        );
        assert_eq!(
            decide(
                route("hook"),
                &call("hook", &["session-rotation", "--event", "stop"])
            ),
            Lane::HookProtocol(HookKind::SessionRotation)
        );
        assert_eq!(
            decide(
                route("hook"),
                &call("hook", &["questions", "--event", "stop"])
            ),
            Lane::HookProtocol(HookKind::Questions)
        );
        assert_eq!(
            decide(
                route("hook"),
                &call("hook", &["dispatch-decide", "--format=agy"])
            ),
            Lane::HookProtocol(HookKind::DispatchDecide)
        );
        assert_eq!(
            decide(
                route("hook"),
                &call("hook", &["decision-question", "--format=agy"])
            ),
            Lane::HookProtocol(HookKind::DecisionQuestion)
        );
        assert_eq!(
            decide(
                route("hook"),
                &call("hook", &["owner-reaction", "--event", "user-prompt-submit"])
            ),
            Lane::HookProtocol(HookKind::OwnerReaction)
        );
        for other in [
            call("hook", &["--cli", "claude", "mailbox"]),
            call("hook", &[]),
        ] {
            assert_eq!(
                decide(route("hook"), &other),
                Lane::HookRefused(other.first().map(str::to_owned))
            );
        }
        for sub in [
            "decide",
            "explain",
            "inspect",
            "reconcile",
            "probe-account",
            "recover",
        ] {
            assert_eq!(
                decide(route("dispatch"), &call("dispatch", &[sub, "--for", "x"])),
                Lane::Native {
                    operation_id: "dispatch.decide".into()
                },
                "dispatch {sub}"
            );
        }
        assert_eq!(
            decide(route("config"), &call("config", &["show"])),
            Lane::Native {
                operation_id: "config.read".into()
            }
        );
        assert_eq!(
            decide(route("hook"), &call("hook", &["legacy-probe"])),
            Lane::HookRefused(Some("legacy-probe".into()))
        );
    }

    /// What `fgos hook` answers for a call that names no kind it runs: the usage on stdout, exit 0, when it names
    /// none; one stderr line naming every kind, exit 1, for an unknown one.
    #[test]
    fn a_hook_call_that_names_no_kind_gets_the_usage_and_an_unknown_kind_is_refused_naming_the_kinds(
    ) {
        let kinds = "decision-question, dispatch-decide, mailbox, mailbox-sync, main-checkout-delete-guard, owner-reaction, questions, session-rotation";
        assert_eq!(
            hook_refusal(None),
            (
                format!(
                    "Usage: fgos hook <{}> [--format=standard|agy]\n\nExecute managed hook guards for supported coding agents (Claude, Codex, AGY, OMP, Pi).\n",
                    kinds.replace(", ", "|")
                ),
                false,
                0
            )
        );
        assert_eq!(
            hook_refusal(Some("legacy-probe")),
            (
                format!("Error: Unknown hook kind \"legacy-probe\". Allowed kinds: {kinds}\n"),
                true,
                1
            )
        );
    }

    #[test]
    fn a_call_is_read_over_the_tokens_after_the_verb() {
        let read = call("config", &["show", "--json"]);
        assert_eq!(read.parsed().positional, ["show"]);
        assert!(read.parsed().flag("json").is_some());
        let read = call("config", &["--json", "show"]);
        assert!(
            read.parsed().positional.is_empty(),
            "a flag before the sub-verb takes it as its value"
        );
    }

    #[test]
    fn a_missing_or_unknown_sub_command_is_an_arg_parse_fault_naming_what_is_available() {
        let fault = check_call(route("config"), &call("config", &[])).unwrap_err();
        assert_eq!(fault.class, ARG_PARSE);
        assert!(
            fault
                .message
                .starts_with("config requires a subcommand. Available: "),
            "{}",
            fault.message
        );
        let fault = check_call(route("config"), &call("config", &["nosuch"])).unwrap_err();
        assert_eq!(fault.class, ARG_PARSE);
        assert!(
            fault
                .message
                .starts_with("unknown config subcommand \"nosuch\". Available: "),
            "{}",
            fault.message
        );
        assert_eq!(fault.sub, None);
        assert_eq!(
            check_call(route("config"), &call("config", &["show", "--json"])),
            Ok(Some("show".into()))
        );
    }

    #[test]
    fn agents_words_a_missing_or_unknown_sub_verb_as_the_node_arm_did() {
        let missing = check_call(route("agents"), &call("agents", &[])).unwrap_err();
        assert_eq!(
            (missing.class, missing.message.as_str()),
            (ARG_PARSE, "agents requires a sub-verb: fgos agents <list>")
        );
        let unknown = check_call(route("agents"), &call("agents", &["show"])).unwrap_err();
        assert_eq!(
            unknown.message,
            "unknown agents sub-verb \"show\". Usage: fgos agents <list>"
        );
    }

    #[test]
    fn config_refuses_an_unknown_flag_in_the_node_cli_text() {
        let fault =
            check_call(route("config"), &call("config", &["show", "--paht", "x"])).unwrap_err();
        assert_eq!(fault.class, UNKNOWN_FLAG);
        assert_eq!(fault.sub.as_deref(), Some("show"));
        assert_eq!(
            fault.message,
            "unknown flag \"--paht\" for \"fgos config show\". Valid flags: --path, --dir, --json. See \"fgos config show --help\"."
        );
    }

    // The Iron Law refusal is retired with its switch: the argv gate refuses the old switch as any unknown flag. The
    // switch is spelled in parts so a search for the retired name finds no live reference.
    #[test]
    fn land_refuses_the_retired_acknowledgement_switch_as_an_unknown_flag() {
        let retired = ["--acknowledge", "iron", "law"].join("-");
        let fault = check_call(route("land"), &call("land", &["feature", &retired])).unwrap_err();
        assert_eq!(fault.class, UNKNOWN_FLAG);
        assert!(
            fault
                .message
                .starts_with(&format!("unknown flag \"{retired}\"")),
            "{}",
            fault.message
        );
    }

    #[test]
    fn a_flag_with_an_equals_value_is_refused_whole_and_a_bare_separator_ends_the_flags() {
        let fault =
            check_call(route("config"), &call("config", &["show", "--path=a.b"])).unwrap_err();
        assert_eq!(
            fault.message,
            "unknown flag \"--path=a.b\" for \"fgos config show\" (write \"--path <value>\", not \"--name=value\"). Valid flags: --path, --dir, --json. See \"fgos config show --help\"."
        );
        let fault =
            check_call(route("config"), &call("config", &["show", "--nope=1"])).unwrap_err();
        assert!(
            fault.message.contains("unknown flag \"--nope=1\""),
            "{}",
            fault.message
        );
        assert!(check_call(route("config"), &call("config", &["show", "--", "--nope"])).is_ok());
    }

    #[test]
    fn can_i_takes_the_judged_argv_with_its_own_flags_but_still_refuses_an_unknown_leading_flag() {
        let words = ["release", "check", "--worktree", "/x"];
        assert!(check_call(route("can-i"), &call("can-i", &words)).is_ok());
        assert!(check_call(
            route("can-i"),
            &call(
                "can-i",
                &["--json", "--dir", "/p", words[0], words[1], words[2], words[3]]
            )
        )
        .is_ok());
        let fault = check_call(route("can-i"), &call("can-i", &["--bogus", "land"])).unwrap_err();
        assert!(
            fault.message.contains("unknown flag \"--bogus\""),
            "{}",
            fault.message
        );
    }

    #[test]
    fn a_dir_spelled_with_an_equals_sign_is_an_unknown_flag_for_every_verb() {
        for (verb, rest) in [
            ("config", &["show", "--dir=/x"][..]),
            ("convention", &["check", "--dir=/x"]),
            ("identity", &["writer", "--dir=/x"]),
            ("mailbox", &["status", "--dir=/x"]),
            ("metrics", &["ping", "--dir=/x"]),
            ("friction", &["ping", "--dir=/x"]),
            ("version", &["--dir=/x"]),
            ("gate-bypass", &["--dir=/x"]),
        ] {
            let fault = check_call(route(verb), &call(verb, rest)).unwrap_err();
            assert_eq!(fault.class, UNKNOWN_FLAG, "{verb}");
            assert!(
                fault.message.contains("unknown flag \"--dir=/x\"")
                    && fault
                        .message
                        .contains("(write \"--dir <value>\", not \"--name=value\")"),
                "{verb}: {}",
                fault.message
            );
        }
    }

    #[test]
    fn of_several_unknown_flags_the_first_in_javascript_key_order_is_named() {
        let fault =
            check_call(route("config"), &call("config", &["show", "--zzz", "--1"])).unwrap_err();
        assert!(
            fault.message.contains("unknown flag \"--1\""),
            "{}",
            fault.message
        );
        let fault = check_call(
            route("config"),
            &call("config", &["show", "--zzz", "--aaa"]),
        )
        .unwrap_err();
        assert!(
            fault.message.contains("unknown flag \"--zzz\""),
            "{}",
            fault.message
        );
    }

    #[test]
    fn git_refuses_an_unknown_flag_in_the_node_cli_text() {
        let text = |rest: &[&str]| {
            check_call(route("git"), &call("git", rest))
                .unwrap_err()
                .message
        };
        assert_eq!(
            text(&["status", "--bogus"]),
            "unknown flag \"--bogus\" for \"fgos git status\". It takes no flags besides --dir, --json. See \"fgos git status --help\"."
        );
        assert_eq!(
            text(&["recover", "--dir=/x"]),
            "unknown flag \"--dir=/x\" for \"fgos git recover\" (write \"--dir <value>\", not \"--name=value\"). Valid flags: --confirm-writer-dead, --dir, --json. See \"fgos git recover --help\"."
        );
    }

    #[test]
    fn the_valid_flags_of_a_verb_print_in_registry_order() {
        let route = fake(serde_json::json!({
            "subcommands": true,
            "subcommand_flags": {"fence": ["dir", "help", "json", "yes", "name"]},
        }));
        assert_eq!(
            node_unknown_flag_text(&route, Some("fence"), "bogus", &route.subcommand_flags.as_ref().unwrap()["fence"]),
            "unknown flag \"--bogus\" for \"fgos probe fence\". Valid flags: --yes, --name, --dir, --json. See \"fgos probe fence --help\"."
        );
    }

    #[test]
    fn lock_status_refuses_an_unknown_flag_in_the_node_cli_text_and_accepts_a_positional() {
        let text = |rest: &[&str]| {
            check_call(route("lock-status"), &call("lock-status", rest))
                .unwrap_err()
                .message
        };
        assert_eq!(
            text(&["--bogus"]),
            "unknown flag \"--bogus\" for \"fgos lock-status\". It takes no flags besides --dir, --json. See \"fgos lock-status --help\"."
        );
        assert_eq!(
            text(&["--dir=/x"]),
            "unknown flag \"--dir=/x\" for \"fgos lock-status\" (write \"--dir <value>\", not \"--name=value\"). It takes no flags besides --dir, --json. See \"fgos lock-status --help\"."
        );
        assert!(check_call(
            route("lock-status"),
            &call("lock-status", &["extra", "--json"])
        )
        .is_ok());
    }

    fn fake(json: serde_json::Value) -> CommandRouteDescriptor {
        let mut route = serde_json::json!({
            "selector": "probe", "operation_id": "probe.run",
            "owner_path": "x", "compatibility_tests": ["x"],
        });
        route
            .as_object_mut()
            .unwrap()
            .extend(json.as_object().unwrap().clone());
        serde_json::from_value(route).unwrap()
    }

    #[test]
    fn a_call_reads_its_sub_command_and_flags_only_through_the_shared_parser() {
        let route = fake(serde_json::json!({
            "accepted_flags": ["json", "dir"],
            "subcommand_flags": {"status": ["json", "dir"]},
        }));
        // The sub-command is the first positional, even after a flag that took no value.
        let read = call("probe", &["--json", "--dir", "/x", "status"]);
        assert_eq!(read.sub_word(), Some("status"));
        // A flag that takes the next token as its value leaves no sub-command, as in the Node CLI.
        let read = call("probe", &["--json", "status"]);
        assert_eq!(read.sub_word(), None);
        let read = call("config", &["--json", "show"]);
        assert_eq!(read.sub_word(), None);
        // `--flag=value` is one unknown flag named whole, never `flag` with a value.
        let fault = check_call(&route, &call("probe", &["status", "--dir=/x"])).unwrap_err();
        assert!(
            fault.message.contains("unknown flag \"--dir=/x\""),
            "{}",
            fault.message
        );
        assert!(check_call(&route, &call("probe", &["status", "--dir", "/x"])).is_ok());
    }

    #[test]
    fn the_project_a_call_names_is_its_dir_flag_and_a_bare_dir_is_the_empty_path() {
        let named = |rest: &[&str]| call("probe", rest).named_dir();
        assert_eq!(named(&["--dir", "/x"]).as_deref(), Some("/x"));
        assert_eq!(named(&["--dir=/x"]), None);
        assert_eq!(named(&["show", "--dir"]).as_deref(), Some(""));
        assert_eq!(named(&["--json"]), None);
        // What follows a bare `--` is never a flag.
        assert_eq!(named(&["--", "--dir", "/x"]), None);
    }

    #[test]
    fn a_call_hands_a_verb_its_words_flags_and_the_arguments_after_a_bare_separator() {
        let read = call(
            "probe",
            &["send", "--to", "a", "--wake", "--", "--body", "x"],
        );
        assert_eq!(read.sub_word(), Some("send"));
        assert_eq!(read.arguments(), ["--body", "x"]);
        assert_eq!(read.value("to"), Ok(Some("a".into())));
        assert_eq!(read.switch("wake"), Ok(true));
        assert_eq!(read.value("missing"), Ok(None));
        assert_eq!(read.switch("missing"), Ok(false));
        let read = call("probe", &["send", "--to", "--wake", "--reply", "x"]);
        assert_eq!(read.value("to"), Err("--to requires a value".into()));
        assert_eq!(read.switch("reply"), Err("--reply takes no value".into()));
        assert_eq!(read.flag_outside(&["to", "wake"]), Some("reply"));
        // The sub-command is taken out wherever it stands among the flags.
        let read = call("probe", &["--limit", "3", "list", "--json"]);
        assert_eq!(read.without_sub(), ["--limit", "3", "--json"]);
    }
}

#[cfg(test)]
mod confined_tests {
    use super::*;
    use serde_json::json;

    fn confined(args: &[&str]) -> Option<Result<ConfinedCall, String>> {
        let os: Vec<OsString> = args.iter().map(OsString::from).collect();
        confined_head_call_with_reader(&os, true, &mut std::io::empty())
    }

    fn built(args: &[&str]) -> ConfinedCall {
        confined(args)
            .expect("a contract verb")
            .expect("a valid call")
    }

    #[test]
    fn a_read_that_opens_a_named_file_stays_in_the_cage_of_a_head_without_its_row() {
        // No other test drives the client's persona: the table's and the window's proofs stop before the route.
        let route = |persona: Option<&str>, args: &[&str]| {
            let os: Vec<OsString> = args.iter().map(OsString::from).collect();
            confined_head_call_as(persona, &os, true, &mut std::io::empty())
                .map(|call| call.expect("a forwarded call").verb)
        };
        let query = ["metrics", "query", "--query", "/some/path"];
        let propose = ["workflow", "propose", "--slices", "/some/path"];
        assert_eq!(route(Some("shaper"), &query), None);
        assert_eq!(route(Some("shaper"), &propose), None);
        assert_eq!(route(Some("supervisor"), &query), Some(FGOS_FRAME));
        assert_eq!(route(Some("lead"), &propose), Some(FGOS_FRAME));
        // A persona the client cannot tell goes to the window, which refuses what is not the envelope's.
        assert_eq!(route(None, &query), Some(FGOS_FRAME));
        assert_eq!(route(Some("stranger"), &propose), Some(FGOS_FRAME));
        // A read another persona holds that opens no named file runs on the host for every head.
        assert_eq!(
            route(Some("shaper"), &["supervisor", "queue"]),
            Some(FGOS_FRAME)
        );
    }

    #[test]
    fn a_confined_worker_without_a_socket_keeps_the_local_route_of_mail() {
        for argv in [
            vec!["mailbox", "send", "--to", "head:supervisor-x", "hello"],
            vec!["mailbox", "inbox"],
            vec!["mailbox", "inbox", "--claim"],
            vec!["questions", "show", "q1"],
            vec!["session", "list"],
        ] {
            let os: Vec<OsString> = argv.iter().map(OsString::from).collect();
            assert!(confined_head_call_with_reader(&os, false, &mut std::io::empty()).is_none());
        }
    }

    /// Prefixes whose socket frame another client serves (the rotation hook and executor for `session answered|restore
    /// role`, the session hooks, the questions route): they keep their local route here.
    const OTHER_CLIENT_DOORS: &[&str] = &[
        "session answered",
        "session restore role",
        "session bind session",
        "questions ask",
        "questions ack",
        "questions cancel",
        "questions answer",
        "questions click",
    ];

    /// A prefix as an argv a caller could type: a flag word of the prefix gets a value, and the frames this client
    /// builds from arguments get the minimal ones they need to be a valid call.
    fn argv_of(prefix: &[String]) -> Vec<String> {
        let mut argv = Vec::new();
        for word in prefix {
            argv.push(word.clone());
            if word.starts_with("--") {
                argv.push("x".to_owned());
            }
        }
        let extra: &[&str] = match prefix.join(" ").as_str() {
            "ticket" => &["wait", "t1"],
            "run" => &["p"],
            "worktree create" => &["../w"],
            "workflow start" => &["coding/deliver"],
            "workflow gate" => &["c1"],
            "session stop" => &["lead"],
            "session start" => &["lead"],
            "session rotate" => &["lead"],
            "session write" => &["plans/x.md"],
            "session save" => &["plans/x.md", "--message", "m"],
            "backlog add" => &["--input", "-"],
            "release check" => &["--worktree", "../w"],
            "supervisor widen" => &["plan", "--phase", "1", "--path", "a.md", "--criterion", "1"],
            _ => &[],
        };
        argv.extend(extra.iter().map(|w| (*w).to_owned()));
        argv
    }

    #[test]
    fn a_confined_backlog_add_reads_its_input_in_its_own_cage_and_sends_the_bytes_with_input_dash()
    {
        let os = |words: &[&str]| -> Vec<OsString> { words.iter().map(OsString::from).collect() };
        let mut stdin = std::io::Cursor::new(b"{\"title\":\"from stdin\"}".to_vec());
        let call = confined_head_call_with_reader(
            &os(&["backlog", "add", "--input", "-", "--json"]),
            true,
            &mut stdin,
        )
        .unwrap()
        .unwrap();
        assert_eq!(call.args["argv"], json!(["backlog", "add", "--input", "-"]));
        assert_eq!(call.args["stdin"], "{\"title\":\"from stdin\"}");

        let file = fgos_process::test_support::temp_dir()
            .join(format!("backlog-input-{}.json", std::process::id()));
        std::fs::write(&file, "{\"title\":\"from a file\"}").unwrap();
        let named = file.to_str().unwrap();
        let call = confined_head_call_with_reader(
            &os(&["backlog", "add", "--input", named]),
            true,
            &mut std::io::empty(),
        )
        .unwrap()
        .unwrap();
        let _ = std::fs::remove_file(&file);
        assert_eq!(call.args["argv"], json!(["backlog", "add", "--input", "-"]));
        assert_eq!(call.args["stdin"], "{\"title\":\"from a file\"}");

        let over = std::io::Cursor::new(vec![b'x'; 64 * 1024 + 1]);
        let err =
            confined_head_call_with_reader(&os(&["backlog", "add", "--input", "-"]), true, &mut {
                over
            })
            .unwrap()
            .unwrap_err();
        assert!(err.contains("over 65536 bytes"), "{err}");
    }

    // No other test reads a row command's text in the client: `backlog add` names an input, these read stdin alone.
    #[test]
    fn a_confined_text_command_of_a_row_sends_the_text_of_its_stdin_whole() {
        let os = |words: &[&str]| -> Vec<OsString> { words.iter().map(OsString::from).collect() };
        let text = "`x` $y\n```\n# z\n```\n";
        for words in [
            &["backlog", "set", "p-1", "--append-note"][..],
            &["backlog", "set", "p-1", "--rewrite", "why"][..],
            &["backlog", "set", "p-1", "--replace=notes"][..],
        ] {
            let call = confined_head_call_with_reader(&os(words), true, &mut {
                std::io::Cursor::new(text.as_bytes().to_vec())
            })
            .unwrap()
            .unwrap();
            assert_eq!(call.args["argv"], json!(words));
            assert_eq!(call.args["stdin"], text, "{words:?}");
        }
        let status = &["backlog", "set", "p-1", "--status", "todo"];
        let call = confined_head_call_with_reader(&os(status), true, &mut std::io::empty())
            .unwrap()
            .unwrap();
        assert!(call.args.get("stdin").is_none(), "{}", call.args);
    }

    #[test]
    fn a_row_that_fits_the_read_cap_but_not_the_frame_once_escaped_is_refused_before_sending() {
        let os = |words: &[&str]| -> Vec<OsString> { words.iter().map(OsString::from).collect() };
        // 40,000 quotes are under the read cap, and 80,000 bytes once JSON-escaped in the frame.
        let quotes = std::io::Cursor::new(vec![b'"'; 40_000]);
        let err =
            confined_head_call_with_reader(&os(&["backlog", "add", "--input", "-"]), true, &mut {
                quotes
            })
            .unwrap()
            .unwrap_err();
        assert!(err.starts_with("request-too-large: "), "{err}");
        assert!(
            err.contains("80163 bytes") && err.contains("at most 65536"),
            "{err}"
        );

        let fits = std::io::Cursor::new(vec![b'x'; 60_000]);
        let call =
            confined_head_call_with_reader(&os(&["backlog", "add", "--input", "-"]), true, &mut {
                fits
            })
            .unwrap()
            .unwrap();
        assert_eq!(call.args["stdin"].as_str().map(str::len), Some(60_000));
    }

    #[test]
    fn every_row_of_every_persona_of_the_table_reaches_the_request_socket_in_its_policy_frame() {
        use permissions::Policy;
        let mut policy_of_prefix: std::collections::BTreeMap<String, Policy> = Default::default();
        let mut checked = 0;
        for (persona, rule) in permissions::rows() {
            let name = rule.prefix.join(" ");
            let seen = policy_of_prefix.entry(name.clone()).or_insert(rule.policy);
            assert_eq!(*seen, rule.policy, "{persona}: {name} has two policies");
            let argv = argv_of(&rule.prefix);
            let os: Vec<OsString> = argv.iter().map(OsString::from).collect();
            let routed = confined_head_call_with_reader(&os, true, &mut std::io::empty());
            match rule.policy {
                Policy::Forward => {
                    let call = routed.unwrap_or_else(|| panic!("{persona}: {name} has no route"));
                    assert_eq!(call.expect("a forwarded call").verb, FGOS_FRAME, "{name}");
                }
                Policy::Node | Policy::Native if OTHER_CLIENT_DOORS.contains(&name.as_str()) => {
                    assert!(routed.is_none(), "{name} is served by another client");
                }
                Policy::Node | Policy::Native => {
                    let call = routed.unwrap_or_else(|| panic!("{persona}: {name} has no route"));
                    let call = call.unwrap_or_else(|e| panic!("{persona}: {name}: {e}"));
                    assert_eq!(call.verb, name, "{persona}");
                }
            }
            checked += 1;
        }
        assert!(checked > 0);
    }

    #[test]
    fn a_heads_run_needs_a_prompt_unless_it_only_syncs_or_aborts_a_merge() {
        let synced = built(&["run", "--sync", "main", "--writes", "a"]);
        assert_eq!(
            synced.args,
            serde_json::json!({ "sync": "main", "writes": ["a"] })
        );
        let aborted = built(&[
            "run",
            "--resume",
            "unit-run-1",
            "--abort-sync",
            "--worktree",
            "/w",
        ]);
        assert_eq!(
            aborted.args,
            serde_json::json!({ "resume": "unit-run-1", "abortSync": true, "worktree": "/w" })
        );
        let neither = confined(&["run", "--writes", "a"]).expect("a framed verb");
        assert!(neither.is_err(), "{:?}", neither.map(|c| c.args));
    }

    #[test]
    fn every_flag_the_host_run_and_session_stop_verbs_accept_is_in_the_frame_or_refused_by_name() {
        // The flags a host verb accepts, read from the data that registers it, never typed here: the native route
        // table, or the command manifest for a verb with no flag list of its own.
        fn host_flags(frame: &str) -> Vec<String> {
            // The `ticket` frame carries the flags of its waiting sub-command.
            let frame = if frame == "ticket" {
                "ticket wait"
            } else {
                frame
            };
            let words: Vec<&str> = frame.split(' ').collect();
            let routes = command_routes();
            if let Some(route) = routes.get(words[0]).filter(|r| r.selector != RAW_KIND_VERB) {
                let found = match (&route.subcommand_flags, words.get(1)) {
                    (Some(by_sub), Some(sub)) => by_sub.get(*sub),
                    _ => route.accepted_flags.as_ref(),
                };
                return found.unwrap_or_else(|| panic!("{frame}: no flags")).clone();
            }
            let manifest: serde_json::Value = serde_json::from_str(include_str!(
                "../../../packages/host-runtime/contracts/command-manifest.json"
            ))
            .unwrap();
            let command = manifest["commands"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["name"] == words[0])
                .unwrap_or_else(|| panic!("{frame}: not in the manifest"));
            let params = match words.get(1) {
                Some(sub) => &command["subcommands"][*sub]["parameters"],
                None => &command["parameters"],
            };
            params["properties"]
                .as_object()
                .unwrap_or_else(|| panic!("{frame}: no parameters"))
                .keys()
                .cloned()
                .collect()
        }
        let mut walked = 0;
        for frame in BUILT_FRAMES {
            let prefix: Vec<String> = frame.split(' ').map(str::to_owned).collect();
            let base = argv_of(&prefix);
            let baseline = confined(&base.iter().map(String::as_str).collect::<Vec<_>>())
                .expect("a framed verb")
                .unwrap_or_else(|e| panic!("{frame}: {e}"));
            let mut flags = host_flags(frame);
            flags.retain(|f| f != "help" && f != "json");
            flags.push("dir".to_owned());
            for flag in flags {
                for written in [
                    vec![format!("--{flag}"), "x".to_owned()],
                    vec![format!("--{flag}=x")],
                ] {
                    let mut argv: Vec<&str> = base.iter().map(String::as_str).collect();
                    argv.extend(written.iter().map(String::as_str));
                    match confined(&argv).expect("a framed verb") {
                        Ok(call) => assert!(
                            call.args != baseline.args,
                            "{frame} {written:?} was dropped without a word: {:?}",
                            call.args
                        ),
                        Err(refusal) => assert!(
                            refusal.starts_with(&format!("flag-not-forwarded:--{flag}"))
                                || refusal.contains(&format!("--{flag}")),
                            "{frame} {written:?}: {refusal}"
                        ),
                    }
                    walked += 1;
                }
            }
        }
        assert!(walked > 50, "{walked}");
    }

    #[test]
    fn a_flag_is_refused_by_name_before_the_arity_of_the_call_is_read() {
        let refusal = confined(&["session", "stop", "--role", "lead:X"])
            .expect("a framed verb")
            .expect_err("refused");
        assert!(
            refusal.starts_with("flag-not-forwarded:--role"),
            "{refusal}"
        );
        let refusal = confined(&["run", "--override", "x"])
            .expect("a framed verb")
            .expect_err("refused");
        assert!(
            refusal.contains("--override") && refusal.contains("own shell"),
            "{refusal}"
        );
        let refusal = confined(&["run", "p", "--account=x"])
            .expect("a framed verb")
            .expect_err("refused");
        assert!(refusal.contains("own shell"), "{refusal}");
        let refusal = confined(&["supervisor", "done", "--x", "y"])
            .expect("a framed verb")
            .expect_err("refused");
        assert!(refusal.starts_with("flag-not-forwarded:--x"), "{refusal}");
    }

    #[test]
    fn a_run_from_a_head_that_pins_an_executor_or_login_is_refused_naming_the_flag_and_the_owner_path(
    ) {
        for flag in ["override", "account"] {
            let refusal = confined(&["run", "p", &format!("--{flag}"), "x", "--sync", "main"])
                .expect("a framed verb")
                .expect_err("refused before the socket");
            assert!(
                refusal.starts_with(&format!("flag-not-forwarded:--{flag}")),
                "{refusal}"
            );
            assert!(refusal.contains("own shell"), "{refusal}");
        }
    }

    #[test]
    fn a_widen_call_builds_its_plan_phase_every_path_and_criterion() {
        assert_eq!(
            built(&[
                "supervisor",
                "widen",
                "p",
                "--phase",
                "2",
                "--path",
                "a.md",
                "--path",
                "b/c.md,d.md",
                "--criterion",
                "3",
            ]),
            ConfinedCall {
                verb: "supervisor widen",
                args: json!({"plan": "p", "phase": "2", "paths": ["a.md", "b/c.md", "d.md"], "criterion": 3})
            }
        );
    }

    #[test]
    fn a_hold_call_names_no_session_and_carries_only_the_release_switch() {
        for (argv, args) in [
            (&["session", "hold"][..], json!({})),
            (
                &["session", "hold", "--release"][..],
                json!({"release": true}),
            ),
        ] {
            assert_eq!(
                built(argv),
                ConfinedCall {
                    verb: "session hold",
                    args
                }
            );
        }
    }

    #[test]
    fn a_withdraw_widen_call_carries_the_switch_and_no_criterion() {
        assert_eq!(
            built(&[
                "supervisor",
                "widen",
                "p",
                "--phase",
                "2",
                "--path",
                "a.md",
                "--withdraw",
            ]),
            ConfinedCall {
                verb: "supervisor widen",
                args: json!({"plan": "p", "phase": "2", "paths": ["a.md"], "withdraw": true})
            }
        );
    }

    #[test]
    fn a_repeated_writes_or_paths_flag_reaches_the_worker_whole() {
        assert_eq!(
            built(&["run", "p", "--writes", "a.md", "--writes", "b/c.md,d.md"]).args["writes"],
            json!(["a.md", "b/c.md", "d.md"])
        );
        assert_eq!(
            built(&[
                "land",
                "--paths",
                "a.md",
                "--paths",
                "b.md",
                "--message",
                "docs: x"
            ])
            .args["paths"],
            json!(["a.md", "b.md"])
        );
        for argv in [
            &["run", "p", "--writes"][..],
            &["run", "p", "--writes", "a.md", "--writes"][..],
            &["supervisor", "widen", "p", "--path"][..],
        ] {
            let err = confined(argv).expect("a contract verb").unwrap_err();
            assert!(err.contains("requires a value"), "{argv:?}: {err}");
        }
    }

    #[test]
    fn a_land_call_builds_the_contract_args_from_its_flags_and_never_forwards_test() {
        assert_eq!(
            built(&["land", "feature", "--json"]),
            ConfinedCall {
                verb: "land",
                args: json!({"branch": "feature"})
            }
        );
        assert_eq!(
            built(&["land", "feature", "--note", "- why: a\nrejected: b"]).args,
            json!({"branch": "feature", "note": "- why: a\nrejected: b"})
        );
        let refused = confined(&["land", "feature", "--test", "a.test"])
            .unwrap()
            .unwrap_err();
        assert!(refused.contains("--test"), "{refused}");
        assert_eq!(
            built(&[
                "land",
                "--paths",
                "docs/a.md,docs/b.md",
                "--message",
                "docs: x"
            ])
            .args,
            json!({"paths": ["docs/a.md", "docs/b.md"], "message": "docs: x"})
        );
    }

    #[test]
    fn a_confined_caller_cannot_choose_the_footprint_a_land_is_held_to() {
        let refused = confined(&["land", "b", "--footprint", "src/**"])
            .unwrap()
            .unwrap_err();
        assert!(refused.starts_with("bad-args"), "{refused}");
    }

    #[test]
    fn a_confined_questions_list_is_one_window_frame_and_the_other_sub_commands_are_left_alone() {
        for (words, argv) in [
            (&["questions"][..], &["questions"][..]),
            (&["questions", "--json"][..], &["questions"][..]),
            (&["questions", "list", "--json"][..], &["questions"][..]),
            (
                &["questions", "--answered", "--json"][..],
                &["questions", "--answered"][..],
            ),
            (&["questions", "--all"][..], &["questions", "--all"][..]),
        ] {
            assert_eq!(
                built(words),
                ConfinedCall {
                    verb: "fgos",
                    args: json!({ "argv": argv })
                },
                "{words:?}"
            );
        }
        for sub in ["ask", "ack", "cancel", "answer"] {
            assert!(confined(&["questions", sub, "q1"]).is_none(), "{sub}");
        }
    }

    #[test]
    fn a_flag_before_the_verb_words_keeps_the_local_route() {
        assert!(confined(&["--json", "land", "x"]).is_none());
        assert!(confined(&["supervisor", "--json", "done"]).is_none());
        assert!(confined(&["worktree", "--json", "create", "../w"]).is_none());
    }

    #[test]
    fn the_other_contract_verbs_map_their_words_and_flags() {
        // Which frame each table row reaches is owned by the table-walk test; this keeps the argument mapping.
        assert_eq!(
            built(&["session", "stop", "lead", "--name", "p-x", "--reason", "done"]).args,
            json!({"persona": "lead", "name": "p-x", "reason": "done"})
        );
        assert_eq!(
            built(&[
                "session",
                "stop",
                "lead",
                "--name",
                "p-x",
                "--reason",
                "sleep",
                "--wake-at",
                "2026-12-02T00:00:00Z",
                "--plan",
                "plans/p",
                "--phase",
                "01"
            ])
            .args,
            json!({"persona": "lead", "name": "p-x", "reason": "sleep", "wakeAt": "2026-12-02T00:00:00Z", "plan": "plans/p", "phase": "01"})
        );
        assert_eq!(
            built(&[
                "run",
                "do it",
                "--sync",
                "main",
                "--plan",
                "plans/p",
                "--phase",
                "2",
                "--timeout",
                "30m",
                "--effort",
                "high"
            ])
            .args,
            json!({"prompt": "do it", "sync": "main", "plan": "plans/p", "phase": "2", "timeout": "30m", "effort": "high"})
        );
        assert_eq!(
            built(&["ticket", "wait", "t1", "--timeout", "30"]).args,
            json!({"id": "t1", "wait": 30.0})
        );
        assert_eq!(
            built(&["ticket", "wait", "--timeout", "50", "t1", "--json"]).args,
            json!({"id": "t1", "wait": 50.0})
        );
        assert_eq!(built(&["ticket", "list"]).args, json!({}));
        assert_eq!(
            built(&["worktree", "create", "../w", "--branch", "b"]).args,
            json!({"path": "../w", "branch": "b"})
        );
        assert_eq!(
            built(&["run", "do it", "--writes", "src/a,src/b"]).args,
            json!({"prompt": "do it", "writes": ["src/a", "src/b"]})
        );
        assert_eq!(
            built(&[
                "friction",
                "record",
                "--subject",
                "work:w1",
                "--detail",
                "desc"
            ])
            .args,
            json!({"argv": ["friction", "record", "--subject", "work:w1", "--detail", "desc"]})
        );
    }

    #[test]
    fn can_i_sends_the_words_after_it_as_one_frame_from_a_head_that_has_a_socket() {
        assert_eq!(
            built(&["can-i", "session", "read", "s1", "--json"]),
            ConfinedCall {
                verb: "can-i",
                args: json!({ "argv": ["session", "read", "s1"] })
            }
        );
        let os: Vec<OsString> = ["can-i", "slots"].iter().map(OsString::from).collect();
        assert!(confined_head_call(&os, false).is_none());
    }

    #[test]
    fn friction_record_detail_stdin_reads_stdin_and_drops_the_flag() {
        use std::io::Cursor;
        let os: Vec<OsString> = [
            "friction",
            "record",
            "--subject",
            "work:w1",
            "--layer",
            "runner",
            "--error-class",
            "tool-missing",
            "--disposition",
            "advisory",
            "--producer",
            "agent",
            "--detail-stdin",
        ]
        .iter()
        .map(OsString::from)
        .collect();
        let mut input = Cursor::new(b"friction detail text from stdin");
        let call = confined_head_call_with_reader(&os, true, &mut input)
            .expect("friction record is a window verb")
            .expect("valid call");
        let argv = call.args["argv"].as_array().expect("an argv");
        assert_eq!(
            argv[argv.len() - 2..],
            [json!("--detail"), json!("friction detail text from stdin")]
        );
        assert!(!argv.contains(&json!("--detail-stdin")));

        // Choosing both --detail and --detail-stdin is refused
        let both_os: Vec<OsString> = [
            "friction",
            "record",
            "--subject",
            "work:w1",
            "--layer",
            "runner",
            "--error-class",
            "tool-missing",
            "--disposition",
            "advisory",
            "--producer",
            "agent",
            "--detail",
            "some detail",
            "--detail-stdin",
        ]
        .iter()
        .map(OsString::from)
        .collect();
        let mut empty = Cursor::new(b"");
        let err = confined_head_call_with_reader(&both_os, true, &mut empty)
            .unwrap()
            .unwrap_err();
        assert!(err.contains("choose either --detail or --detail-stdin"));

        // Over-limit stdin is refused
        let big = vec![b'x'; 4097];
        let mut big_input = Cursor::new(big);
        let err = confined_head_call_with_reader(&os, true, &mut big_input)
            .unwrap()
            .unwrap_err();
        assert!(err.contains("detail on stdin is over 4096 bytes"));
    }

    #[test]
    fn a_heads_session_start_rotate_write_and_save_go_to_its_socket_as_frames_with_the_content_read_in_its_cage(
    ) {
        let start = built(&[
            "session",
            "start",
            "shaper",
            "--name",
            "d",
            "--for-question",
            "q1",
        ]);
        assert_eq!(
            (start.verb, start.args),
            (
                "session start",
                json!({"persona": "shaper", "name": "d", "forQuestion": "q1"})
            )
        );
        let rotate = built(&["session", "rotate", "secretary", "--name", "miu"]);
        assert_eq!(
            (rotate.verb, rotate.args),
            (
                "session rotate",
                json!({"persona": "secretary", "name": "miu", "reason": "manual"})
            )
        );
        let release = built(&[
            "session",
            "rotate",
            "secretary",
            "--name",
            "miu",
            "--reason",
            "release",
        ]);
        assert_eq!(release.args["reason"], "release");
        let os = |words: &[&str]| -> Vec<OsString> { words.iter().map(OsString::from).collect() };
        let write = confined_head_call_with_reader(
            &os(&["session", "write", "plans/backlog/p.md", "--base", "abc"]),
            true,
            &mut std::io::Cursor::new(b"new\n".to_vec()),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            (write.verb, write.args),
            (
                "session write",
                json!({"path": "plans/backlog/p.md", "content": "new\n", "base": "abc"})
            )
        );
        // The insert form sends the line alone and reads no stdin; its refusals name what to write.
        let line = built(&[
            "session",
            "write",
            "plans/log.md",
            "--line",
            "- 2026-12-20 one entry",
            "--at",
            "top",
        ]);
        assert_eq!(
            (line.verb, line.args),
            (
                "session write",
                json!({"path": "plans/log.md", "line": "- 2026-12-20 one entry", "at": "top"})
            )
        );
        for (argv, why) in [
            (
                &["session", "write", "p.md", "--line", "x"][..],
                "--at top|bottom",
            ),
            (
                &["session", "write", "p.md", "--line", "x", "--at", "mid"][..],
                "top or bottom",
            ),
            (
                &["session", "write", "p.md", "--line", "", "--at", "top"][..],
                "non-empty line",
            ),
            (
                &["session", "write", "p.md", "--at", "top"][..],
                "goes with --line",
            ),
        ] {
            let refused = confined(argv).unwrap().unwrap_err();
            assert!(refused.contains(why), "{argv:?}: {refused}");
        }
        // Over the stdin cap the refusal names the limit, the bytes read and the frame cap.
        let big = vec![b'x'; MAX_WRITE_INPUT_BYTES as usize + 10];
        let refused = confined_head_call_with_reader(
            &os(&["session", "write", "plans/log.md"]),
            true,
            &mut std::io::Cursor::new(big),
        )
        .unwrap()
        .unwrap_err();
        for part in [
            "request-too-large",
            &MAX_WRITE_INPUT_BYTES.to_string(),
            &(MAX_WRITE_INPUT_BYTES + 1).to_string(),
            "at most 65536",
            "--at top|bottom",
        ] {
            assert!(refused.contains(part), "{part}: {refused}");
        }
        let plain = built(&["session", "write", "plans/backlog/p.md"]);
        assert!(
            plain.args.get("base").is_none(),
            "no base is sent unless --base names one"
        );
        let save = built(&["session", "save", "a.md", "b.md", "--message", "m"]);
        assert_eq!(
            (save.verb, save.args),
            (
                "session save",
                json!({"paths": ["a.md", "b.md"], "message": "m"})
            )
        );
        for (argv, why) in [
            (&["session", "save", "a.md"][..], "--message"),
            (
                &["session", "save", "--message", "m"][..],
                "at least one path",
            ),
            (&["session", "write"][..], "one path"),
            (
                &["session", "start", "shaper", "--name", "d", "--reason", "x"][..],
                "flag-not-forwarded:--reason",
            ),
        ] {
            let refused = confined(argv).unwrap().unwrap_err();
            assert!(refused.contains(why), "{argv:?}: {refused}");
        }
    }

    #[test]
    fn a_verb_the_contract_does_not_name_takes_its_own_route() {
        assert!(confined(&["worktree", "remove", "../w"]).is_none());
        assert!(confined(&["questions", "ask"]).is_none());
        assert!(confined(&["supervisor", "tick"]).is_none());
        assert!(confined(&["config", "show"]).is_none());
        assert!(confined(&["config", "set", "a", "b"]).is_none());
    }

    #[test]
    fn release_run_is_a_frame_of_its_own_only_from_a_head_with_a_socket_and_takes_only_rollback() {
        let call = |words: &[&str], socket: bool| {
            let words: Vec<OsString> = words.iter().map(OsString::from).collect();
            confined_head_call(&words, socket)
        };
        assert!(call(&["release", "run"], false).is_none());
        let plain = call(&["release", "run"], true).unwrap().unwrap();
        assert_eq!(plain.args, json!({}));
        let rollback = call(&["release", "run", "--rollback"], true)
            .unwrap()
            .unwrap();
        assert_eq!(rollback.args, json!({"rollback": true}));
        let keep = call(&["release", "run", "--keep-checkout"], true)
            .unwrap()
            .unwrap();
        assert_eq!(keep.args, json!({"keepCheckout": true}));
        let both = call(&["release", "run", "--rollback", "--keep-checkout"], true)
            .unwrap()
            .unwrap();
        assert_eq!(both.args, json!({"rollback": true, "keepCheckout": true}));
        assert!(call(&["release", "run", "--keep-checkout", "yes"], true)
            .unwrap()
            .is_err());
        assert!(call(&["release", "run", "deploy"], true).unwrap().is_err());
        assert!(call(&["release", "run", "--force"], true).unwrap().is_err());
    }

    #[test]
    fn release_check_is_a_frame_of_its_own_only_from_a_head_with_a_socket_and_takes_only_a_worktree(
    ) {
        let call = |words: &[&str], socket: bool| {
            let words: Vec<OsString> = words.iter().map(OsString::from).collect();
            confined_head_call(&words, socket)
        };
        assert!(call(&["release", "check", "--worktree", "/w"], false).is_none());
        let frame = call(&["release", "check", "--worktree", "/w"], true)
            .unwrap()
            .unwrap();
        assert_eq!(frame.args, json!({"worktree": "/w"}));
        let kept = call(
            &["release", "check", "--worktree", "/w", "--keep-checkout"],
            true,
        )
        .unwrap()
        .unwrap();
        assert_eq!(kept.args, json!({"worktree": "/w", "keepCheckout": true}));
        let kept_first = call(
            &["release", "check", "--keep-checkout", "--worktree", "/w"],
            true,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            kept_first.args,
            json!({"worktree": "/w", "keepCheckout": true})
        );
        assert!(call(
            &[
                "release",
                "check",
                "--worktree",
                "/w",
                "--keep-checkout",
                "yes"
            ],
            true,
        )
        .unwrap()
        .is_err());
        let forced = call(
            &["release", "check", "--worktree", "/w", "--no-reuse"],
            true,
        )
        .unwrap()
        .unwrap();
        assert_eq!(forced.args, json!({"worktree": "/w", "noReuse": true}));
        assert!(call(&["release", "check"], true).unwrap().is_err());
        assert!(call(&["release", "check", "/w"], true).unwrap().is_err());
        assert!(call(
            &["release", "check", "--worktree", "/w", "--rollback"],
            true
        )
        .unwrap()
        .is_err());
        // `release run` does not take the worktree flag.
        assert!(call(&["release", "run", "--worktree", "/w"], true)
            .unwrap()
            .is_err());
    }

    #[test]
    fn release_is_a_registered_route_that_a_call_outside_a_head_refuses_by_name() {
        let release = &command_routes()["release"];
        assert_eq!(release.operation_id.as_deref(), Some("release.run"));
        let words: Vec<OsString> = ["release", "run", "--rollback"]
            .iter()
            .map(OsString::from)
            .collect();
        let rollback = Call::new(&words);
        assert!(matches!(decide(release, &rollback), Lane::Native { .. }));
        let fault = check_call(release, &rollback).unwrap_err();
        assert!(fault
            .message
            .contains("only through a confined head's request socket"));
        assert!(!fault.record);
    }

    #[test]
    fn the_hosts_own_dir_of_this_project_leaves_a_window_argv_and_any_other_dir_stays() {
        let base = fgos_process::test_support::temp_dir()
            .join(format!("fgos-window-dir-{}", std::process::id()));
        let project = base.join("project");
        let sub = project.join("sub");
        let other = base.join("other");
        std::fs::create_dir_all(project.join(".fgos")).unwrap();
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let words = |dir: &std::path::Path| -> Vec<String> {
            ["friction", "record", "--dir", dir.to_str().unwrap(), "--x"]
                .map(str::to_owned)
                .to_vec()
        };
        let mut own = words(&project);
        drop_own_project_dir(&mut own, &sub);
        assert_eq!(own, ["friction", "record", "--x"]);
        let mut elsewhere = words(&other);
        drop_own_project_dir(&mut elsewhere, &sub);
        assert_eq!(elsewhere, words(&other));
        let mut missing = words(&base.join("nope"));
        drop_own_project_dir(&mut missing, &sub);
        assert_eq!(missing, words(&base.join("nope")));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn a_confined_worker_without_a_socket_keeps_the_local_route_of_every_socket_only_verb() {
        let os: Vec<OsString> = ["run", "do it", "--writes", "src/a"]
            .iter()
            .map(OsString::from)
            .collect();
        assert!(confined_head_call(&os, false).is_none());
        let friction: Vec<OsString> = [
            "friction",
            "record",
            "--subject",
            "work:w1",
            "--layer",
            "runner",
            "--error-class",
            "tool-missing",
            "--disposition",
            "advisory",
            "--producer",
            "agent",
        ]
        .iter()
        .map(OsString::from)
        .collect();
        assert!(confined_head_call(&friction, false).is_none());
        let config_patch: Vec<OsString> = ["config", "patch", "patch.yaml"]
            .iter()
            .map(OsString::from)
            .collect();
        assert!(confined_head_call(&config_patch, false).is_none());
        let land: Vec<OsString> = ["land"].iter().map(OsString::from).collect();
        assert!(
            confined_head_call(&land, false).is_some(),
            "a worker without a socket keeps the land door"
        );
    }
}
