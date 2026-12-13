//! The names the head request socket and its tickets share, kept apart from the Unix-only socket module so every
//! platform spells them one way.

/// The one Cargo target every release check builds into, under the main checkout next to the land door's target.
/// Release checks run one at a time (`release.gate.ceiling` 1) and nothing else writes here, so a check's doc-tests
/// never see a crate's rlib rewritten by another build.
pub const RELEASE_CARGO_TARGET: &str = ".fgos/runtime/release/cargo-target";
/// The longest request id the socket accepts.
pub const MAX_ID_LEN: usize = 64;
/// The variable the host verb is run with to learn the head's own cwd, where the head's release tickets live (the
/// host runs in the shared project root, which is not that cwd for a head in a linked worktree).
pub const HEAD_CWD_ENV: &str = "FGOS_HEAD_CWD";
/// The variable the host verb is run with to learn which head asked (`head:<persona>-<name>`), so a verb reads only
/// that head's own ticket folder.
pub const HEAD_ROLE_ENV: &str = "FGOS_HEAD_ROLE";
/// The variable a ticket runner (`runTicket` in `src/session-host/head-request.mjs`) gives the host verb it runs:
/// `<head folder>/<ticket id>`, so a refused land is recorded against its own ticket and the head that asked.
pub const HEAD_TICKET_ENV: &str = "FGOS_HEAD_TICKET";
/// The variable a ticket runner gives the host verb for its sidecar progress file (`<ticket dir>/<id>.progress`),
/// replaced atomically by the running verb through `ticket_progress::record`.
pub const HEAD_TICKET_PROGRESS_ENV: &str = "FGOS_HEAD_TICKET_PROGRESS";
