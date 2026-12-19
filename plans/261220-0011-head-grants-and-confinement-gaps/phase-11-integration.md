# Phase 11: Integration: combined gate and grant agreement

Capability: `code:test`.

## Inputs

- The plan branch with phases 01 to 10 merged.
- `test/live/head-grant-probe.live.mjs` (after phase 01).

## Footprint

`plans/261220-0011-head-grants-and-confinement-gaps/reports/**`.

## Steps

1. Refresh the plan branch against main (domain doctrine), then run the closing gate:
   `fgos release check --worktree <plan-branch worktree>`; record `noNewRed` and any trunk red with its owner.
2. For every verb touched (lead cleanup and push, `can-i`, probe verbs), run `FGOS_HEAD_PERSONA=<persona> fgos can-i
   <argv>` and compare with the table; write the table in `reports/grant-agreement.md`.
3. Land the plan branch with `fgos land --branch head-grants-and-confinement-gaps/plan`.
4. Closing report `reports/lead-<stamp>-closing-report.md`: criteria 6 and 14 are live-proof, owner supervisor:
   name them as one follow-up and ask the secretary to open the row; list it under `## Named debt` only if a core
   criterion was left.

## Verify

The closing gate answers `noNewRed: true`; `fgos coding plan check plans/261220-0011-head-grants-and-confinement-gaps`
passes.

## Rollback

Revert the land commit on main.
