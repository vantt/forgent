# Phase 3 — Run-supervisor door fixes

Criteria 3 and 6 (p-j34i2oxhkr, p-lerdf5mjjp, p-nl4upzcvyh, p-uqanurjt42). Decision D2. Capability: `code:implement`.

## Inputs

- Backlog rows p-j34i2oxhkr, p-lerdf5mjjp, p-nl4upzcvyh, p-uqanurjt42 under `plans/backlog/`
- `packages/session-host/rust/src/forwarder.rs` (exec of forward rows: cwd/project root, `host-output-unreadable`,
  `host-failed`)
- `packages/run-supervisor/rust/src/head_request.rs:1776` (mints `case:head-window-<request id>`), `:910-990`
  (session write: dirty check, write, publish, `CatchUpRefusal::Busy`)
- `packages/questions/rust/src/refcheck.rs:141-150` (`check` requires `.fgos/workflow-runs/<runId>` for a case ref)
- `apps/fgos/src/wiring/session_write_publish.rs`
- `plans/261129-0800-confined-heads-locks/reports/busy-waits.md`

## Footprint

`packages/session-host/rust/src/forwarder.rs`, `packages/session-host/rust/tests/forwarder.rs`,
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`packages/questions/rust/src/refcheck.rs`, `packages/questions/rust/tests/**`,
`apps/fgos/src/wiring/session_write_publish.rs`, `apps/fgos/tests/session_write_publish.rs`.

## Steps

1. Raise from a linked worktree: reproduce with a forwarder test whose head cwd is a linked worktree; make the forward
   exec resolve the project's shared store (the main checkout's `.fgos`, the same resolution `mailbox` uses from a
   linked worktree) and return the event id. A failure names its cause.
2. Case ref: decide at the lowest layer whether a `case:head-window-*` ref is a ref the door owns. Either the door
   stops passing it where a store checks it against `workflow-runs`, or `refcheck` accepts the head-window kind; pick
   the one that keeps one authority for refs and record why. `supervisor wake`, `supervisor queue` and
   `questions ask` from a head then answer.
3. Mail to the supervisor: trace the bare `host-failed` to the host's real refusal and pass it through.
4. Busy publish: when publish is refused Busy after the write, either retry like the catch-up or restore the written
   file, so the next write is not `write-path-dirty`. Owning test in `apps/fgos/tests/session_write_publish.rs`
   drives a Busy publish then a second write.
5. One owning proof per behaviour; extend the existing test files named above.

## Verify

`cargo test -p fgos-session-host --test forwarder`, `cargo test -p fgos-run-supervisor --test head_request`,
`cargo test -p fgos-questions`, `cargo test -p fgos --test session_write_publish` pass.

## Rollback

Revert the phase commit.
