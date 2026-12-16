# Phase 4b: Delete four dead knowledge routes and nine sub-verbs

Layer: T9 report. Size: 0.5 agent session(s). Depends on: 0. Wave 11.

Retires: 4 routes + 9 sub-verbs; Node ~600 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §2, §4 T9-2
- src/report/{knowledge-projection,authoritative-match}.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/report/knowledge-projection.mjs`
- `src/report/authoritative-match.mjs`
- `src/cli/command-registry.mjs`
- `bin/fgos.mjs`
- `docs/doc-registry.md`
- `docs/doc-registry.json`
- `test/report/knowledge-lints.test.mjs`
- `test/report/authoritative-match.test.mjs`
- `test/cli/knowledge-deprecation.test.mjs`
- `test/skills/knowledge-canary.test.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-4b.md`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `test/architecture.test.mjs`

## Steps

1. Delete the routes `compound`, `doc-sources`, `authoritative-match`, `doc-registry`, the six `doc` lifecycle sub-verbs and the three `topic` sub-verbs (bin arms, registry entries).
2. Run `node scripts/export-command-selectors.mjs`; update `ARM_STATIC_IMPORTS` in `test/architecture.test.mjs` for the removed bin imports.
3. Delete `knowledge-projection.mjs`; keep `findDuplicateAuthoritativeClaims` in `authoritative-match.mjs`. Leave the now-unused writer exports in `src/state/store.mjs` (a gate plan file) to 5m.
4. Retire `docs/doc-registry.{md,json}` through the doc door; old events of the removed kinds still fold.
5. Retire the matching tests (behaviour removed, say so in the commit); one `changelog.d/261214-2000-harden-<phase>.md` fragment naming each removed verb.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- run-one `test/report/knowledge-lints.test.mjs test/skills/knowledge-canary.test.mjs test/cli/fgos-manifest.test.mjs`
- `cargo test -p fgos routing` and `cargo test -p fgos help`
- `node scripts/doc-health.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
