# Phase 3a: Workflow decision record, model path and crate skeleton

Layer: T6 Workflow (decision record). Size: 0.5 agent session(s). Depends on: 0. Wave 3.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t6.md §0, §4 S0, §5.1, §5.3
- docs/platform/workflow/spec.md (N14 at :625, :655)
- packages/execution/rust/src/admission/mod.rs:1-3 (T5 must not import T6)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `docs/platform/workflow/spec.md`
- `packages/workflow/rust/Cargo.toml`
- `packages/workflow/rust/src/lib.rs`
- `Cargo.toml`
- `Cargo.lock`
- `packages/component-authority/model/components.yaml`
- `packages/component-authority/model/doors/list-run-directories.yaml`

## Steps

1. Mint a decision id; record in the Workflow spec: N14 superseded (its trigger fired, D-R5); the crate `packages/workflow/rust` as a path of `workflow` (D-R6); `workflow operations` deleted (D-R15); consent ported as is into `admission/consent.rs` for the gate plan to edit.
2. Add `packages/workflow/` to `workflow.paths` in `components.yaml`; add the twin row "workflow definition validation" if `fgos authority check --all` asks.
3. Create `packages/workflow/rust/{Cargo.toml,src/lib.rs}` (`fgos-workflow`) declaring every module the later phases fill, so parallel phases never share `lib.rs`; add the workspace member.
4. Point `list-run-directories.yaml` at the crate.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo build -p fgos-workflow`
- `fgos authority check --all`
- run-one `test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
