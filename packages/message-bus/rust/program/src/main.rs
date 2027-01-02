//! `fgos-message-bus run | --version --json`. Only this file asks for the account's home and state root; everything
//! below takes them as arguments.

use fgos_message_bus_program::{run, Args};
use std::process::ExitCode;

const USAGE: &str = "usage: fgos-message-bus run | --version --json";
/// The command line was not understood, or the account has no home directory.
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["--version", "--json"] => {
            println!(
                "{}",
                serde_json::json!({ "name": "fgos-message-bus", "version": env!("CARGO_PKG_VERSION") })
            );
            ExitCode::SUCCESS
        }
        ["run"] => match fgos_process::facts::account_home() {
            Some(home) => ExitCode::from(run(Args {
                home,
                state_root: fgos_holder_lock::state_root::state_root().0,
                publish: None,
            })),
            None => {
                eprintln!("fgos-message-bus: the account has no home directory");
                ExitCode::from(EXIT_USAGE)
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}
