# Phase 8: Integration and measurement

Parked: waits on the lead's run: phases 6 and 7 have not finished; lifts: lead

Merge the phase branches, record a fresh dependency map from the integrated tree into scratch, measure every
criterion, run the closing gate, and write the closing report. Plan: [plan.md](plan.md), all criteria.

## Inputs

- Every phase result and branch; `reports/baseline-261213-selector-and-suite.md`; `reports/measure-selector.mjs`.
- `core/instructions/ready-plan-runs-unattended.md` (closing gate against the branch point; trunk red has an owner;
  live-proof criteria become one named follow-up).

## Footprint

`plans/261213-0816-narrow-test-evidence/reports/**` (measure report, closing report). Conflict fixes between phase
branches, if any, stay inside the phase footprints of plan.md and are named in the report.

## Steps

1. Create the integration worktree from `origin/main` and merge the phase branches in wave order (1, 2, 4, 5, then
   3, 6, 7). Resolve conflicts by keeping both sides; re-run the touched phase's verify after a conflict.
2. Record a map from the integrated tree into scratch (one whole-suite run, through the full-suite queue, started by
   the lead outside the unit sandbox; it measures the selector and does not certify anything):
   `FGOS_TEST_DEP_RECORD_TO=.fgos/runtime/tmp/narrow-test-evidence/deps.jsonl FGOS_TEST_FAILED_FILES_TO=.fgos/runtime/tmp/narrow-test-evidence/failed.txt node scripts/run-tests.mjs`
   then `node scripts/test-affected.mjs build --from .fgos/runtime/tmp/narrow-test-evidence/deps.jsonl --out .fgos/runtime/tmp/narrow-test-evidence/test-deps.json`.
   Never write the main checkout's `.fgos/runtime/test-deps.json` here; the next `refresh` on main does that.
3. With `M=node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs` and
   `MAP=.fgos/runtime/tmp/narrow-test-evidence/test-deps.json`, run criteria 1-4:
   `$M probe --paths apps/fgos/tests/backlog_door_schema.rs --map $MAP`, `$M probe --paths
   packages/supervision/rust/tests/land.rs --map $MAP`, `$M probe --paths packages/process/rust/src/lib.rs --map $MAP
   --json`, `$M probe --paths src/cli/command-registry.mjs --map $MAP`, `$M precision --commits 40 --map $MAP`,
   `$M recall --commits 60 --map $MAP`, and the failed-files recall check of criterion 4. Judge each new recall miss.
4. Run criteria 5-10 and 12-13 as written in plan.md (owning proofs, verify-text greps, release recipe and
   concurrency line, test-target count and per-crate counts, land test wall from phase 5, clippy, flaky reruns).
5. Write `reports/measure-261213-narrow-test-evidence.md`: a table criterion -> command -> baseline -> result, the
   new-map facts (tests selected for reading Rust source as text, by name), and the wall times reported by phases 3,
   5, 6 and 7.
6. Closing gate: `fgos release check --worktree <integration worktree>` (lead). A red check that also fails at the
   branch point is trunk red: join or ask for its row (`fgos supervisor raise --kind coordination-help --ref
   plan:261213-0816-narrow-test-evidence --reason "trunk red: <check>"`) and go on.
7. Land, then write `reports/lead-closing-261213-narrow-test-evidence.md` with `## Named debt` (criterion 13 if not met:
   `p-5ltd7wkj7v`; criterion 14 rows), the live-proof follow-up of criterion 11 (first CI run after the land; owner:
   lead), and the lead-skill handoff sentence of plan.md if the sibling plan did not take it. Ask the secretary for
   the backlog rows; add every named source row to `keepOpen`.

## Verify

```sh
node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs recall --commits 60 --map .fgos/runtime/tmp/narrow-test-evidence/test-deps.json
node scripts/plan-contract-check.mjs --plan plans/261213-0816-narrow-test-evidence
fgos release check --worktree <integration worktree>
```

Pass: every `[core]` criterion has its evidence line in the measure report; the closing gate shows no new red against
the branch point; the plan check passes.

## Rollback

Revert the integration merge on main (`git revert -m 1 <merge>` landed through `fgos land`), or a single phase's merge
when only that phase misbehaves; scratch under `.fgos/runtime/tmp/narrow-test-evidence/` is deleted with the
worktree cleanup.
