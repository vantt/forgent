# Phase 10: Integration: spec, changelog, combined gate

Row: p-ma642qgxb6. Capability: `code:test`. Decisions: D1-D5.

## Inputs

- The plan branch with phases 01-09 merged; every phase result.
- `docs/platform/work-state/spec.md` (relations, `ready`, decision history), `changelog.d/README.md`.

## Footprint

`docs/platform/work-state/spec.md`, `changelog.d/261220-1731-backlog-typed-edges.md`,
`plans/261220-1731-backlog-meaning-graph/reports/integration.md`.

## Steps

1. Spec: state the relation kinds, the proposed state and who keeps it (D3), that `ready` reads held `dependsOn` and
   `waitsFor`, the `suggest` and `health` queries and `related` at add; add D1-D5 to the decision history with the
   discussion as source (documentation write door: `fgos doc locate` first).
2. Changelog fragment for the user-visible flags and queries.
3. Run the closing gate on the plan-branch worktree (Host steps) and write `reports/integration.md` with `noNewRed`,
   the named debt (criteria 9 and 10 if not met, each naming `p-ma642qgxb6`) and the live-proof follow-up
   (criterion 8).

## Verify

`fgos release check --worktree <plan-branch worktree>` reports `noNewRed: true`. Pass: that, plus every phase's own
verify green on the combined tree.

## Rollback

Revert the plan branch's land commit.
