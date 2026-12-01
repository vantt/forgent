# Closing report: one release gate per machine, shared target, no leftover checkouts

## Outcome

All five phases are done. The full gate `fgos release check --worktree <p05>` (ticket `c-71615-1796116420855`) was
green on `2287b96507`: `npm test` ran 6,638 tests with 0 failures in 780 s, and `cargo test --workspace` passed. That
tip is main `8e06871596` plus the phase 5 test fix. Criteria 1-6, 8 and 9 are met. Criterion 7 (`debt-ok`) is named
debt below.

| Phase | Landed as | Notes |
|---|---|---|
| 1 Gate lane | `82540ccc2a` | |
| 2 Cleanup guard, shared target, keep flag | `a8233c8a76` | Footprint widened by `packages/git/rust/{land,lib}.rs` for criterion 3. Two review findings went into phase 3. |
| 3 Reaper and dead tickets | `ce3cebf30b` | One implementation unit and one review-fix unit (thread panics settle `runner-panicked`, ambiguous ticket matches left alone, one removal door). A new review of the landed diff found nothing blocking. |
| 4 Specs and changelog | `1e24371d02` | Claims checked against source: pool names, retry step, refusal codes, 24 h kept-checkout limit, registry row, anchors. |
| 5 Integrate and gate | `ecf50173b9` | The gate needed three runs (below). The first land retry was refused because main was red on a backlog row's D-local citations (supervisor fixed it in `c6bc06ea5d`, event `cd05d47ebf7473af`). |

## Gate runs

1. `c-33483-1796112546099` on `8e06871596`: red. `npm test` passed; `cargo test --workspace` failed one test, phase 3's
   `git_recover_reaps_leftover_checkouts_and_settles_dead_tickets_leaving_live_untouched`.
2. `c-61282-1796113678949` on `8e06871596`: red, the same test.
3. `c-71615-1796116420855` on `2287b96507`: green.

Cause of the red runs: the test helper wrote the `fgos git recover --json` call's stdout and stderr into one file and
parsed it as one JSON document. On the host, the worktree-removal door writes `warning: worktree-cwd-unreadable ...`
to stderr for same-user processes whose cwd it cannot read, so the parse returned null and the reap fields were
missing. Inside a confined sandbox those processes are hidden, so the test passed there. The JSON answer itself was
correct. Fix `b7d0aaeb1e` parses stdout only and puts both streams into every assertion message, with no assertion
dropped; `2287b96507` removed a test of the helper itself and two fields nothing read.

The gate output for each run is in `.fgos/runtime/head-tickets/<role>/<ticket>.log`. The ticket JSON keeps only exit
codes, and the lead read the logs late, which cost one rerun and one diagnosis unit.

## Criteria

| # | mark | evidence | result |
|---|---|---|---|
| 1 | core | `fgos-run-supervisor` `lanes` and `head_request` inside `cargo test --workspace`, gate `c-71615` | met |
| 2 | core | `release.gate.ceiling` (1) and `release.gate.waitSec` (1800) only in `core/config-standard/release.yaml`, typed in `core/config-schema/release.schema.yaml`; project config not edited | met |
| 3 | core | `head_request` and `fgos-supervision` `land` in gate `c-71615`; one definition `fgos_git::LAND_CARGO_TARGET` | met |
| 4 | core | `fgos-session-host` `release` in gate `c-71615` | met |
| 5 | core | `head_request` and `fgos` `git_recover_confirm_dead` in gate `c-71615` | met |
| 6 | core | `fgos` routing tests in `cargo test --workspace`, `test/session-host/head-request.test.mjs` in `npm test`, gate `c-71615` | met |
| 7 | debt-ok | Not measured: see named debt | debt |
| 8 | debt-ok | Both specs and `changelog.d/261201-1157-one-release-gate-per-machine.md` landed in `1e24371d02` | met |
| 9 | core | Gate `c-71615` green on `2287b96507` | met |

## Named debt

- **Criterion 7, measured gate meeting.** The activated release (activation at 2026-12-01 04:29 UTC) predates
  phase 1, so every gate this plan ran used the old host: no gate lane, no shared target, no reaper. No two gates of
  the new host have met yet, and the warm `npm test` time against the cold 1435 s (`p-ibbgkehpsx`) can only be taken
  after a release containing this plan is activated. The old-host gate's `npm test` step took 753 s and 780 s with a
  cold per-checkout Cargo build of about 2 m 20 s. Root disk on the run machine: 85 % before the gates, 77 % at
  08:46 UTC, 88 % at 09:39 UTC. The secretary is asked to open the backlog row.

## Review findings carried as follow-ups (not fixed, non-blocking)

From the recheck review of phase 3 (`a56e540114..ce3cebf30b`):

1. If two tickets match one checkout and the runner is dead, the reaper never settles them; they stay `running` and
   are only reported as ambiguous (`head_request.rs` about 2451).
2. A `running` release ticket with no `runner` field, or with an `unknown` verdict, is skipped without being named in
   the reap result.
3. `fgos git recover` reaps under the main checkout only. A head whose cwd is a linked worktree keeps its tickets and
   checkouts under that worktree, so only a gate start from that head cleans them.
4. Recover takes no gate seat, so it can race a gate-start reaper over one dead checkout; the loser logs a reap error
   and nothing is lost.

Also seen: `a_busy_write_that_never_frees_settles_failed_with_the_last_holder_after_the_backed_off_schedule`
(`packages/run-supervisor/rust/tests/head_request.rs`, not from this plan) failed once in four runs in a sandbox; it
was already named load-sensitive by plan 261201-0831.

## Ideas (owner chooses; not done)

- `fgos release check` could name the failing tests in the ticket result. Today `result.checks` keeps only `argv` and
  `exit`, so a lead must know to read the sibling `.log`. Evidence: this plan's two red gates.

## Unresolved questions

None.
