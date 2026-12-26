//! The names the head request socket and its tickets share, kept apart from the Unix-only socket module so every
//! platform spells them one way.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The one Cargo target every release check builds into, under the main checkout next to the land door's target.
/// Release checks run one at a time (`release.gate.ceiling` 1) and nothing else writes here, so a check's doc-tests
/// never see a crate's rlib rewritten by another build.
pub const RELEASE_CARGO_TARGET: &str = ".fgos/runtime/release/cargo-target";
/// The verb the questions hook of a confined head forwards the owner's click with.
pub const CLICK_VERB: &str = "questions click";
/// The longest request id the socket accepts.
pub const MAX_ID_LEN: usize = 64;
/// The variable the host verb is run with to learn the head's own cwd, where the head's release tickets live (the
/// host runs in the shared project root, which is not that cwd for a head in a linked worktree).
pub const HEAD_CWD_ENV: &str = "FGOS_HEAD_CWD";
/// The variable the host verb is run with to learn which head asked (`head:<persona>-<name>`), so a verb reads only
/// that head's own ticket folder.
pub const HEAD_ROLE_ENV: &str = "FGOS_HEAD_ROLE";
/// The variable a ticket runner (`fgos internal head-ticket`, `head_ticket.rs`) gives the host verb it runs:
/// `<head folder>/<ticket id>`, so a refused land is recorded against its own ticket and the head that asked.
pub const HEAD_TICKET_ENV: &str = "FGOS_HEAD_TICKET";
/// The variable a ticket runner gives the host verb for its sidecar progress file (`<ticket dir>/<id>.progress`),
/// replaced atomically by the running verb through `ticket_progress::record`.
pub const HEAD_TICKET_PROGRESS_ENV: &str = "FGOS_HEAD_TICKET_PROGRESS";

/// What the retired route name `internal head-request` answers: a head whose supervisor still speaks the old
/// route name is running an older release than this host, so it is refused `head-restart-required` (never served:
/// a second live route would outlive the rename). `args` are the route's own (`--protocol 1 --run-dir <dir>`); the
/// detail names the head's release (from the run dir's envelope) and the active one. Returns the exit code
/// (`EXIT_VERSION_MISMATCH`) and the one answer line.
pub fn restart_required(args: &[String]) -> (i32, Value) {
    let envelope = args
        .iter()
        .position(|a| a == "--run-dir")
        .and_then(|at| args.get(at + 1))
        .and_then(|dir| crate::envelope::read_verified(&Path::new(dir).join("envelope.json")).ok());
    let release = |at: Option<String>| at.unwrap_or_else(|| "unknown".to_owned());
    let (head, active) = envelope
        .as_ref()
        .map(|envelope| {
            let root = envelope["session"]["projectRoot"]
                .as_str()
                .or_else(|| envelope["cwd"].as_str())
                .map(PathBuf::from)
                .unwrap_or_default();
            (
                envelope["hostBin"]
                    .as_str()
                    .and_then(crate::envelope::release_of_host_bin),
                crate::envelope::active_release(&root),
            )
        })
        .unwrap_or_default();
    let message = format!(
        "this head started on release {} and the active release is {}: the route head-request was replaced by head-relay; restart the head (the supervisor rotates it with session rotate) to run on the active release",
        release(head),
        release(active)
    );
    (
        crate::route::EXIT_VERSION_MISMATCH,
        json!({"v": 1, "protocol": 1, "result": "error", "code": "head-restart-required", "message": message}),
    )
}
