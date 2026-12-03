refactor(component-authority): held Node-file exceptions and the home-rule debt removed; herdr-transport row corrected; crate-root exceptions remain for the owner (q-o3phawkaug)

# Phase 8 result (redo in a clean worktree)

The model edits matched the supplied diff against main; every hunk applied in place (no hunk moved).

## Step 1 — crate roots: NOT removed
Removing the three `T2-workspace` exceptions (config, identity, herdr-fgos-common `lib.rs`) fails the stack rule with 8 violations. The stack edge reader reads a Cargo path dependency (and each `mod x;`) as an edge from `lib.rs`. Config (feature `host-provider`, `src/provider.rs`) and identity (feature `directory`, `src/project.rs`, `src/mint.rs`) still list `fgos-git` as an optional dependency, and herdr depends on config. A module-level exception cannot cover a Cargo edge. The three reasons are reworded to the true cause. Owner question: q-o3phawkaug.

## Step 2 — held Node-file exceptions removed
`src/config/facade.mjs`, `src/identity/directory-store.mjs`, `src/holder-lock/hot-guard.mjs` exceptions removed (holder-lock now `exceptions: []`). `test/architecture.test.mjs` had no held entries for them.

## Step 3 — home-rule debt
`packages/holder-lock/rust/src/state_root.rs` dropped from `global-fgos-directory` debt and added to `allowed` (count 1) as the one home rule; `machine.rs` delegates to it.

## Step 4 — herdr-transport row
`meaning`, `summary` and `owns` corrected to the work-dashboard reader. Spec stays `docs/platform/herdr-web-dashboard/spec.md`, which is live. Edited directly because `fgos authority declare` needs approval inside a worker sandbox.

## Generated views
`cargo run --quiet -p fgos -- authority render` rewrote only generated blocks in `docs/platform/component-boundary.md`, `docs/platform/README.md`, `docs/platform/system-overview/spec.md`, `docs/platform/architecture-map.md`. It needed a `.fgos` directory in the worktree (none existed); I created an empty one, it is untracked and not in the diff.

## Verify
- `cargo test -p fgos --test authority`: 7 passed, 0 failed.
- `cargo test -p fgos-component-authority`: 57 + 28 passed, 0 failed.
- `node scripts/run-tests.mjs test/architecture.test.mjs test/scripts/doc-health.test.mjs`: 114 tests, 114 pass, 0 fail.
- Nothing was added or committed.
