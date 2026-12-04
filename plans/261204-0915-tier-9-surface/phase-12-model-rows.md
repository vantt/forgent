# Phase 12: The T9 model rows say what the code is

Hold lifted 2026-12-04 19:3x: tier-7 plan `261204-0552` is done (phase 3 included) and tier-8 phase 9 is on main.

Capability: `code:implement`. Wave 4, after phases 1-10 and 14. The lead lifts it, with a land that sets the row to `ready`,
once both have landed. Scan defects D-T9-5 (model half), D-T9-6 (paths half), the citation script's owner (D-T9-4,
after phase 9), the `knowledge-resolver.mjs` exception tiers 7 and 8 handed up.

## Inputs

- `plan.md` Outcome 12, criterion 13; the reports of phases 1-10 and of tier-7 phase 3 and tier-8 phase 9.
- `packages/component-authority/model/components.yaml`: `packaging-distribution` near 32-85 (paths lack `install.sh`,
  `scripts/install.ps1`, `scripts/fgos-shell-integration.sh`, `docs/platform/packaging-distribution/`);
  `fgos-gateway` near 1523-1545 (spec points at `herdr-web-dashboard/spec.md`); `learning-docs-registry` near 765-819
  (`src/report/knowledge-resolver.mjs` exception near 806-809, `stack: T8-delivery`).
- `packages/component-authority/model/contracts.yaml` near 160 and 481-538 ("path prefix did not cover" notes).
- `docs/platform/README.md` near 120-126 (portals of the retired areas `claude-plugin`, `decision-citation-drift`,
  `ui-spec`).
- `packages/component-authority/model/layers.yaml` near 132-161 (`coverage.roots`; read only).

## Files it may write

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/contracts.yaml`,
`test/architecture.test.mjs` (only if an existing assertion names a path this phase moves), `docs/platform/README.md`,
its report.

## Steps

1. `packaging-distribution` owns the three install scripts and its docs directory; drop the contract notes those paths
   now cover.
2. `fgos-gateway` points at the spec phase 11 left describing it.
3. `scripts/check-decision-citation-drift.mjs` is owned by the row that owns its helpers after phase 9 (`work-state`).
4. Keep the `knowledge-resolver.mjs` exception and rewrite its reason to the settled one: the file stays in
   `src/report/` because its only cross-tier caller (`src/state/cleanup-harness.mjs`) is T8 and moving it would add a
   Node file path to the baseline.
5. README: drop or mark the retired portals, pointing at the row that absorbed each.

## Verify

`node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`; `cargo test -p fgos-component-authority`.
Pass condition: criterion 13.

## Rollback

Revert the phase's merge commit.
