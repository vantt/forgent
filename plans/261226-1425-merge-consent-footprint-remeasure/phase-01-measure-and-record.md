# Phase 1: Measure and record

Capability: code:test. Implements D1 to D3 of
`plans/discussions/ds-4ovm2ctfy2-discover-p-ieorhtfdmv/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria, Approach and Facts.
- `measure-merge-consent.py` of this directory. It reads the main checkout and writes nothing.

## Files

- `plans/261218-1049-merge-consent-plan-footprint/reports/remeasure-merge-consent-80-commits.md` (new)

## Steps

1. Run the document search once and keep its answer, even a failed one:

   ```bash
   fgos doc locate --draft 'merge consent plan footprint'
   ```

2. From the plan's worktree, run the script once against the main checkout and keep its output:

   ```bash
   main="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
   python3 plans/261226-1425-merge-consent-footprint-remeasure/measure-merge-consent.py "$main"
   ```

   The `before:`, `window:`, `window lands:` and `all branch lands` lines must equal the plan's Facts, because the window is past. If one
   differs, write no report, because this machine may lack records of the other one, and raise it with that line:
   `fgos supervisor raise --kind coordination-help --ref plan:261226-1425-merge-consent-footprint-remeasure --reason "<line>"`.
   The last line may have grown.
3. Write the report: the date and machine of the run; the window and why it starts there; the whole output of step 2 in a
   code block; then in plain words the before and after number of high commits, how many lands asked, how many ran under
   `approved-scope`, how many commits have no consent record, and the count since the activation as a separate number.
   Give the share of lands that asked. Count lands, not questions: one branch was asked twice. The later number counts
   consents granted, not lands. Under the heading `Why none used approved-scope` and the heading `Commits with no record`,
   give the reasons in the plan's Facts, and mark the second as an inference. Say that a land made on fg-server early in the window may still have run the old rule.
4. Under the heading `Document search`, quote the answer of step 1 and say whether it returns
   `docs/platform/human-gate/spec.md`. If it gave no list of documents, write `not proven` with the reason, name it under
   `## Named debt` in the closing report, and mail the secretary for a new backlog row:
   `fgos mailbox send --to head:secretary-miu "<text>"`.

When the report is on `main`, the lead sets the phase and the plan `done` through `fgos backlog set`; the next checkpoint
closes the row.

## Verify

```bash
report=plans/261218-1049-merge-consent-plan-footprint/reports/remeasure-merge-consent-80-commits.md
for line in '^before: 20 of 80 ' '^window: 13 of 80 ' '^window lands: 3 asked, 0 ran under approved-scope; 10 ' '^all branch lands in the window: 11' '^high merge consents granted since' 'Why none used approved-scope' 'Commits with no record' 'Document search'; do
  grep -qE "$line" "$report" || { echo "missing: $line"; exit 1; }
done
```

Pass: exit 0. No test is affected: the change is one report.

## Rollback

`git revert` of the land commit.
