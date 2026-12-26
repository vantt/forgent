# Phase 1: Measure and record

Capability: code:test. Implements D1 to D5 of
`plans/discussions/ds-kzmehkk7ru-discover-p-cxqcfeuzog/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria, Approach and Facts.
- `measure-iron-law-after.py` of this directory. It reads the main checkout and writes nothing.
- `plans/261218-1217-iron-law-refusal-from-facts/plan.md`, criterion 6 and D4, and its
  `reports/measure-261218-1217-iron-law-before.md`.

## Files

- `plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md` (new)

## Steps

1. On fg-server2, from the plan's worktree, run the script against the main checkout and keep its output:

   ```bash
   main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
   python3 plans/261226-1305-iron-law-after-measure/measure-iron-law-after.py "$main"
   ```

   If it reports `land tickets in the window: 0`, this is the wrong machine: write no report and raise
   `fgos supervisor raise --kind coordination-help --ref plan:261226-1305-iron-law-after-measure --reason "the window's tickets are on fg-server2"`.
2. Read every file it lists as `inside` or `unplaced` around the refusal code. A refusal is the land's own answer to a
   `fgos land` call; a quote of a doc, a diff or source is not. Write one line per file saying which it is.
3. Read each closing note it lists. For each, note whether it was written before or after the activation, and quote a
   failing line from before the change and the passing line after it, or write "none". A red caused by the environment
   or by load is not a failing line of the change. A note whose phase changes no behaviour is marked "no behaviour
   change". Name the plans without a note.
4. Write the report: the date and machine of the run, the whole script output in a code block, how the start and the
   chain were found (from the plan's Approach), the readings of steps 2 and 3, and one line per acceptance criterion.
   It holds these lines, with the measured numbers:

   ```text
   window: 80 commits, <first> to <last>, ...
   class met: <n> of 80 (<x> percent)
   refused iron-law-unacknowledged: <n> of 80
   merge consent: <unchanged or changed, and what shows it>
   hand-back notes: <n> read, <n> with a failing and a passing line
   ```

5. If a refusal is found, criterion 4 applies. Land the report, leave the plan running and the row open, change no
   code, and raise as in step 1 with `--reason "a land was refused iron-law-unacknowledged after the removal"`.
6. If a note of a behaviour change written after the activation lacks the lines, mail the secretary once with the
   counts and the report's path: `fgos mailbox send --to head:secretary-miu "<text>"`. The plan goes on.

When the report is on `main` and no refusal was found, the lead sets the phase and the plan `done` through
`fgos backlog set`; the next checkpoint closes the row.

## Verify

```bash
report=plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md
for line in '^window: 80 commits' '^class met: [0-9]+ of 80' '^refused iron-law-unacknowledged: 0 of 80' '^merge consent: ' '^hand-back notes: [0-9]+ read'; do
  grep -qE "$line" "$report" || { echo "missing: $line"; exit 1; }
done
```

Pass: exit 0. It is red when a refusal was found, as it should be. No test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
