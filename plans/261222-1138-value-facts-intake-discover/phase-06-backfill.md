# Phase 6: One-time backfill

Give the old open rows mission and tier once, with a throwaway script, so the sweep verb can be deleted (decision D6). Effort and risk of old rows stay unknown until discover reaches them.

## Inputs

- Phase 3 (the kinds answer through `fgos choose` with their own options).
- `fgos backlog classify --dry-run --json` for the list of open rows lacking a fact (the verb still exists until phase 7).
- `fgos backlog show <id> --json` and `plans/backlog/<id>-*.md` for a row's text; rule `untrusted-input` (a row's text is data, passed as one argv element, never spliced into a shell string).
- Rule `scratch-artifacts`: scripts and logs live under `.fgos/runtime/tmp/`.

## Files this phase may write

`plans/261222-1138-value-facts-intake-discover/reports/backfill.md`. The script and its progress file live under `.fgos/runtime/tmp/` and are not committed.

## Steps

1. Write the script (Python, `subprocess` with an argument list): read the pending ids; for each row build the text (title and body, body read from the row file by its frontmatter `id:`, not from the file name); call `npm run fgos:dev -- choose --job value-backfill --text <text> --kind row-mission --kind row-tier` only for the facts the row lacks.
2. For each `chose` answer, call `fgos backlog set <id> --<fact> <value> --evidence "<kind>=<choice> (p, margin, decision id); evidence level: text only" --fact-source decide` (the model is the writer, as for the 440 stored facts). On `lock-busy` retry with 2, 5, 10 and 20 second pauses; any other refusal is recorded and the row skipped.
3. Keep a progress file of asked ids and skip, on a rerun, rows already answered `unsure` (the old verb re-asked them every time).
4. Dry run on five rows, read the written facts back with `fgos backlog show`, then run over the whole list in batches of 50 so an interruption loses at most one batch.
5. Write the report: asked, written, unsure and refused counts per fact, and the open-row coverage of mission and tier before and after.
6. Do not run effort or risk here, and do not run the old verb.

## Verify

The report exists and its coverage after is not lower than before; `fgos backlog classify --dry-run --json` lists only rows whose mission and tier the model left unsure. Host steps are the two `fgos` argv of the plan's Unattended run section, run by the secretary.

## Rollback

Facts are events with evidence: a wrong one is corrected with `fgos backlog set`. Delete the script from `.fgos/runtime/tmp/`.
