# Phase 8: verification and whole-snapshot time

Date: 2026-12-27 (Asia/Saigon). Branch `allocator-ledger-and-board/plan`. Not merged, pushed or landed.

## Snapshot time: above 15 s

Measured as the `allocator` step of `keeper run --json`, release build of the working tree, on a scratch copy of this
repository: refs under `refs/fgos/` and the tracked files, origin a local bare clone, scratch HOME and state root,
inside a sandbox with only the scratch directory writable and no network. History read whole (no missing, no deferred
event). One-minute load 4 to 10, other sessions were running tests, so no run was on an idle host.

| Run | allocator step |
|---|---|
| 1 to 6 | 22.9, 14.0, 20.3, 15.7, 16.2, 36.0 s |
| 7, under `strace` | 37.1 s |

**The slow read** (from the trace of run 7): `head_claim::unrecorded_claims`, called by the items adapter. For every
claim origin holds that the record does not name, it reads that one ref on its own: two `git ls-remote`, one fetch, one
signature check, in turn. Run 7 made 47 such reads; they filled about 35 of its 37 s, the gap between taking the seat
and renewing it. The rest of the allocator step is small.

The real origin holds 117 claim refs today. One `git ls-remote` against it took 0.65 to 1.2 s from this host, so the
same reads over the network are estimated at about 1.5 to 2 minutes. That is an estimate, not a measurement.

`claims-release`, a step that was there before the allocator, calls the same function and took 62 s in run 7. A keeper
run therefore pays for these reads more than once.

**Not fixed here.** A fix would read the claim refs in one fetch (one listing, one fetch of `refs/fgos/claims/*`, then
judge each locally) in `origin_ref.rs` and `unrecorded_claims`, shared with the claim door and the keeper.

A copy made from `refs/fgos/events/*` alone, without this clone's newest mirrors, had 2,312 missing positions. There
the allocator refused with `store-incomplete-history`, took no decision, and the keeper raised it (0.3 to 0.6 s).

## Checks

| Check | Result |
|---|---|
| `cargo test -p fgos --test allocator_two_machines` | 15 pass |
| `authority check --diff main`, `--all`; `authority render --check` | ok, 1 violation that is on main (`watcher.rs -> steps.rs`), 0 new; no drift |
| `cargo test --workspace --no-fail-fast` (once) | 7,279 pass, 5 fail, 23 ignored |
| `node scripts/run-tests.mjs` (once) | 1,475 tests, 1,471 pass, 2 skipped, 2 fail; both fixed, then 2/2 |

The 5 Rust failures:

- 4 came from the scratch HOME of the run (no git identity, no machine id); each passed again once both were given.
- `head_request::a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched` still fails: it
  reads the old event file. `store-fast-front/p10` fixes it in `fcddcbade7`, which this branch has not merged yet.

The 2 Node failures were this branch's: the person port's two host spawns had no declaration for the one-door Git scan,
and an allocator test still named the removed store crate.

## Coverage added

| Behaviour | Proof |
|---|---|
| Takeover ends the gone machine's entry `machine-lost` and opens one, across two clones | `allocator_two_machines` |
| An unreadable history gives no decision and no seat; another machine takes it | `allocator_two_machines` |
| Case activities get no entry | `allocator_two_machines`, the discovery test |
| Rotation and wake (the same head takes its claim again) add no entry | `allocator_two_machines`, the seat test |
| Keeper admission, fast lane admitted, held and refused | `supervision_verbs`, existing tests |
