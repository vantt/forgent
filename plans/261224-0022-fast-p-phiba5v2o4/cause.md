# Cause: what still blocks the next land (row p-phiba5v2o4)

Read in the code at 7ff4a44104; the first step of the slice proves or refutes it with a red test.

## Already delivered, not changed here

- A land that fails while its process lives settles its own Land chain (`abandon`, `packages/land/rust/src/land.rs`).
- A pending Land chain of a dead writer, or of the caller's own dead run, is settled by the next land's catch-up
  (`catch_up_main_checkout_settling`, `packages/git/rust/src/land.rs`; commit 142e3b9045). Land runs no gate any more.

## The gap

- A land also journals its transfers: a `RemotePush` on the target branch (`refs/heads/<trunk>`, id `<land>-push`) and a
  `RemoteFetch` on `refs/remotes/<remote>/<trunk>`.
- `dead_writer_chains` (`packages/git/rust/src/refs.rs`) skips every chain whose writer is the caller. A session keeps
  one writer id over its commands, so the retry of a land that died in its push or fetch is the caller's own writer.
- The catch-up loop settles only Land kinds, so the retry should be refused `resource-recovery-required` until
  `fgos git recover` runs. Another session's land goes on.

## The change

`settle_dead_writer_chains` (`packages/git/rust/src/refs.rs`) also settles the caller's own `RemoteFetch` and
`RemotePush` chains, on the same proof as today (the recorded process judged dead). Recovery of a transfer only
observes refs and never replays the transport.

Two rules stay, each with its owning test, which must pass without an edit:

- Publication never settles its own writer's transfer: it calls `dead_writer_chains` directly (`publication.rs:331`) and
  has an explicit door for it, `recover_own_transfers`, which event sync calls. A land does not go through that door.
  Owner: `a_publication_never_settles_its_own_writers_transfer_chain_even_with_a_dead_recorded_process`
  (`packages/git/rust/tests/publication.rs`).
- The caller's own ref update is never settled by ref admission. Owner:
  `ref_admission_settles_a_dead_writers_chain_and_keeps_refusing_a_live_one` (`packages/git/rust/tests/refs_remote.rs`).

## Added after validation

The validation's red team found a third own chain: `catch_up_once` journals the fast-forward of the main checkout as a
`RefUpdate` with the caller as writer (`packages/git/rust/src/land.rs:1900`), so a land that dies there also blocks the
same session's next land. The same step settles it, matched by its own authority binding (`catch_up_binding`), so an
ordinary ref update of the caller stays refused. Proof: `packages/git/rust/tests/land_push_catch_up.rs`.

## Doors that change

Callers of `settle_dead_writer_chains`, found with `rg`: `land.rs:1865` (catch-up), `remote.rs:385` (fetch and push),
`scoped_commit.rs:550`, `refs.rs:255`, `refs.rs:264` and `refs.rs:883`. Every one settles through
`settle_pending_chain`. Another plan, 261224-0020-fast-p-fkbm6ao62y, also edits `docs/platform/git/spec.md`: the second
to land rebases.

Impact analysis, answered by `fgos dispatch decide --for impact-analysis --json` on 2026-12-24 (run by the lead):
`mechanism: in-process`, tool `mcp__gitnexus__impact`, `tool.present`. The lead's session has no such tool to call, so the
posture is degraded: the callers above rest on the text search, not on a graph query. A read-only seat cannot run
`npm run fgos:dev`; it cites this record or runs plain `fgos dispatch decide`.

## Files

`packages/git/rust/src/refs.rs`, `packages/git/rust/tests/pending_op_liveness.rs`,
`packages/git/rust/tests/land_push_catch_up.rs`, `docs/platform/git/spec.md`, `changelog.d/261224-0030-next-land-settles-own-dead-push.md`.
