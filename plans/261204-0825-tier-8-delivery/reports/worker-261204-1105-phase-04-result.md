# Phase 4 result: contract check flags done sources

Scope change honoured: step 1 (acked-question read) skipped, it belongs to tier 9. Steps 2-4 done.

## What changed

- `scripts/plan-contract-check.mjs`: new `doneBacklogRows(source, backlogDir)`; `checkPlanDir` calls it for a `ready` plan and adds
  `source cites backlog row <id>, which is already done` per done row. Backlog dir is `<plansRoot>/backlog`; a missing dir or
  row names nothing. No new host flag, no new file.
- `test/scripts/plan-contract-check.test.mjs`: one test: a done row is flagged by id; an open row, a `running` plan and a plan
  with no backlog directory are not.

## Test output

`node --test test/scripts/plan-contract-check.test.mjs`: tests 48, pass 48, fail 0.
`node scripts/plan-contract-check.mjs --plan plans/261204-0825-tier-8-delivery`: `ok` (overlap warnings only, as expected).

## p-pijh7txeft and p-qvgaqip4tj

- p-pijh7txeft (`blockedBy` ignored by overlap test): **stale, close**. Overlap is a warning only (never an error), so no `ready`
  plan is refused. `core/skills/_shared/plan-contract.md` (lines 167-169) says `blockedBy` is for a real ordering, never a
  workaround for a shared file, so the row's "Done when" contradicts the settled contract. No code change.
- p-qvgaqip4tj (regenerated file counted as clash): **stale as a refusal, close**. The clash is now a warning, never an error.
  The warning can still name a regenerated file when `land.regenerate` lists one; `core/config-standard/land.yaml` default is
  `regenerate: null` and this worktree has no `.fgos/config.yaml`, so I could not confirm the live list. Fixing the noise needs
  a config read in the script, not a one-line change, so I left it. If the owner wants the noise gone, that is a new row.

## Review fix: backlog row status read through the YAML door

`doneBacklogRows` in `scripts/plan-contract-check.mjs` now reads a row's `status` with `readFrontmatter` instead of a hand-written
regex. A missing directory or row names none; a row whose frontmatter the YAML door refuses is not counted as done. The test file
gained one case proving the unreadable-row behaviour.

## Not done

Step 1 (acked questions via `--all`, report a failed read) is skipped by instruction; the current code still calls `--acked`.
