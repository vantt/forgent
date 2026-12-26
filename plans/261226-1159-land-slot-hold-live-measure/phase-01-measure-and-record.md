# Phase 1: Measure and record

Capability: code:test. Implements D1 to D4 of
`plans/discussions/ds-zsgdjb62tv-discover-p-kw5cgkevvt/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria, Approach and Facts.
- `measure-land-slot.py` of this directory. It reads the main checkout and writes nothing.

## Files

- `plans/261226-1159-land-slot-hold-live-measure/reports/land-slot-hold.md` (new)

## Steps

1. On fg-server2, from the plan's worktree, run the script against the main checkout, where the tickets are:

   ```bash
   python3 plans/261226-1159-land-slot-hold-live-measure/measure-land-slot.py /home/vantt/projects/forgent
   ```

   Take its judged land as it is, whatever the number. Do not run again to get another land.
2. Check the judged land by hand once: `git diff --name-only <mainSha>^1 <mainSha>` lists Rust files, and the ticket file
   the script names holds the same `slotHeldMs` and step names.
3. Write the report, at most 40 lines: the date of the run, the `judged:` block, the `steps:`, `AC1-live:` and `all:`
   lines, and one line per criterion.
4. If the script says `AC1-live: NOT met`, open one backlog row with `fgos backlog add --input -` that gives the measured
   land and the spread, and name its id in the report. Change no code.
5. If it says `no land to judge`, write no report and raise
   `fgos supervisor raise --kind coordination-help --ref plan:261226-1159-land-slot-hold-live-measure --reason "no land ticket to judge on this machine"`.

When the report is on `main`, the lead sets the phase and the plan `done` through `fgos backlog set`; the next checkpoint
closes the row.

## Verify

```bash
grep -E 'slotHeldMs|sourceRevision|^AC1-live|^steps:|^all:' plans/261226-1159-land-slot-hold-live-measure/reports/land-slot-hold.md
```

Prints all five, equal to the script's output of step 1. No test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
