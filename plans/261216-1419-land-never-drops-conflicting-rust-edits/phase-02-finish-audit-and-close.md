# Phase 2: Finish the audit and close

## Inputs

- [reports/planner-261216-1419-dropped-edit-audit.md](reports/planner-261216-1419-dropped-edit-audit.md): findings up to
  `d9cf4aa606`, method and limits.
- `reports/audit-dropped-edits.py`: the read-only script that produced them.
- Phase 1 landed on main.

## Files it may write

`reports/` in this plan directory.

## Steps

1. Make a scratch clone outside the repository, because the replay writes Git objects:
   `git clone --shared --no-checkout --branch main . <scratch>`.
2. Run `python3 reports/audit-dropped-edits.py <scratch> d9cf4aa606..main`. Read every entry where `result_equals` is not
   empty and the lost-line count of the other parent is above zero, and every entry with `trunk: true`.
3. Run the script once more with `--since=2026-12-08T00:00:00+07:00 d9cf4aa606` and review the files where
   `result_equals` is empty and a lost-line count is above zero (10 files on 2026-12-16).
4. Give each dropped edit a disposition. Check main by behaviour, not by searching for the same text: a fix may have
   been rewritten. Either name the commit that replaced it, or open a row with `fgos backlog add --input -` and link it
   to `p-2sckfs43kh` with `--discovered-from`.
5. Confirm the two replacements named in the planner's report by running the tests it lists.
6. Write the closing report in `reports/`: the final commit audited, totals, dispositions, the measured regeneration
   time, and criterion 8 as one named follow-up owned by the supervisor. Ask the secretary to open its row.
7. Mail the secretary the findings in at most ten lines with the report's path.

## Verify

- The script exits 0 and its merge count matches `git rev-list --merges --count d9cf4aa606..main`, less any merge it
  names as skipped.
- `node scripts/plan-contract-check.mjs --plan plans/261216-1419-land-never-drops-conflicting-rust-edits`

Pass: every dropped edit has a disposition, and the mail was recorded.

## Rollback

Reports only: revert the commit.
