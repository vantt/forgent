# Phase 1: Measure the reconciliation set and drop closed rows' sections

Row: p-xwlnza4fsz (first step). Capability: `code:implement`. Owning proof: `scripts/check-backlog-reconciliation.mjs` run against the tree; its behavior stays owned by `test/scripts/doc-health.test.mjs` (unchanged).

## Inputs
- `scripts/check-backlog-reconciliation.mjs` (the rule; read, never edit).
- `docs/history/backlog-execution-reconciliation/RECONCILIATION.md` (34 sections; `### <id> — verdict: <v>` headings).
- `plans/backlog/p-xwlnza4fsz-*.md`.
- Plan-time measure (a15dbd8624): 226 proposed rows, 222 problems = 207 no section + 8 sections of `dropped` rows + 7 of `done` rows.

## Footprint
`docs/history/backlog-execution-reconciliation/RECONCILIATION.md`,
`plans/261208-1153-p1-stability-and-ci-group2/reports/recon-measure.md`,
`plans/261208-1153-p1-stability-and-ci-group2/reports/recon-ids.txt`.

## Steps
1. Run `node scripts/check-backlog-reconciliation.mjs > $TMPDIR/recon.txt 2>&1` from the phase worktree (after merging current main). Record the real count (proposed rows, problems by kind) in `reports/recon-measure.md`; the 277 and 278 figures on the row are stale.
2. Remove from `RECONCILIATION.md` every section the check lists as `reconciled in RECONCILIATION.md but item ... has status "done"|"dropped"`. The sections stay in git history; do not rewrite them elsewhere. Also fix the document's summary line ("31 proposed rows: ...") so it counts what the document now holds, or states that counts live in the check output.
3. Write `reports/recon-ids.txt`: one line per proposed row without a section, `<created>\t<id>\t<area>\t<title>`, sorted by created then id, excluding the five rows other phases of this plan close (p-h4iivn52op, p-hmgeirtvfb, p-auypprszfz, p-jiiyn2oteu, p-24dxhwq7zr) and p-xwlnza4fsz itself. Under the table in the measure report, cut the list into five consecutive slices of equal length and name each slice's first and last line number; phases 7 to 11 take slices 1 to 5.
4. Do not edit the check or its test.

## Verify
`node scripts/check-backlog-reconciliation.mjs` now fails only with "has no section" lines, and their count equals the ids in `recon-ids.txt` plus the five excluded rows plus p-xwlnza4fsz. `node --test test/scripts/doc-health.test.mjs` passes.

## Rollback
`git checkout -- docs/history/backlog-execution-reconciliation/RECONCILIATION.md` and delete the two report files.
