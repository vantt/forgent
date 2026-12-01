# Phase 4: Specs, changelog and the full gate

Capability: `code:implement` for the docs; the full gate is the lead's host step. Acceptance criterion 5 of
`plan.md`; integration phase.

## Inputs

- `plan.md` of this plan and the landed commits of phases 1-3.
- `docs/platform/supervision/spec.md`: the row "Land onto a dirty main checkout" (around line 211) and the land
  gate text that names the plan contract check.
- `changelog.d/README.md` (fragment scheme).

## Files it may write

- `docs/platform/supervision/spec.md`
- `changelog.d/261201-1240-land-judges-only-what-it-writes.md`
- `plans/261201-1240-land-judges-only-what-it-writes/reports/**`

## Steps

1. Find the owning units with `fgos doc locate` (documentation write door) and grow them; create no new doc.
2. `docs/platform/supervision/spec.md`: a branch land counts as dirty only the paths its commit writes; the
   plan contract check at the land gate warns on a legacy plan and fails only a legacy status; a land that drops
   the plan-v1 marker is refused `plan-contract-marker-removed`; the land regenerates `rules.json` (link the
   agent-context-engine spec, do not copy it).
3. One `changelog.d/` fragment: the three refusals that no longer happen and the one new refusal.
4. Merge the phase branches into the integration worktree and run the full gate (host step:
   `fgos release check --worktree <path>`, lead).
5. Write the closing report under `reports/` with the commit of each phase and the gate result.

## Verification

`fgos release check --worktree <path>` passes on the integrated tree (`npm test` and `cargo test --workspace`
green), and `node scripts/plan-contract-check.mjs --all` reports no new failing plan.

## Rollback

Revert this phase's squash commit; the earlier phases stand on their own.
