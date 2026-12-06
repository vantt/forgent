# Phase 4: One busy-retry test helper

Parked: its footprint overlaps open phases 9-10 of plan 261205-1653-stabilize-unit-runs-release-and-heads (head_request.rs, git_wal_activation_gate.rs); lifts: that plan reaching done.

Capability: `code:implement`. Rows: `p-mepuhdcxuy`, `p-gzi4phphm5`.

## Facts

Copies of a "retry on text file busy" test runner at HEAD: `RetryOnBusy` (`packages/distribution/rust/src/agent_hooks.rs`
about :2163), `BoundedRunner` (test module of `apps/fgos/src/wiring/wire_agents.rs` about :405),
`packages/distribution/rust/src/launcher.rs` about :702, `packages/distribution/rust/src/shim.rs` about :574 and :830,
`packages/run-supervisor/rust/tests/head_request.rs` about :493, `apps/fgos/tests/git_recover_confirm_dead.rs` about
:155. Other tests already avoid the race by copying with `install` in their own process (`spawn_named_copy`,
`packages/mailbox/rust/store/tests/verbs.rs` about :230). p-gzi4phphm5's fix (`fdc2877735`) copies, renames and
retries 20 times; its done-when asks for the `install` copy.

## Files

`packages/process/rust/src/lib.rs`, `packages/process/rust/src/test_support.rs` (new), `packages/process/rust/Cargo.toml`,
`packages/distribution/rust/Cargo.toml`, `agent_hooks.rs`, `launcher.rs`, `shim.rs`, `apps/fgos/Cargo.toml`,
`apps/fgos/src/wiring/wire_agents.rs`, `apps/fgos/tests/git_recover_confirm_dead.rs`,
`packages/run-supervisor/rust/Cargo.toml`, `packages/run-supervisor/rust/tests/head_request.rs`, `Cargo.lock`.

## Steps

1. `fgos-process` gets a `test-support` feature with one module: the `install`-copy of a script in its own process,
   and one bounded busy-retry runner for a test that cannot write its own script. Each consumer enables it as a
   dev-dependency only.
2. Move every copy above to it and delete the copies; where the test writes the script itself, use the `install` copy
   and no retry.
3. `git_recover_confirm_dead.rs`: `install` copy, the 20-try loop removed.

## Verify

`rg -n 'RetryOnBusy|BoundedRunner|ExecutableFileBusy' --type rust` lists only the new module and its callers;
`cargo test -p fgos-process -p fgos-distribution -p fgos-run-supervisor -p fgos` passes.

## Rollback

Revert the phase commit.
