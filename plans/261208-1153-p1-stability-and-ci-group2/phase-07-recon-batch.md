# Phases 7 to 11: Reconcile one batch of proposed rows

Row: p-xwlnza4fsz. Capability: `code:review` (read-only). The batch number N (1 to 5) is the phase id minus 6. Owning proof: the section rules in `scripts/check-backlog-reconciliation.mjs` (shape) and the evidence cited in the fragment (a reviewer re-reads it).

## Inputs
- `plans/261208-1153-p1-stability-and-ci-group2/reports/recon-ids.txt` and the slice table in `reports/recon-measure.md`: take slice N.
- Each row file `plans/backlog/<id>-*.md` (Why, Done when, Notes).
- `docs/history/backlog-execution-reconciliation/RECONCILIATION.md` header: the four verdicts and the evidence each needs.
- The current tree: `rg`, `git log -S'<symbol>'`, specs under `docs/platform/`.

## Footprint
`plans/261208-1153-p1-stability-and-ci-group2/reports/recon-batch-N.md` only. This phase reads rows and code and writes nothing else; it never edits a row file or `RECONCILIATION.md`.

## Steps
For each id in the slice, in file order:
1. Read the row. Find what already exists on main for its Done when (search the symbol, the spec, the verb; check the prior art with `git log -S`). Read the code, not a state field or an earlier report.
2. Decide, and write one entry to `recon-batch-N.md`:
   - **fixed on main** (all of Done when holds): `CLOSE <id> | <commit sha> | <path:line> | <one-line proof>`.
   - **partly fixed**: if the row has a `tsk-*` item id, emit a ready section `### <id> — verdict: partial` with the item id, a `path:line`, and what remains. If it has none, emit `### <id> — verdict: open` whose first body line starts `Partly addressed: <what, sha>; remainder: <what>.`
   - **mechanism gone** (`stale`): section `### <id> — verdict: stale` with a `path:line` or sha showing the mechanism is absent.
   - **nothing addresses it**: `### <id> — verdict: open`, plus one line saying what was searched.
3. Never mark `resolved` without a `tsk-*` id: a row that is resolved is a CLOSE entry instead. Never invent an id, sha or line number; if unsure, the verdict is `open`.
4. End the file with counts per verdict and the list of rows needing an owner decision (rule or priority doubts), without asking.

## Verify
Every id of slice N appears exactly once in `recon-batch-N.md`; every `### ` heading matches `### <id> — verdict: <resolved|partial|open|stale>`; every `partial` has a `tsk-*` id and a `path:line`; every `stale` has a `path:line` or sha; every `CLOSE` line has a sha and a `path:line`. Spot-check three CLOSE entries by re-reading their cited line.

## Rollback
Delete the fragment; nothing else changed.
