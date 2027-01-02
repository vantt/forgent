# Phase 1: Measure and record

Capability: code:test. Implements D1 to D4 of
`plans/discussions/ds-zsgdjb62tv-discover-p-kw5cgkevvt/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria, Approach and Facts.
- `measure-land-slot.py` of this directory. It reads the main checkout and writes nothing.

## Files

- `plans/261226-1159-land-slot-hold-live-measure/reports/land-slot-hold.md` (new)

## Steps

1. From the plan's worktree, run the script once against the main checkout, where the tickets are, and keep its output:

   ```bash
   main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
   python3 plans/261226-1159-land-slot-hold-live-measure/measure-land-slot.py "$main"
   ```

   Take its judged land as it is, whatever the number. Do not run it again to get another land.
2. Check the judged land by hand once: `git diff --name-only <mainSha>^1 <mainSha>` lists Rust files, and the ticket file
   the script names holds the same `slotHeldMs` and step names.
3. Write the report: the date and the machine of the run, the release active at the run (`artifactDigest` in
   `.fgos/installation/activation.json` of the main checkout) beside the one that ran the judged land, the whole output of step 1 in a code block, and one line per
   criterion.
4. If `steps:` says `NOT transaction steps only`, criterion 2 is not met and Verify is red as it should be. Land the
   report, leave the plan running and the row open, change no code, and raise:

   ```bash
   fgos supervisor raise --kind coordination-help --ref plan:261226-1159-land-slot-hold-live-measure --reason "a live land names a non-transaction step"
   ```

5. If only the time misses the bar, the report says `AC1-live: NOT met` and the plan goes on. Mail the secretary for a
   backlog row with the judged land and both spread lines: `fgos mailbox send --to head:secretary-miu "<text>"`.
6. If the script ends with `no land to judge`, write no report and raise as in step 4 with
   `--reason "no land ticket to judge on this machine"`.

When the report is on `main` and criterion 2 is met, the lead sets the phase and the plan `done` through
`fgos backlog set`; the next checkpoint closes the row.

## Verify

```bash
report=plans/261226-1159-land-slot-hold-live-measure/reports/land-slot-hold.md
for line in '"slotHeldMs"' '"sourceRevision"' '^with a ticket:' '^every land:' '^steps: transaction steps only' '^AC1-live:'; do
  grep -qE "$line" "$report" || { echo "missing: $line"; exit 1; }
done
```

Pass: exit 0. No test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
