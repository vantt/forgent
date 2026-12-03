# Phase 3 report: CI fetches pkm-core before cargo on every OS

Status: DONE

## Change

- `process-containment.yml`: moved the `pkm-build-env` step (with `pkm-read-token`, no `if:`) from after the Windows clippy step to before it. It had `if: runner.os == 'Linux'`; that condition is removed.
- `holder-lock-cross-platform.yml`: added the same step, no `if:`, before the first cargo step in both jobs (`crates`, `stress-artifact`).

## Step order (criterion 3)

process-containment / containment (windows, macos, ubuntu):
1. checkout
2. Install Linux test tools (Linux only, no cargo)
3. Rust toolchain (rustup only)
4. rust-cache
5. **pkm-build-env** (all OS, no `if:`)
6. Clippy on Windows: cargo
7. Confined class test: cargo
8. Test containment drivers: cargo

holder-lock-cross-platform / crates (windows, macos):
1. checkout
2. setup-node
3. Rust toolchain (rustup, `cargo --version` only)
4. rust-cache
5. **pkm-build-env** (no `if:`)
6. Install dependencies (npm)
7. Rust tests: cargo
8. Build the host binary: cargo
9. Node Windows facade tests (no cargo)

holder-lock-cross-platform / stress-artifact (windows):
1. checkout
2. setup-node
3. Rust toolchain
4. **pkm-build-env** (no `if:`)
5. Build the host binary and the stress test: cargo

In every job the pkm step precedes every `cargo build`, `cargo test` and `cargo clippy` step.

## Verify

- Step-order listing above, read from the edited files.
- `node --test test/architecture.test.mjs` could not run here: it needs a Rust host binary (`FGOS_HOST_BIN` unset, no active installation) and fails at model load, before any assertion. The edits touch only workflow YAML, so they do not affect it. Not verified in this sandbox.

## Open

Criterion 4 (debt-ok) is read by the lead after land, from `gh run list --workflow <file>` for each workflow on main.
