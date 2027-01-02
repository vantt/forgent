# Phase 4: Declare and trim the new directories

Capability: `code:implement`. Starts only after plan 261229-1159 is on main (same files).

## Steps

1. Two declared kinds in `packages/convention/contracts/convention.rules.v1.json` `buildDirectories`, both under the main
   checkout's `.fgos/runtime/` (no confined agent writes there): `branch-point` (one directory per env name, budget key
   `cleanup.branchPointCacheBudgetGb`, standard 20) and `gate-seat` (seats above the first; seat 0 keeps today's
   `release` directory; the release directory's budget, per directory).
2. `targets.rs` lists, trims and reaps them as it does the `release` directory, and keeps one that is in use.

## Tests

Extend the owning proofs in `packages/convention/rust/tests/golden.rs` and `packages/distribution/rust/tests/targets.rs`.

## Verify

`cargo test -p fgos-convention && cargo test -p fgos-distribution --test all targets`

## Corrections from the reality check (binding, override the steps above)

- Declare the branch-point checkout path in Convention (no literal `<project>-worktrees/verify-base`), and one gate-seat directory per environment name.
