//! `fgos-coding <verb> [<sub>] ...`: the coding pack's binary, run by the host's pack lane for `fgos coding ...` with
//! the argv after `coding`, the project as `--dir` and the host's binary as `FGOS_HOST_BIN`. `authority` is read
//! here; `test` and `verify` in [`cli::run_pack_verb`].
//!
//! What it prints is what the host printed when the verb was native: a `check`'s own text, or the `fgos.v1`
//! envelope of the answer; a failure of the call is `fgos: error: invocation failed: <detail>` with exit 1, and a
//! call that cannot be projected `fgos: error: <detail>` with the host's `unexpected` exit. A call the manifest does
//! not declare is refused with the host's `validation` exit.

use fgos_coding::authority::verb;
use fgos_coding::cli;
use fgos_git::invocation_root::{resolve_invocation_root, Refusal, RootPolicy, RootRequest};
use fgos_host_runtime::cli_args::Call;
use fgos_host_runtime::envelope::wrap_envelope;
use fgos_host_runtime::exit_codes;
use fgos_store_core::{declaration::Declarations, error::Error, ports::ledger::Ledger};
use fgos_store_open::{open_failure, split_ledger, Setup};
use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    std::process::exit(run(&args));
}

/// The declarations and rule of the ledgers this program reads and writes: the score's.
fn setup() -> Result<Setup, Error> {
    let mut declarations = Declarations::new();
    declarations.add_document(include_str!(
        "../../../../packages/component-authority/contracts/event-streams.v1.json"
    ))?;
    Ok(Setup {
        declarations,
        rules: fgos_coding::authority::score_rules()?,
        // Where the machine's bus says it takes items, as the host's own open does.
        link: fgos_process::facts::account_home().map(|home| {
            fgos_fgosd::files::Machine::of_home(&home)
                .lock_root()
                .join("message-bus-open.lock")
        }),
        ..Setup::default()
    })
}

/// Whether components write ledgers of their own (`store.splitLedgers`). Off until every machine that shares the
/// store reads them, so a config that cannot be read keeps the ledger older releases read.
fn moved(dir: &Path) -> bool {
    fgos_config::provider::effective_value(dir, "store.splitLedgers")
        .ok()
        .flatten()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

fn score_ledger(root: &Path) -> Result<Box<dyn Ledger>, String> {
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    split_ledger(
        root,
        None,
        setup,
        "project",
        "project:authority",
        &writer,
        moved(root),
    )
    .map_err(|e| open_failure(e).to_string())?
    .map(|ledger| Box::new(ledger) as Box<dyn Ledger>)
    .ok_or_else(|| format!("{} is not in a repository: no store", root.display()))
}

fn run(args: &[OsString]) -> i32 {
    let manifest = cli::manifest();
    if let Some(message) = cli::refusal(&manifest, args) {
        eprintln!("fgos: {message}");
        return exit_codes::validation();
    }
    if args[0] != "authority" {
        return cli::run_pack_verb(args, project_root(args));
    }
    let stdin = match reads_stdin(args).then(read_stdin).transpose() {
        Ok(stdin) => stdin.flatten(),
        Err(message) => {
            eprintln!("fgos: {message}");
            return exit_codes::validation();
        }
    };
    let request = match verb::project_authority_request(args, project_root(args), stdin) {
        Ok(request) => request,
        Err(message) => {
            eprintln!("fgos: error: {message}");
            return exit_codes::unexpected();
        }
    };
    match verb::run(&request, &score_ledger) {
        Ok(answer) => {
            let printed = match &answer.text {
                Some(text) => Ok(text.clone()),
                None => wrap_envelope(&answer.data, None),
            };
            match printed {
                Ok(text) => {
                    // A closed pipe is the reader's choice, not a failure.
                    let mut stdout = std::io::stdout().lock();
                    let _ = stdout.write_all(text.as_bytes());
                    let _ = stdout.flush();
                    answer.exit
                }
                Err(error) => {
                    eprintln!("fgos: error: {error}");
                    1
                }
            }
        }
        Err(message) => {
            eprintln!("fgos: error: invocation failed: {message}");
            1
        }
    }
}

/// Whether the call carries a payload on stdin: `authority check --plan`, unless `--input <file>` names a file.
fn reads_stdin(args: &[OsString]) -> bool {
    use fgos_host_runtime::cli_args::{FlagScalar, FlagValue};
    let call = Call::new(args);
    call.sub_word() == Some("check")
        && call.parsed().flag("plan").is_some()
        && match call.parsed().flag("input") {
            None => true,
            Some(flag) => flag == &FlagValue::One(FlagScalar::Str("-".to_owned())),
        }
}

/// The stdin payload, read to its end when stdin is not a terminal; `None` when it is empty or a terminal.
fn read_stdin() -> Result<Option<Vec<u8>>, String> {
    if std::io::stdin().is_terminal() {
        return Ok(None);
    }
    let buf = cli::read_stdin_bounded().map_err(|why| format!("error: {why}"))?;
    Ok((!buf.is_empty()).then_some(buf))
}

/// The project the call acts on, as the host's doors resolve a reader's: the root `--dir` names, else the nearest
/// project above the working directory, else the door's own refusal.
fn project_root(args: &[OsString]) -> Result<PathBuf, String> {
    let call = Call::new(args);
    let dir = call.named_dir();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let root = resolve_invocation_root(&RootRequest {
        cwd: &cwd,
        dir: dir.as_deref(),
        policy: RootPolicy::CallerTree,
        home: None,
    })
    .map_err(|refusal| refusal.message)?;
    if dir.is_some() || root.found {
        Ok(root.root)
    } else {
        Err(Refusal::no_project_here(&cwd).message)
    }
}
