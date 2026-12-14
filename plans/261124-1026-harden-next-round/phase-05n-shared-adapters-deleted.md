# Phase 5n: Shared runner adapters, domain registry and seat client deleted

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (adapters). Size: 1 agent session(s). Depends on: 5m. Wave 34.

Retires: bridged doctor rows −1.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-runner.md §4 S6
- reports/phase-00-inventory-t7-work-state.md §4 T7A-9
- reports/phase-00-inventory-t6.md §4 net (T7 debt)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/runner/`
- `src/state/domain-registry.mjs`
- `src/state/domain-compile.mjs`
- `scripts/build-domain-registry.mjs`
- `src/seat-binding/`
- `src/workflow/`
- `packages/distribution/contracts/doctor-registry.v1.json`
- `src/setup/registrations.mjs`
- `packages/component-authority/model/doors/admit-store-access.yaml`
- `packages/component-authority/model/doors/agent-definition-tier-directories.yaml`
- `packages/component-authority/model/doors/capability-rows-hold-jobs-and-tool-abilities.yaml`
- `packages/component-authority/model/doors/the-node-bind-facade-has-only-its-named-callers.yaml`
- `test/runner/`
- `test/state/`
- `test/scripts/`
- `test/workflow/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`
- `test/rust-host/closing-block.test.mjs`
- `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`
- `changelog.d/261214-2000-harden-5n.md`

## Steps

1. Delete the shared runner adapters (`paths`, `worktree`, `agent-definitions`, `capability-config`, `rigor`), the seat client, the Workflow kernel trio and T6 leftovers, after `rg` shows no caller.
2. Inline `domain-compile.mjs` into `scripts/build-domain-registry.mjs`; delete `domain-registry.mjs` (work-item reads `compiled.json`) and the doctor row `domain-registry-compiled` (owned by `test/scripts/build-domain-registry.test.mjs`), with `setup-doctor-registry.md:190`, `test/rust-host/closing-block.test.mjs:28,196`, the doctor how-to and one `changelog.d/261214-2000-harden-<phase>.md` fragment.
3. Close `admit-store-access`, `agent-definition-tier-directories`, `capability-rows-hold-jobs-and-tool-abilities` (lasting), `the-node-bind-facade-has-only-its-named-callers`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm run build:domains -- --check`
- `cargo test -p fgos-work-item`
- `npm test`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
