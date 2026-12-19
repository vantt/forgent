# Phase 2 stress: package and domain tests that run a script they wrote

Branch `plan/lp2`, change `07266be846` (the stress ran on the same content as `bee1df6940`, before the rebase). Machine shared with
other heads, phase 1's stress among them; the 1-minute load ran between 15 and 320 during the runs.

## How it ran

- Each row runs the test binary built by `cargo test --no-run` directly from its package directory, with the
  filters below and `--test-threads=8`, 20 times in a row.
- The whole time, `cargo test --workspace --exclude fgos -- --skip ten_thousand` ran in parallel (first run
  23:37 to 00:46; a second run kept the load on until the stress ended at 00:54).
- A failed run's panic lines are kept; a second runner (`catch.sh`) kept the full output of any failing run.

## Counts

| Binary (crate / target) | Filter (the touched tests) | Tests per run | Runs | Failed |
|---|---|---|---|---|
| fgos-coding / all | `authority_verb::project_without_a_model::`, the host-port resource-check test | 3 | 20 | 0 |
| fgos-distribution / lib | `agent_config::tests::`, `init::tests::preflight_*`, `holder_lock_gate_drains_a_borrowed_git_background_gc` | 12 | 20 | 0 |
| fgos-distribution / pin_drift | `a_local_build_upgrade_never_writes_the_pin...` | 1 | 20 | 0 |
| fgos-event-store / git_children | whole binary | 1 | 20 | 0 |
| fgos-event-store / read_head_children | whole binary | 7 | 20 | 1 (load, see below) |
| fgos-event-store / sync_unchanged_mirror | whole binary | 1 | 20 | 0 |
| fgos-event-store / all | `seal_publication::` | 18 | 20 | 0 |
| fgos-execution-engine / unit_run | the four hook tests and `finish_pending_commit` | 5 | 20 | 0 |
| fgos-execution-engine / transport_round | the stub agent and supervisor test | 1 | 20 | 0 |
| fgos-git / lib | driver tests that run a fake or logging git, a hook or a filter | 13 | 20 | 0 |
| fgos-git / all | `head_switch::`, `land_push_catch_up::catch_up_starts...`, the five hook tests of `scoped_commit_sync` | 7 | 20 | 0 |
| fgos-git / non_repository_spawns_no_git | whole binary | 2 | 20 | 0 |
| fgos-git / publication | the two hook tests | 2 | 20 | 0 |
| fgos-holder-lock / borrow_git | the three wrapper and hook tests | 3 | 20 | 0 |
| fgos-identity / signing_fingerprint_once | whole binary | 1 | 20 | 0 |
| fgos-land / land | the two hook tests (every land test runs the shim `git`) | 2 | 20 | 0 |
| fgos-run-supervisor / controller_launch | record #2's test and the systemd-run fake | 2 | 20 | 0 |
| fgos-run-supervisor / head_request | the three tests that run a written host, plus one served-host test | 4 | 20 | 0 |

No run failed with `text file busy`.

## The one red, classified

`read_head_children` failed once in 20, `an_attached_head_is_read_in_the_tip_listing_with_no_separate_head_children`
at `read_head_children.rs:147` (`read(...).unwrap()`); the stress runner kept only the panic line. The same binary
then ran 160 more times under the same load: 159 green, and the one red run (load 91) failed all seven tests with
`OperationError { code: Refused, cause: "git-floor-probe-failed: git-timeout" }` at `reader_support/mod.rs:42`.
That is a git child that missed its deadline under load, not an exec refusal: the logging git is installed by a
process of its own now, and nothing in this binary writes a file it runs. It belongs to the git-timeout class
(plan `261218-1529-land-git-timeout-traced-and-named`), not to this phase.

## Refused dependencies

None. `fgos coding authority check --diff b5362f0939` answered `ok; 0 violation(s) (0 new, 0 old)` with the
`fgos-process` test-support dev-dependency added to the coding domain, event-store, holder-lock, identity and land
crates, so `reports/phase-02-left.md` has nothing to list and was not written.
