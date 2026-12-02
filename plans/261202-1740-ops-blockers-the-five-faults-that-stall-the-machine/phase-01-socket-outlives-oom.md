# Phase 1: The request socket outlives an OOM

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-5bcerxiz6e`.

## Inputs

- `plan.md` Outcome 1, criterion 1, and the Risks entry "Containing the OOM differently changes how a gate fails".
- The row under `plans/backlog/`, and its evidence
  `plans/261201-1203-git-settles-a-dead-writers-operation-itself/reports/lead-261201-1900-handoff.md`.
- `.fgos/runtime/tmp/supervisor-help-tally.tsv` rows of 2026-12-02 02:27, 03:49, 04:17, 09:00 and 17:10 (sockets that
  died with their scope).
- `packages/run-supervisor/rust/src/controller/scope.rs`: the module header (one scope per attempt, `OOMPolicy=stop`,
  `end_dead_attempt` and its bound-socket check), the `systemd-run` argument builder (about 649-664), its tests (678
  on).
- `docs/platform/run-supervisor/spec.md` line 114 and decision 2026-11-27; discussion
  `plans/discussions/ds-rig5dsai5l-head-run-own-failure-domain/DISCUSSION.md` (D3-D5). The per-head domain stays.
- `packages/supervision/rust/src/watcher.rs` (the tick) and `tests/watcher.rs`; the supervision queue's event kinds.

## Files it may write

`packages/run-supervisor/rust/src/controller/scope.rs`,
`packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`,
`docs/platform/run-supervisor/spec.md`, and its report under `reports/`.

## Steps

1. Reproduce on this machine with a small scope and a child that allocates past `MemoryMax`: confirm that the scope
   is stopped and the socket server dies. Record the commands and result in the report; this names the cause.
2. Change containment so the breaching child ends and the server lives. Candidates, in order of preference:
   `OOMPolicy=continue` on the head's scope (the kernel kills only the breaching process), or a nested transient
   scope for memory-heavy gate children. Keep one scope per attempt and the cap. Record the choice and why.
3. Watcher: on each tick, for every live head with a recorded request socket, check the kernel's bound-socket table
   (the same check `end_dead_attempt` uses; reuse it, do not copy it). Raise one `head-socket-dead` event per head
   and episode on the supervision queue.
4. Update the spec: line 114 and a new entry under its decision history.

Both proofs live in `scope.rs`'s test module. `tests/controller_launch.rs` belongs to tier-0 phase 3 and stays
untouched; widen to it through `fgos supervisor widen` only after that phase lands.

## Verify

`cargo test -p fgos-run-supervisor` (scope unit tests, including the live breach); `cargo test -p fgos-supervision
--test watcher`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit; running scopes keep the policy they started with.
