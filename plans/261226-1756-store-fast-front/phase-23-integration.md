# Phase 23: Integration and evidence

Capability: `code:test`. Decisions: all acceptance criteria.

## Inputs
- `plan.md` acceptance criteria; the merged plan branch; discussion §3 `{#red-team}` and §6.11.

## Files
The phase's footprint in `plan.md`.

## Steps
1. On the merged tree run every proof a criterion names, and write result, command and commit per criterion in
   `reports/acceptance.md`.
2. Write `reports/red-team-coverage.md`: each finding, its test, and that the test goes red when the fix is removed.
3. Write `reports/rows-evidence.md`: each row of §6.11, its evidence or what remains.
4. Upgrade a project of the previous release in a scratch directory: conversion, normal verbs, a push, a carried
   commit, a link-only event, the way back, previous release.
5. Run the three-machine world with the previous release on one machine, before and after its upgrade.
6. Repeat the measurements of criteria 1, 15 and 16 with the shipped code on the scratch copy of real data.
7. Compare the public surface with the table in `plan.md` and explain each difference.
   Check every row of `reports/boundary-map.md`: moved, with the file and line it is at now.
8. Write the closing report with the follow-up table and `## Named debt`.

## Verify
`fgos coding verify --base main --worktree <plan worktree>` answers `passed`. Pass also needs a result for every criterion except
the live half of 8. Then land point six.

## Rollback
The table "Risks and rollback" in `plan.md`.
