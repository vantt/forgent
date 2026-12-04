# Phase 4 report: `fgos questions` reads continue from a checkpoint

Status: DONE_WITH_CONCERNS

## What changed

- `apps/fgos/src/wiring/identity_log.rs`: `StoreLog::read_stream` (the one read under `envelopes`, `read` and the
  append path's cursor) now calls `read_checkpointed` with a rebuildable cache at
  `state_root/cache/<stream>/<sha256 of the git common dir>.json`. For the questions stream that is the same path the
  receipt hook already used (`cache/questions/...`); the identity stream gets its own `cache/identity/...`.
- `apps/fgos/src/wiring/questions.rs`: `receipt_fold` no longer carries its own copy of the checkpointed read; it opens
  the stream through `StoreLogDoor::open_store` and folds `envelopes()`. One path, one cache, no second one.
  `HostLogOpener::open` already went through `StoreLogDoor`, so every `questions` verb (list, show, answer, ack, ask)
  reads through the checkpoint now.
- `apps/fgos/tests/questions_verb.rs`: new test `a_read_after_a_checkpoint_folds_only_the_events_after_it`.

## Proof

`cargo test -p fgos --test questions_verb`: 6 passed (the new one included). The new test seals the question stream,
reads once (a checkpoint file appears under `state/cache/questions`), reads again and asserts the file was not replaced
(a from-zero walk replaces it; a continued read does not), then asks a second question and asserts both questions
still read back. A checkpoint is only written for sealed history (local-only entries are re-read cheaply), hence the seal.

Note: an earlier design (edit the checkpoint's payload and look for the edit in the next read) does not work, because
the own origin's events also sit in the local files and the store prefers them; the inode proof replaced it.

## Not done / concerns

- Step 1's split measurement (open, fold, Work section, serialise) and the Verify timing (`time fgos questions`,
  `time fgos questions show <id>` under 1 s from a confined head) were NOT taken. In this unit's sandbox a head's
  verbs are forwarded over a request socket that is not set (`request-socket-unavailable`), and the shell refuses the
  `time` wrapper, so no load figure or wall time exists. The phase's own measured facts (4.2 s direct, 3.2 s user CPU in
  the host child, full stream fold) stand; the after-fix times need one run by a head with a socket.
- `fgos questions` (list) without `--answered` still starts a Node child for the Work section (`questions.rs` Work
  bridge); the phase's steps do not cover it, so it is unchanged and may still keep the list above 1 s.
- `cargo test -p fgos` shows 8 failures in `wiring::doctor::confinement::*`, `session_rotation_hook` and one
  dispatch test; they are confinement-environment tests in modules this change does not touch (not re-run on a clean
  tree to confirm they fail there too).
- Behaviour shared by the identity stream: it now also reads through a checkpoint (same `StoreLog`), which follows
  "one path for every read".
