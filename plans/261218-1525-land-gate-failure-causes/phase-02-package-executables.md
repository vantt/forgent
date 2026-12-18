# Phase 2: package tests install executables through one door

## Inputs

- `reports/planner-261218-1525-land-gate-failed-causes.md`, group B. Record #2 is this phase's own case:
  `packages/run-supervisor/rust/tests/controller_launch.rs:772` panicked `Text file busy` under the land gate; lines
  648 and 752 still write and run raw today.
- The door: `packages/process/rust/src/test_support.rs` (`install_script`, feature `test-support`).
- Sites: the same inventory as phase 1, over `packages/`, `domains/coding/rust/` and `apps/fgos-gateway/`
  (59 candidate files on 2026-12-18). Crates without an `fgos-process` dependency today: `apps/fgos-gateway`,
  `packages/durable-file/rust`, `packages/event-store/rust`, `packages/herdr-fgos-common/rust`,
  `packages/human-gate/rust`, `packages/land/rust`, `packages/questions/rust`, `packages/supervision/rust`,
  `packages/work-state/rust`.
- Backlog row `p-egzfva5zkx` (gateway_control ETXTBSY; fixed by `443f93c6f9`, this phase finishes its class).

## Footprint

`packages/*/rust/**`, `packages/execution/engine/**`, `domains/coding/rust/**`, `apps/fgos-gateway/**`,
`Cargo.lock`.

## Steps

1. Build the site list (files that run what they wrote with a `0o7xx` mode). `packages/process/rust` itself is the
   door and is not a site.
2. For a crate without the dependency, add `fgos-process = { path = ..., features = ["test-support"] }` under
   `[dev-dependencies]`, then run `fgos coding authority check --diff <plan branch point>`. If it refuses the edge
   (a crate below `process` in the layering), leave that crate's sites as they are and list them with the refusal
   line in `reports/phase-02-left.md`. Never copy `install_script` into the crate.
3. At each remaining site, replace the write and mode change (and any `retry_on_busy` kept only for that write) with
   `install_script` / `install_executable`. Keep every assertion.
4. Stress proof as in phase 1, step 4, over the tests this phase touched, with `cargo test --workspace --exclude fgos`
   running in parallel. Counts go into `reports/phase-02-stress.md`.

## Verify

- `fgos coding test run --base <plan branch point>`: green.
- `fgos coding authority check --diff <plan branch point>`: no new violation.
- The step-1 sites, minus those listed in `reports/phase-02-left.md`, no longer write and run raw (same `rg` as
  phase 1); the stress counts show 0 failures.

## Rollback

Revert the phase commit; `Cargo.lock` returns with it.
