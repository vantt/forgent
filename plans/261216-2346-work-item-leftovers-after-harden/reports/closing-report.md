# Closing report (draft): work-item leftovers after HARDEN next round

Draft of 2026-12-17, written by the phase 1 and phase 3 implementer on branch `plan/work-item-leftovers-impl`
(branched from `origin/main` c9fcea9e4e). The plan stays `draft`. Phase 2 (the main-traffic week) is date-gated to
on or after 2026-12-21 00:00 Asia/Saigon and has not run; this report is final only after phase 2 and the closing gate.
Nothing here is a backlog write: the backlog actions below are for the secretary, applied once the plan branch is on
main.

## Phases

| Phase | State | Evidence |
|---|---|---|
| 1. Query read path | done on the branch | `reports/query-breakdown.md`; commit on `plan/work-item-leftovers-impl` |
| 2. Main-traffic week | pending, not before 2026-12-21 | `reports/main-traffic-week.md` (not written yet) |
| 3. Registry note and close | note done; this draft written; closing gate pending phase 2 | `packages/holder-lock/contracts/lock-registry.v1.json` row `porting-events` |

## Acceptance criteria

| # | Mark | State | Evidence |
|---|---|---|---|
| 1 | core | met | `reports/query-breakdown.md`: children before (12 execs) and after (5), time per stage before and after, a reason for each remaining child, probe and read |
| 2 | core | met on the branch | `cargo test -p fgos --test backlog_door` 29 passed; `cargo test -p fgos-work-item` 130 passed; `cargo test -p fgos-event-store` 187 passed (1 ignored, as on base); `node scripts/test-affected.mjs run --base origin/main`: no new red judged against the base (see "Test run") |
| 3 | core, live-proof: fg-server2 | pending, named follow-up | the worktree release build measures medians 95-108.5 ms at load 3.5 (three of four over 100 ms); the in-path cuts are exhausted, the options are in `reports/query-breakdown.md` "What is left" |
| 4 | debt-ok | pending until 2026-12-21 | phase 2 |
| 5 | core | met | `grep -n '"porting-events"' -A6 packages/holder-lock/contracts/lock-registry.v1.json` names no `src/` path and says the row is kept for records an older release left; `cargo test -p fgos-holder-lock` 76 + 1 + 60 passed; the registry and hot-lock contract tests (see "Test run") |
| 6 | core | pending | the closing gate runs on the integrated plan branch after phase 2; the per-row backlog actions are below |

## Dispositions re-checked on main (2026-12-17, `origin/main` c9fcea9e4e)

- `git ls-files 'src/*' 'bin/*'` prints nothing (0 files).
- `grep -c '"legacy-cli"' packages/host-runtime/contracts/command-routes.json` prints 0.
- `git grep -l p-wqd7c2tfii -- ':!plans/'` finds no file.

The reconciliation (`reports/planner-261216-2358-leftover-reconciliation.md`) therefore holds for the three rows it
closes.

## Backlog actions for the secretary (apply after the plan branch is on main)

1. **p-5ofiiuacok: close.**
   `fgos backlog set p-5ofiiuacok --status done --reason "Delivered by deletion in plan 261124-1026-harden-next-round: take/return 6943966d04 (5d), add/submit 471aa547aa (5g), cleanup 0cc9002e66 (5h), bin/fgos.mjs 84d165f7ae (5p). No verb left to port; the slow CLI tests went with the verbs."`
   If the door refuses `done` because no closing plan is `done` yet, use `--status withdrawn` with the same reason.
2. **p-wqd7c2tfii: close.**
   `fgos backlog set p-wqd7c2tfii --status done --reason "All six importers and src/native/human-gate-door.mjs deleted by plan 261124-1026-harden-next-round: 471aa547aa, ff458fddbb, 8841d6acb0 (LP1), 4b667b497c (LP2). No exception cites the row; authority check --all has no edge to a gate door adapter."`
   Same fallback as 1.
3. **p-ldv3buicjb: close.**
   `fgos backlog set p-ldv3buicjb --status done --reason "Every named store has an owner or was retired by plan 261124-1026-harden-next-round: knowledge e9e0648f2c/00e0f0835d (documentation), porting e12649b6f1 (distill skill, owner 5c option D), graph-metrics and hot-lock c59e306753 (holder-lock hot_record.rs), decision-question febe22b011/5853beff05 (questions), worker-slot 05c63b2bef, main-checkout reset a3c9f91f9c; src/ deleted f751cc10c4. Work-item row owns only the record; the stale porting-events registry note was fixed by plan 261216-2346-work-item-leftovers-after-harden phase 3."`
   Same fallback as 1.
