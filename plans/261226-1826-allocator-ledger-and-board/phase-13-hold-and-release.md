# Phase 13: Hold and release

Capability: `code:implement`. Decisions: D20. Criteria 30, 31 (the code side).

## Inputs
- Phase 4's `holds.rs`; `due_entries` (`apps/fgos/src/wiring/supervision.rs`); `packages/supervision/rust/src/pull_notice.rs`;
  the project list adapter of phase 7.

## Files
`packages/supervision/**`, `apps/fgos/Cargo.toml`, `apps/fgos/src/**`, `apps/fgos/tests/**`, the command manifest and routes, the
head permission table and its test, `test/rust-host/**`.

## Steps
1. Add `fgos supervisor hold [--all | --needs-person | --domain D | --workflow W | --goal G | --item I | --machine M]
   [--level no-new|pause] [--until <time>] [--every-project] --reason "<why>"` and `release-hold <id>|--all`. An unknown
   name is refused; no scope is refused, never read as everything.
2. `--every-project` writes one hold into each project listed with `fgosd` on this machine, through that project's own host,
   and names any it could not write. This is the one write into another project, made by the owner's order, never by an allocator. Prove that a
   call relayed from a secretary of project A may write in project B, and nothing but a hold or a release.
3. Read the holds again immediately before a machine opens a new entry. A hold stops new entries only: the restart of a lead that
   died, a rotation, a wake, and the secretary and supervisor themselves go on, or nobody could release it. A start by hand
   passes when a person runs it, or the secretary carrying the owner's order, and says the hold is on; one by any other agent is refused.
4. Level `pause`: the core directs the running entries to pause and phase 10 carries it out.
5. While held: heartbeats, sweeps of dead machines, answers and rounds are as before.
6. Recall a hold with no end once a day as an owner notice carrying the release command, raised by the scheduler's due entries.
7. On release the next run decides from the present state. Nothing is replayed.

## Verify
`cargo test -p fgos --test allocator_holds`, `cargo test -p fgos-session-host`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: a hold that arrives after an item was assigned still stops its
start; two days of a driven clock give two recalls, not more; a lead's own call to `hold` is refused.

## Rollback
Release every hold, then revert.
