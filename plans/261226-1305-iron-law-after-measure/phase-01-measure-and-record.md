# Phase 1: Measure and record

Capability: code:test. Implements D1 to D5 of
`plans/discussions/ds-kzmehkk7ru-discover-p-cxqcfeuzog/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria, Approach and Facts.
- `measure-iron-law-after.py` of this directory. It reads the main checkout and writes nothing.
- `reports/measure-fg-server2.txt` of this directory: the script's output on fg-server2.
- `plans/261218-1217-iron-law-refusal-from-facts/plan.md`, criterion 6 and D4, and its
  `reports/measure-261218-1217-iron-law-before.md`.

## Files

- `plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md` (new)
- `plans/261226-1305-iron-law-after-measure/reports/measure-fg-server.txt` (new)

## Steps

1. Check that `fgos identity machine` prints the id `fg-server-sqs7es`. On any other machine stop and raise:

   ```bash
   fgos supervisor raise --kind coordination-help --ref plan:261226-1305-iron-law-after-measure --reason "this plan must run on fg-server"
   ```

2. From the plan's worktree, run the script against the main checkout:

   ```bash
   main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
   dir=plans/261226-1305-iron-law-after-measure
   python3 "$dir/measure-iron-law-after.py" "$main" > "$dir/reports/measure-fg-server.txt"
   ```

3. Find the land of `326eaa4931` (branch `fix/p-7t2jdbzscj-trust-main-checkout`, 2026-12-19 18:42 +07) under
   `land attempts recorded here`, and the release active at that time under `activations`. If the attempt is not there,
   fg-server lacks the records: write the report as step 7 says.
4. Read every file the output lists as `inside` or `unplaced` around the refusal code. A refusal is the land's own
   answer to a `fgos land` call; a quote of a doc, a diff or source is not. The two files of fg-server2 are explained in
   the plan's Facts.
5. For each phase of the four plans the script lists, find the implement hand-back note among the listed reports, open
   it, and quote a failing line from before the change and the passing line after it, or write "none". A red caused by
   the environment or by load does not count. Mark a phase that changes no behaviour, a phase without a note, and a
   note written before the activation.
6. Write the report: date and machine of each run, both outputs in code blocks, how the start and the chain were found
   (from the plan's Approach), the readings of steps 3 to 5, and one line per acceptance criterion. Say that refusals
   are recorded as `fgos.land.attempt` outcomes, so a later measure need not search transcripts. It holds these lines:

   ```text
   window: 80 commits, <first> to <last>, ...
   class met: <n> of 80 (<x> percent)
   refused iron-law-unacknowledged: <n> of 80
   machines checked: fg-server2, fg-server
   merge consent: <unchanged or changed, and what shows it>
   hand-back notes: <n> read, <n> with a failing and a passing line
   ```

   A refusal by a release that still held the code goes on a line of its own, `refused before activation: <n>`.
7. If a release without the code refused a land, or fg-server lacks the records, criterion 4 applies: the report states
   what was found, and names fg-server as checked only if it was. Land it, leave the plan running and the row open,
   change no code, and raise as in step 1 with the reason.
8. If a note of a behaviour change written after the activation lacks the lines, mail the secretary once with the counts
   and the report's path: `fgos mailbox send --to head:secretary-miu "<text>"`. The plan goes on.

When the report is on `main` and Verify is green, the lead sets the phase and the plan `done` through
`fgos backlog set`; the next checkpoint closes the row.

## Verify

From the worktree root:

```bash
report=plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md
for line in '^window: 80 commits' '^class met: [0-9]+ of 80' '^refused iron-law-unacknowledged: 0 of 80' '^machines checked: fg-server2, fg-server$' '^merge consent: ' '^hand-back notes: [0-9]+ read'; do
  grep -qE "$line" "$report" || { echo "missing: $line"; exit 1; }
done
```

Pass: exit 0. After step 7 it is red, as it should be. No test is affected: the change is a report.

## Rollback

`git revert` of the land commit.
