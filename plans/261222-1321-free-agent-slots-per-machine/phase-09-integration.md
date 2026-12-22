# Phase 9: Integration

Prove the combined tree on the plan branch, then land once.

## Inputs

- `plan.md` (criteria, host steps, risks), the return notes of phases 1 to 8.
- `domains/coding/AGENTS.md` "Pre-land verification".

## Files this phase may write

`plans/261222-1321-free-agent-slots-per-machine/reports/phase-09-integration.md`

## Steps

1. Rebase the plan branch on the target, run the project's regenerate command, commit what it changed.
2. Read the combined diff for what no single phase sees: every start door asks the pool once; no caller still reads
   `workerSlots.ceiling` as the machine's limit while a level is measured; no text still says a lead takes no lane
   (`rg -n "a lead and a nested dispatch take none|a head session and a nested dispatch" core docs/platform packages`).
3. Check that no path waits for a seat while it holds `lane-door`. Run `fgos coding verify --base <target>`, then the closing gate `fgos release check --worktree <path>`; the answer
   that counts is `noNewRed`.
4. Write the report: each criterion with its proof (test name and result), skipped tests, and red that was already on
   the branch point.
5. Land `fgos land free-agent-slots-per-machine/plan`.
6. In the closing report, name the live proof of criterion 10 as one follow-up owned by the supervisor, due 24 hours
   after activation, with its two checks (`fgos slots --json` shows a level change after activation; a hint to a machine
   publishing 0 was claimed by the other; a confined worker's test run
   appears in `<stateRoot>/capacity/runs.jsonl`). Ask that the release be activated on both machines close together (F6).
   List criteria 8 and 9 under `## Named debt` if unmet, each naming the source row `p-ylxxt3ehx3`, and add that row to
   `keepOpen` before `done`.

## Verify

`fgos coding verify --base <target>` is green and `fgos release check --worktree <path>` answers `noNewRed`.

## Rollback

Before the land: nothing outside the branch changed. After it: the single revert described in `plan.md`.
