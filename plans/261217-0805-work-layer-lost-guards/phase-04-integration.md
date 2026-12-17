# Phase 4: integration

## Inputs
- `plan.md`; the three phase commits.

## Footprint
See the phase table in `plan.md`, row 4.

## Steps
1. `changelog.d/261217-0913-work-layer-lost-guards.md`.
2. Regenerate generated files: `node scripts/git-one-door-scan.mjs --write-census`, authority views, `npm run build:skills`.
3. Run the whole gate (acceptance criterion 8); rerun a known load flake alone before calling it red.
4. Closing report in `reports/` with commits, suites, named debt and host steps.

## Verify
Acceptance criterion 8 of `plan.md`.

## Rollback
`git revert` the phase commit.
