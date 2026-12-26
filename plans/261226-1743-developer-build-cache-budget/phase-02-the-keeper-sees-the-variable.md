# Phase 2: The keeper sees the variable

Capability: `code:implement`. Implements D2 for the background trim and criterion 4. Needs the functions of phase 1, steps 1 and 2, and its key.

## Inputs

- `plan.md` (Facts, Approach 5).
- `packages/distribution/rust/src/timer.rs`: `Host`, `Host::system`, `service_vars`, `pin_vars`,
  `refuse_unsafe_unit_values`.
- `packages/distribution/rust/src/daemon_entry.rs`: `project_env`, `windows_env`, `wanted_entry`, `project_state`, and the
  test `an_installed_project_entry_keeps_its_environment_except_for_a_tool_it_cannot_reach`.
- `packages/fgosd/rust/src/worker.rs`, `environment`: the entry is laid over the daemon's environment.

## Files

The footprint of phase 2 in `plan.md`. The two `uninstall.rs` files, the two
`doctor` files and the two test files only construct a `Host` in tests.

## Steps

1. `Host` holds the caller's `CARGO_TARGET_DIR`; every place that constructs a `Host` is updated.
2. `project_env` picks one value on every platform. With `cleanup.developerTargetBudgetGb` at 0 or unreadable: none.
   Else the caller's, when it names an existing cargo cache by the phase 1 functions; else the installed one, when it is
   still a developer cache by the first function (its directory may be gone for a while after `cargo clean`). A value with
   a character `refuse_unsafe_unit_values` refuses is dropped with no error, since an error would leave the project
   without a pulse.
3. `service_vars` writes it when there is one. A caller without the variable then reads an entry that has it as current.
4. Extend the tests in `daemon_entry.rs`: carried from the caller with a budget and not without one; kept for a caller
   that has none or names no cargo cache; replaced by a caller that names another existing cache; a directory fgOS owns
   never stored; an unsafe value left out while the entry is still written; the Windows entry carries it.

## Verify

`cargo test -p fgos-distribution`, `cargo test -p fgos --bin fgos doctor` and
`cargo test -p fgos --test daemon_verbs`, then
`fgos coding test run --base <plan branch>`. Pass: green, with no new red against the plan branch.

## Rollback

Revert the phase commits. The next `fgos doctor --fix` rewrites an entry without the variable.
