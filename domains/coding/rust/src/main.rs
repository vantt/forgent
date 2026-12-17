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
use std::ffi::OsString;
use std::io::{IsTerminal, Read, Write};
use std::path::PathBuf;

/// The longest stdin payload read (the host's own bound).
const STDIN_MAX_BYTES: usize = 1024 * 1024;

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    std::process::exit(run(&args));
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
    match verb::run(&request) {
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
    let mut buf = Vec::new();
    let _ = std::io::stdin()
        .take(STDIN_MAX_BYTES as u64 + 1)
        .read_to_end(&mut buf);
    if buf.len() > STDIN_MAX_BYTES {
        return Err("error: stdin payload exceeds 1 MiB limit [stdin-overflow]".to_owned());
    }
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
