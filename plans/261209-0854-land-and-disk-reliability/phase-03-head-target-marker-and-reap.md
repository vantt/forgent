# Phase 3: Head cargo directories carry the marker and a closed one is reaped

Capability: `code:implement`. Row: `p-ljaclc576t`. Acceptance criteria 4 and 5. Wave 1.

## Inputs

- `packages/execution/engine/src/confinement/policy/resolver.rs`: `head_cargo_target_resource` creates
  `<project>-worktrees/targets/head-<key>` with `ensure_real_dir` and writes no `CACHEDIR.TAG`. Cargo does not write the
  marker into a directory that already exists, which is why `cargo clean --target-dir` refused every head directory
  ("missing or invalid CACHEDIR.TAG", supervisor wake 2026-12-08).
- `packages/distribution/rust/src/targets.rs`: `head_dirs`, `list` (kind `Head`), `reap` (a head is `Outcome::Kept("head-target")`
  today), `trim_to_budget` (returns `WithinBudget { bytes: 0 }` when the marker is missing), `in_use_by_process`.
- `apps/fgos/src/wiring/worktree.rs`: `run_targets` and its `clean` closure (`cargo clean --target-dir`).
- `core/config-standard/cleanup.yaml`: `ttlDays: 7` (reused as the idle age; no new key), `headTargetBudgetGb: 15`.
- Existing proofs to extend or retire: the test in `packages/distribution/rust/tests/targets.rs` that pins a head
  target as kept by `reap` is retired and replaced by the one named below; `packages/execution/engine/tests/confinement_policy.rs`
  (around line 947, the `head-cargo-target` resource tests).
- Layering: the marker text is a fixed 43-byte standard string. Before writing it twice, `rg "CACHEDIR.TAG"` and check
  `packages/component-authority/model/` for which crate both the resolver and `targets.rs` may import; put the
  constant and a `write_marker` in the lowest crate that both can reach and call it from both (one door). If neither
  can reach a common lower crate, the resolver writes the marker and `targets.rs` carries a test-pinned copy; say so in
  the commit.

## Footprint

`packages/execution/engine/src/confinement/policy/resolver.rs`, `packages/execution/engine/tests/confinement_policy.rs`,
`packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`,
`apps/fgos/src/wiring/worktree.rs`, `changelog.d/261209-0854-land-and-disk-reliability-head-reap.md`.

## Steps

1. Run `fgos dispatch decide --for impact-analysis --json`; `impact` upstream on `head_cargo_target_resource`,
   `reap`, `trim_to_budget`; `rg` callers (`trim_land_target`, `run_targets`, the tick sweep).
2. Failing test 1, in `packages/execution/engine/tests/confinement_policy.rs`:
   `a_heads_cargo_build_directory_is_created_with_the_cachedir_tag_cargo_requires`. Assert the directory the resource
   names holds `CACHEDIR.TAG` with the standard signature, and that an existing directory without it gets one (a
   rotated head finds the directory it left). Why no existing test proves it: the current tests assert the mount and
   the env only.
3. Failing test 2, in `packages/distribution/rust/tests/targets.rs`:
   `a_reap_removes_the_cargo_directory_of_a_closed_head_that_no_process_uses_and_keeps_one_built_within_the_ttl`.
   Cases: no marker plus old plus unused: removed; marker plus old plus unused: removed; recent: kept (`head-recent`);
   in use: kept (`in-use`); a symlinked `head-*` entry: never touched. Retire the old kept-head test in the same
   change and name this one as its owner. A head is closed when no process uses it and its newest entry is older than
   `cleanup.ttlDays` (the age is passed in by the caller, as `in_use` is, so `reap` stays pure).
4. Implement. Resolver: write the marker when the directory is created or found without it. `reap`: a `Head` target that
   is idle and unused is cleaned like a lane target; since `cargo clean` refuses a directory without the marker, the
   reap writes the marker first into a real, direct `targets/head-*` directory (the set `head_dirs` returns), then
   cleans. `trim_to_budget`: a directory with no marker must not claim `WithinBudget`; return a distinct state so the
   sweep result says why nothing was freed, and keep the existing `Trim` consumers compiling (`rg "Trim::"`).
   `worktree.rs`: pass the idle age (from `cleanup.ttlDays`, read through the same `cleanup_gib`-style config reader
   already used there) to `reap`.
5. Changelog fragment, `- Fixed:` bullet.

## Verify

`cargo test -p fgos-distribution --test targets`, `cargo test -p <execution engine package> --test confinement_policy`
(names from the crates' `Cargo.toml`), then `cargo test -p fgos` for the `worktree targets` CLI tests and
`cargo fmt --all --check`. Pass condition: all green. Live check, host step of the plan on the land machine after
activation: `fgos worktree targets --reap --json` removes the closed head directories and the freed bytes are in the
closing report.

## Rollback

`git revert` the commit. A removed head directory is rebuilt by its next build; a marker file is harmless.
