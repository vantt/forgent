//! The `fgosd` binary: `guard` (what the OS entry starts) keeps one `run` worker alive, the worker sends each
//! project's pulse through a short `pulse` process (`docs/platform/fgosd/spec.md`). No configuration and no
//! network; everything a person or a door changes is a file ([`fgos_fgosd::files`]).

// On Windows a console program started by the log-on task shows a window for as long as it runs. A GUI-subsystem
// program has none, and still writes to an output that was redirected to it.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod guard;
mod image;
mod keeper;
mod pulse;
mod worker;

use std::path::PathBuf;
use std::process::ExitCode;

use fgos_fgosd::files::Machine;

const USAGE: &str =
    "usage: fgosd guard|run [--home <dir>] | pulse <entry> [--home <dir>] | --version --json";

/// Another process holds the lock this role needs.
const EXIT_LOCK_HELD: u8 = 90;
/// The command line was not understood, or the account has no home directory.
const EXIT_USAGE: u8 = 2;

/// What every role needs: the machine's files and the account home that names them.
struct Context {
    home: PathBuf,
    machine: Machine,
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // The account's own home unless the caller names another: one account has one `fgosd` whatever `HOME` says.
    let home = match args.iter().position(|arg| arg == "--home") {
        Some(at) if at + 1 < args.len() => {
            let home = PathBuf::from(args.remove(at + 1));
            args.remove(at);
            Some(home).filter(|home| home.is_absolute())
        }
        Some(_) => None,
        None => fgos_process::facts::account_home(),
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if words == ["--version", "--json"] {
        println!(
            "{}",
            serde_json::json!({ "name": "fgosd", "version": env!("CARGO_PKG_VERSION") })
        );
        return ExitCode::SUCCESS;
    }
    let Some(home) = home else {
        eprintln!("{USAGE}");
        return ExitCode::from(EXIT_USAGE);
    };
    let context = Context {
        machine: Machine::of_home(&home),
        home,
    };
    ExitCode::from(match words[..] {
        ["guard"] => guard::guard(&context),
        ["run"] => worker::run(&context),
        ["pulse", stem] => pulse::pulse(&context, stem),
        _ => {
            eprintln!("{USAGE}");
            EXIT_USAGE
        }
    })
}