4. **p-razedv4um5: keep open, rewrite the note** (prose, through the secretary's prose land of
   `plans/backlog/p-razedv4um5-backlog-query-verbs-take-106-114-ms-over-the-100-ms-target.md`). In "# Notes",
   replace the paragraph that begins "Carries the unlanded branch domain-agnostic-item-component/p18" with:
   "p18 (7b3867e8ba) landed as a509fc7c0a and changed `show` only. Held by plan 261216-2346-work-item-leftovers-after-harden phase 1, which removed the in-path work (three legacy Git children, two event copies, a repeated sort): medians went from 128-144 ms to 95-108.5 ms on the worktree release build (2026-12-17, load 3.5), still over 100 ms for three of four queries. What is left and the options with their measured gains (no store trigger after a read verb, about 16 ms; trusting the checkpoint's hashes, about 18 ms; a view snapshot, about 55 ms; a narrower read result, about 10 ms; a probe memo or no confinement for read-only Git, about 8 ms; or keep the target as debt): plans/261216-2346-work-item-leftovers-after-harden/reports/query-breakdown.md. The live measure on the activated release is fg-server2's (criterion 3); the next direction is the owner's."
   No status change. The row stays in the plan's `keepOpen`.
5. **p-pdh4ucw27i: keep open, rewrite the done-when** (prose, through the secretary's prose land of
   `plans/backlog/p-pdh4ucw27i-measure-main-traffic-after-the-work-item-door-under-10-plans-only-commits.md`). Replace
   the body of "# Done when" with:
   "`plans/261216-2346-work-item-leftovers-after-harden/reports/main-traffic-week.md` classifies `git log origin/main --first-parent --since=2026-12-14T00:00+07:00 --until=2026-12-21T00:00+07:00 --name-only` by path (ds-aj3jnoasai §3 row 19), separates HNR and land-redesign commits, and reports the plans-only share with and without them; the target is below 10% without them."
   No status change until phase 2 has run (on or after 2026-12-21).
6. **p-3ulx4375vx (umbrella): close when the plan is `done`** through `plan-closed` (the plan cites it under
   `source` and does not keep it open); no manual action.

## Named debt

1. **Criterion 3, the 100 ms median on the activated release** (`[core][live-proof: fg-server2]`), row p-razedv4um5.
   Owner of the measure: fg-server2, after the plan lands and a release carrying it is activated; method in
   `reports/query-breakdown.md`. The in-path cuts are exhausted at 95-108.5 ms on this machine; reaching 100 ms needs
   one of the options in that report, which is an owner decision (the plan's "Beyond the rule"). The row is in the
   plan's `keepOpen`.
2. **Criterion 4, the main-traffic week** (`[debt-ok]` on the below-10% result), row p-pdh4ucw27i. Pending until
   2026-12-21; the report itself is `[core]`. The row is in the plan's `keepOpen` until phase 2 has measured; if the
   share without the two programs is below 10%, the closing lead removes it from `keepOpen` and from this section, so
   it closes with the plan.

## Test run (phase 1 and 3 changes, against `origin/main` c9fcea9e4e)

`node scripts/test-affected.mjs run --base origin/main` (2026-12-17 00:48-01:02, under a machine load of 15 to 127):
node 916 tests, 906 pass, 9 fail, 1 skipped (and a second file group of 47, 46 pass, 1 fail); every selected Rust
crate green (fgos, fgos-event-store, fgos-human-gate, fgos-node-addon, fgos-questions, fgos-supervision,
fgos-work-state). Judgement of each red:

| Test | Cause | Judgement |
|---|---|---|
| `test/scripts/doc-health.test.mjs` live self-check (twice) | the new spec paragraph cited `reports/query-breakdown.md` before the file existed | own, fixed: the report is written in the same commit |
| `doc-health` id registry (2), `test/setup/doctor-registry.test.mjs` claims (2), `test/setup/dir-resolution.test.mjs` tsk-2xj | `git-addon-unavailable: digest mismatch` / `(deleted)` staged host: the staged addon was replaced under the run | known addon-digest race, not this change |
| `test/cli/execution-outcome-exit-codes.test.mjs` (2) | `fgos workflow start --foreground` and `workflow status` exit 2 where 4 was expected | see re-run below |
| `test/git/e2e-consumer-noncoding.test.mjs` business-discussion | the workflow refused 44 seats for `posture-unavailable` (this machine's executors carry no bwrap invocation for them) | machine configuration, not this change (no executor or posture code touched) |

Re-run of the reds on the branch and on the base: see `reports/integration.md`.
