# Phase 4d: Delete dead setup, convention and identity files

Layer: T9 setup. Size: 0.5 agent session(s). Depends on: 0. Wave 13.

Retires: Node ~500 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §1 src/setup, §4 T9-4

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/setup/checks.mjs`
- `src/setup/mailbox-limits.mjs`
- `src/setup/registrations.mjs`
- `src/convention/seat-id.mjs`
- `src/convention/convention-client.mjs`
- `src/identity/directory-store.mjs`
- `scripts/doc-health.mjs`
- `scripts/convention-conformance.mjs`
- `packages/event-store/contracts/consumers.v1.json`
- `packages/component-authority/model/doors/global-fgos-path-cache.yaml`
- `test/setup/`
- `test/scripts/doc-health.test.mjs`
- `test/convention/`
- `test/identity/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `packages/component-authority/model/doors/node-rows-bridge.yaml`
- `packages/component-authority/model/doors/doctor-readiness-registry.yaml`

## Steps

1. Delete `src/setup/{mailbox-limits,checks}.mjs`, `src/convention/{seat-id,convention-client}.mjs`, `src/identity/directory-store.mjs` and `checkAgentClaimsResolve` in `registrations.mjs` after `rg` shows no live caller; repoint the seven tests importing `checks.mjs` to `registrations.mjs` and the `mailbox-limits` import of `test/setup/agent-hooks.test.mjs:13`; drop the deleted files from `node-rows-bridge.yaml:17` and `doctor-readiness-registry.yaml:23`.
2. Point `scripts/doc-health.mjs` and `scripts/convention-conformance.mjs` at `fgos convention check --json`.
3. Make the identity directory consumer in `consumers.v1.json` registry-only after checking the Rust reader; drop the cache entry from `global-fgos-path-cache.yaml`.
4. `src/setup/bin-discovery.mjs` stays: `src/evolve/iron-law.mjs` (a gate plan file) names it; it goes in 5p.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- run-one `test/setup/registrations.test.mjs test/scripts/doc-health.test.mjs`
- `npm test`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
