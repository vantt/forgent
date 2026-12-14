# Phase 1a: Session layer decision record and model rows

Layer: T2–T3 session (decision record). Size: 0.5 agent session(s). Depends on: 0. Wave 2.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §0, §5, (a), (d)
- docs/platform/session-host/spec.md, docs/platform/git/spec.md
- docs/platform/packaging-distribution/spec.md (agent hooks, HARDEN decision 76)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `docs/platform/session-host/spec.md`
- `docs/platform/git/spec.md`
- `docs/platform/packaging-distribution/spec.md`
- `packages/component-authority/model/components.yaml`

## Steps

1. Mint one decision id per record with `fgos identity mint d-adr --json`.
2. Write in `docs/platform/packaging-distribution/spec.md` decision history: HARDEN 76(b) "no native Rust hook" is superseded, its prefilter clause kept (D-R4, evidence `reports/phase-00-recount.md` §6).
3. Write in `docs/platform/git/spec.md`: git owns the main-checkout mass-delete verdict (D-R8); add the job to `git.owns` in `components.yaml`.
4. Write in `docs/platform/session-host/spec.md` the target shape: head start/stop/list/rotate and the relay verbs answered by the host; the rotation writer beside its reader in `session-host`; lineage files byte-compatible; the `exec_payload` bridge retired. Add the jobs "lineage folder of a head" to `session-host.owns`.
5. Drop the `src/portfolio/` path from `supervision` in `components.yaml` (phase 2 deletes the file in the same wave; `fgos authority check --all` tolerates a listed path with no file, checked 2026-12-14).
6. Run `fgos authority check --all` and fix what it reports.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `fgos authority check --all` exits 0
- run-one `test/architecture.test.mjs` passes

## Outcome (2026-12-14)

- Decision ids: D-ADR0088 (packaging-distribution, D-R4), D-ADR0089 (git, D-R8), D-ADR0090 (session-host target shape).
- `git.owns` gains "main-checkout mass-delete verdict"; `session-host.owns` gains "lineage folder of a head".
- Deviation, step 5: `fgos authority check --all` does not tolerate the reverse case: dropping `src/portfolio/` while
  `src/portfolio/plan-sections.mjs` still exists fails `unowned-file`. The path is dropped by phase 2 in the commit
  that deletes the file (phase 2 writes `components.yaml` for that one line).
- `fgos authority check --all`: ok (588 violations, 0 new, 0 problems).

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
