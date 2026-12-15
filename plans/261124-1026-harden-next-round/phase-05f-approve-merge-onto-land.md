# Phase 5f: approve, sync-root, merge and Work Land deleted; consent and Iron Law on land

Parked: waits for the gate door plan (Q-D answered (a) 2026-12-14, `q-wvjqtaxbze`: `fgos land` calls the human gate's `require`); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (merge). Size: 1.5 agent session(s). Depends on: 5e. Wave 27.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `approve`, `sync-root`, `merge`; bridged doctor rows −2.

Vectors: none to record (side branch `plan/harden-next-round-side` at 5b7f89e5bc). This phase only deletes Work verbs (decision 78: delete Work, port none) and names no record-before-delete step or contract path; the native owners it names already hold the behaviour.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-runner.md §0.4, §4 S2b
- the gate plan as landed: `packages/human-gate` (`fgos gate require`), its merge consent at `approve`/`sync-root`, `src/native/human-gate-door.mjs`
- packages/supervision/rust/src/land.rs
- owner decision 55; the owner's answer to Q-D: (a), `q-wvjqtaxbze`

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/verbs/merge/`
- `src/runner/iron-law-gate.mjs`
- `packages/supervision/rust/src/land.rs`
- `packages/supervision/rust/tests/land.rs`
- `src/setup/registrations.mjs`
- `packages/distribution/contracts/doctor-registry.v1.json`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/cli/`
- `test/verbs/`
- `docs/platform/runner/spec.md`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5f.md`
- `apps/fgos-gateway/`
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`
- `src/native/human-gate-door.mjs`
- `packages/host-runtime/contracts/command-manifest.json`
- `plugins/fgOS/skills/approve/`
- `plugins/fgOS/skills/merge-list/`
- `plugins/fgOS/skills/merge-loop/`
- `plugins/fgOS/skills/merge-next/`

## Steps

1. Re-read what the gate plan landed for `approve`, `sync-root` and the Iron Law.
2. Apply the owner's Q-D answer (a) for where merge consent lives once `approve` goes: `fgos land` calls `fgos-human-gate` `require` in-process for a guarded change, with a test that land refuses without a grant and passes with a policy grant.
3. Delete `approve`, `sync-root`, `merge` and the Work Land path, `iron-law-gate.mjs` and `iron-law-level.mjs` once caller-less, the callers of `human-gate-door.mjs` among them, and the doctor rows `root-drift`, `delivered-not-on-trunk` (and their catalogue rows in `setup-doctor-registry.md`); delete the gateway `approve_work` endpoint.
4. Record the runner spec change; one `changelog.d/261214-2000-harden-<phase>.md` fragment.
5. Delete the hand-written plugin skills that only wrap the verbs this phase deletes (approve, merge): `approve`, `merge-list`, `merge-loop`, `merge-next` under `plugins/fgOS/skills/` (recorded by 5a; the plugin mirror never writes or removes them).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-supervision --test land`
- `cargo test --workspace`
- `npm test`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
