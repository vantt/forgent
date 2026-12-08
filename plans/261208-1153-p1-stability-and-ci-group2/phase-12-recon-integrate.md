# Phase 12: Merge the fragments, close fixed rows, run the check

Row: p-xwlnza4fsz. Capability: `code:implement`. Owning proof: `node scripts/check-backlog-reconciliation.mjs` (exit 0) and `node --test test/scripts/doc-health.test.mjs`.

## Inputs
- `reports/recon-batch-1.md` to `recon-batch-5.md`, `reports/recon-measure.md`.
- The merged branches of phases 2 to 6 (the rows they closed are no longer `proposed`).
- `docs/history/backlog-execution-reconciliation/RECONCILIATION.md`, `plans/backlog/*.md`.

## Footprint
`docs/history/backlog-execution-reconciliation/RECONCILIATION.md`, `plans/backlog/p-*.md` (status and Notes lines of rows only; `plans/backlog.md` is regenerated at land, never edited).

## Steps
1. Merge current main into the phase branch and the branches of phases 1 to 6.
2. For every `CLOSE` line: set the row's `status: done` and append to its Notes `Closed by reconciliation: <sha>, <path:line>.` Skip a row that is already not proposed.
3. Append every ready section from the five fragments to `RECONCILIATION.md`, ordered by id, one `###` heading each; update the document's summary counts or its pointer to the check output. Remove the sections of any row that step 2 or a wave 1 phase closed.
4. Run the check. For each remaining "has no section" line (rows added to main since phase 1, rows a wave 1 phase left proposed such as p-24dxhwq7zr, and p-xwlnza4fsz itself if still proposed) reconcile it by the batch rules in `phase-07-recon-batch.md`, directly. Close p-xwlnza4fsz last and run the check again.
5. Collect the closing report data: rows closed, counts per verdict, rows recorded `open` with a `Partly addressed:` line (criterion 9), and the owner ideas of the plan.

## Verify
`node scripts/check-backlog-reconciliation.mjs` prints `OK: all N proposed PBI rows reconciled with evidence.`; `node --test test/scripts/doc-health.test.mjs` passes; `git diff --stat` shows only `RECONCILIATION.md` and row files under `plans/backlog/` plus the reports.

## Rollback
Revert the phase branch; every change is a text edit in tracked files.
