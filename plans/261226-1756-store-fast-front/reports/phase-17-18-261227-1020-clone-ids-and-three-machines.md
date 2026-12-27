# Phases 17 and 18: clone ids, falling back to git, three machines

Branch `store-fast-front/p16`, commits `7c49acd3d6` to `f7dba02b8c`.

## What changed

Phase 17
- A rebuild records the old clone id among the former ids.
- A restored clone publishes again: its own unpushed commits no longer block it, and a clone that wrote past the origin
  sees the fork through git too.
- While a known clone is not reachable over the link, git syncs every 5 minutes. The first store command after a boot or an
  idle hour syncs in the background. `events status` lists the other clones and when each was last seen.
- One event that fails validation, or one ledger that cannot take its events, no longer refuses a whole delivery.
- A new event is handed on to reachable machines that did not give it.

Phase 18
- The host now tells the store where the bus accepts items. Before, `store_host::setup()` set no link, so no `fgos`
  verb's write went over the link.
- The previous release reads a rewritten event and the one it replaces as two events. Proven with its real binary. So the
  rewritten line stays off git while some machine with an event in the last 30 days was never heard over the link;
  `events sync` warns and names those machines.
- `apps/fgos/tests/store_link.rs`: three machines, two projects, two clones of one project on one machine.

## Proof

| What | Result |
|---|---|
| `cargo test --workspace --no-fail-fast` | one failure (`supervision_verbs`, a test that expected no outbox); after the test fix that target passed 93/93. The workspace run was not repeated |
| `node scripts/run-tests.mjs` | 1473 pass, 0 fail, 2 skipped |
| `cargo fmt --all -- --check` | clean |
| p95 over 100 writes, to both other machines | 0.84 s |
| p95 of project B's writes while project A catches up 3,000 events | 0.43 s |
| `previous_release` (ignored tests, on a copy of release `9ec79683`) | 2 pass |

The `verify` commands the two phase files name were not run, as instructed.

## Not proven, or different from the phase text

- Step 3: only the model's counterexamples that need no floor are replayed on real stores. `n2`, `n3`, `n5`, `f2`, `f3`,
  `g1`, `g3`, `g4`, `g5`, `g6` and the closing-statement-first case are not: most need a floor, which the real store cannot
  place before phase 20, and the rest assert on the model's own component.
- Step 5: the previous release runs in a two-clone test of the store crate, not as one of the three machines of
  `store_link.rs`.
- Step 6 is proven in the store crate (`conversion.rs`, `previous_release.rs`), not over a running bus. The peer's events
  reach the clone through the store's receive door.

## Limits

- A machine with a new release that is never linked counts as older, so a restored clone's rewritten line waits for it.
- A git-only clone never gets the other version of a forked number when only link peers hold it.
- The way back pushes rewritten events whatever the other machines run.
- A dead or rebuilt clone id that was never announced keeps the 5-minute git pace.
- The coding domain binary opens the store with no link; what it writes travels at the next comparison.
- Activity of a machine is judged by the time its newest event carries, by its own clock.
