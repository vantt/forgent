# Phase 9: Integrate, final doctor time, close rows

Capability: `code:test`. Criteria 3, 6, 9. Owning proof: the full gate on the integrated tree (a wiring proof only; each
behaviour already has its owning test in its own phase).

## Inputs
- Every phase's branch and report under `plans/261208-1153-p2-small-faults-group3/reports/`.
- `plans/261207-1719-speed-stability-umbrella/plan.md` phases 14 and 15 and its closing report (it also names
  p-eiwz6yypdg; see Steps 5).
- `plans/backlog/p-*-*.md` rows of this plan's `source`.

## Footprint
`plans/261208-1153-p2-small-faults-group3/reports/doctor-final.md`, `.../reports/closing.md`, and the seven row files
`plans/backlog/p-ancvomg2vt-*.md`, `p-5zmej72z2l-*.md`, `p-5iq6tnsjdl-*.md`, `p-eiwz6yypdg-*.md`, `p-gjurdvd6a7-*.md`,
`p-6rkfzc5n6i-*.md`, `p-whvn2fgyep-*.md`.

## Steps
1. Merge the phase branches; regenerate generated files declared in `land.regenerate` after the merge (the mutation
   census regenerates per branch). Run the full gate (host step `fgos release check --worktree <path>`), with a fresh
   Cargo build directory and a clean `/tmp`, as the umbrella's closing report advises.
2. Doctor: time `fgos doctor --json` three times on the integrated dev build under the 4 GB cap and compare with
   `reports/doctor-baseline.md`; write `reports/doctor-final.md` with before/after per group and the 12 s verdict.
3. Write `reports/closing.md`. Its `## Named debt` section lists every source row that stays open, by id (this is what
   phase 2's check reads): p-eiwz6yypdg if doctor is over 12 s, p-whvn2fgyep unless a measured cause was fixed with a
   proof, p-6rkfzc5n6i if any live case could not run, p-gjurdvd6a7 if phase 8 was withdrawn. Add the same ids to the
   plan's `keepOpen` before the plan goes `done`.
4. If phase 8 is still parked, set its row `withdrawn`, record the precondition in the closing report and keep
   p-gjurdvd6a7 open.
5. The speed umbrella still lists p-eiwz6yypdg and its phase 14 (doctor remaining time) in its footprint. Do not edit
   that plan; ask the supervisor (coordination-help) to withdraw its phase 14 as measured and delivered here, and tell
   it this plan's closing report is authoritative for the row.
6. Set p-5iq6tnsjdl `dropped` with a note citing `ds-yf3vnbidi6` D1 and `reports/overlap-disposition.md`. The other
   source rows close through the land door at plan done (except the `keepOpen` ones). Row p-ancvomg2vt closes citing
   phase 1's commit; p-5zmej72z2l citing phase 2's.
7. One closing land: phase code, report, row edits, and `status: done` together.

## Verify
`npm test`, `cargo test --workspace` and `fgos release check --worktree <path>` all pass; `node scripts/plan-contract-check.mjs
--plan plans/261208-1153-p2-small-faults-group3` passes with `status: done`. Pass: kept rows are still `proposed`
after the land (`rg '^status:' plans/backlog/p-eiwz6yypdg-*.md`).

## Rollback
`git revert` the closing land; rows return to their earlier status with the commit.
