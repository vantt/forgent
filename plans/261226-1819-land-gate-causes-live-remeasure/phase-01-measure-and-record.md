# Phase 1: Measure and record

Capability: code:test. Implements D1 to D4 of
`plans/discussions/ds-xxwsgasqkm-discover-p-ro7m75gfcx/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria, Approach and Facts.
- `measure-land-gate-causes.py` and `reports/fg-server2.txt` of this directory.
- The baseline: `plans/261218-1525-land-gate-failure-causes/reports/planner-261218-1525-land-gate-failed-causes.md`,
  section "Baseline for the re-measure".

## Files

- `plans/261218-1525-land-gate-failure-causes/reports/remeasure-live.md` (new)

## Steps

1. On fg-server, from the plan's worktree, run the script once and keep its output:

   ```bash
   main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
   python3 plans/261226-1819-land-gate-causes-live-remeasure/measure-land-gate-causes.py "$main"
   ```

   The first line must say `machine: fg-server`. On another machine write no report and raise:

   ```bash
   fgos supervisor raise --kind coordination-help --ref plan:261226-1819-land-gate-causes-live-remeasure --reason "this plan must run on fg-server, where its baseline was measured"
   ```

2. Write the report with these headings:
   - `## Output`: the whole output of step 1 in a code block, then that of `reports/fg-server2.txt` in a second one,
     named as another machine and not added to the first.
   - `## Conditions`: three lines that start with `red at tests:`, `test-flake-under-load:` and
     `verify-addon-digest-race:`. Each gives the baseline, the number now, and `below the baseline` or `not below`. For
     red at tests, compare the count with 5 and give the ratio beside it, because the two samples differ in size.
   - `## Red records`: copy the class of each red record from the output. For one that says `cannot tell`, say why: read
     its log if `log kept: yes`, otherwise say that nothing was kept. Where the output says `has the fixes: NO`, say that
     the record does not test the fixes.
   - `## Fixed causes`: the three `cause` lines and the number of logs read. A cause that was seen again is named with
     its log. Look at the `near signatures` too: a friction of the same cause may carry another name
     (`fgos friction list --json`).
   - `## What is left`: each group of failing tests that comes back, with the backlog row that owns it, found by the
     test's name with `rg -l "<test name>" plans/backlog`. Say that the rerun of Rust tests since 2026-12-25 hides some
     flakes.
3. For a group that no row owns, mail the secretary the test names, the commits and the number of records, and write
   "row asked of the secretary" in the report: `fgos mailbox send --to head:secretary-miu "<text>"`.

When the report is on `main`, the lead sets the phase and the plan `done` through `fgos backlog set`; the next checkpoint
closes the row.

## Verify

```bash
report=plans/261218-1525-land-gate-failure-causes/reports/remeasure-live.md
for line in 'machine: fg-server$' 'verify records: ' 'alone: ' 'cause text file busy: ' 'cause mailbox_body state root: ' \
  'cause addon digest race: ' 'red at tests: ' 'test-flake-under-load: ' 'verify-addon-digest-race: ' \
  '## Red records' '## What is left'; do
  grep -q "^$line" "$report" || { echo "missing: $line"; exit 1; }
done
test "$(grep -cE '^(red at tests|test-flake-under-load|verify-addon-digest-race): .+(below the baseline|not below)' "$report")" = 3
```

Pass: exit 0. No test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
