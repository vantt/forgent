# Phase 3: Overlap ordering: evidence that the row is superseded

Row: p-5iq6tnsjdl. Capability: `code:review` (read-only). Criterion 3 (core). Owning proof: the report; the row edit
itself lands in phase 9.

## Inputs
- `plans/discussions/ds-yf3vnbidi6*/DISCUSSION.md` (D1, §3 rows 1-3 and 8; owner answer q-gk3bt22wng).
- `plans/261126-2318-plan-footprint-overlap-warns/reports/integration.md` and
  `plans/261127-0143-widen-running-plan-footprint/reports/integration.md`.
- `plans/backlog/p-5iq6tnsjdl-*.md` (the row, with the owner's 2026-11-26 16:12 note).
- `changelog.d/README.md`, `git log -S'held-footprint-overlap'` and `-S'land.regenerate'`.

## Footprint
`plans/261208-1153-p2-small-faults-group3/reports/overlap-disposition.md`.

## Steps
1. Confirm on main: `held-footprint-overlap` is gone (`rg`), the plan check reports overlap as a warning, the widen verb
   exists, changelog fragments and `land.regenerate` exist.
2. Re-measure the one number D1 used, over merges since 2026-11-26: land conflicts on hand-written source, by file
   (`git merge-tree` replay as the discussion did). If conflicts on hand-written hot files are now frequent, say so
   with the count and name the row as still arguable; otherwise state it is not.
3. Write the report: what the row asked, what D1 settled and when, what delivered it, the fresh count, and the
   disposition `dropped` citing D1. The owner confirmed on 2026-12-08 (chat) to keep decision D1 and drop the row, so the
   disposition is decided, not proposed. The closing report offers the owner the way back (reopen with the count).

## Verify
The report exists and each claim names a command or a commit. Pass: a reader can check each line with one command.

## Rollback
Delete the report.
