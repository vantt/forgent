# Phase 2: Admit borrowed locks, read holders and add the atomic exchange

Parked: depends on phase 1, parked on the propose test-scan rule (row p-l7tqnmzss3); lifts: q-dq7ehjecvj

Capability: `code:implement`. Wave 2, after phase 1, in the same plan-branch worktree.

## Inputs

- `plan.md`: Choices, criteria 2 to 4 and 6.
- `packages/holder-lock/rust/src/port.rs`: `validate_quiescent` and its three `cfg` branches, `holders`, `release_description`.
- `packages/holder-lock/rust/src/driver/flock.rs`: `guarantee_for` (the macOS arm says holders `Unsupported`),
  `wait_unborrowed`, `end_leftovers`, `holders`.
- `packages/holder-lock/rust/src/status.rs` (the `cfg(target_os = "linux")` blocks), `route.rs` lines about
  `maybe_same_user` and the scan, `tombstone.rs`.
- `packages/durable-file/rust/src/lib.rs`: where a path primitive of this kind lives.
- Phase 1's measured rule in `docs/platform/process/spec.md`.

## Files it may write

`packages/holder-lock/rust/src/**`, `packages/holder-lock/rust/tests/**`, `packages/durable-file/rust/src/lib.rs`,
`docs/platform/holder-lock/spec.md`, and the macOS job of `.github/workflows/holder-lock-cross-platform.yml` (steps only).

## Steps

1. Admission. In `port.rs` replace the macOS `validate_quiescent` branch (`Err(Unsupported)`) with the Linux rule on
   the new listing: wait up to the handle's kill wait until `fgos_process::facts::lock_holders` shows no process other than
   this one and the lent members, else `ForeignHolder { pids }`; then `validate` again, as the Linux branch does. Put the
   wait in `driver/flock.rs` beside `wait_unborrowed` as a macOS twin sharing its loop, not a copy of it. Fix the doc
   comment that says "macOS refuses".
2. Guarantee. In `guarantee_for` the macOS arm reports holders at the level the measurement supports (`Kernel` if the
   listing is exact for the user's processes), and drops the note "holders are not listable on macOS". `holders()` in the
   driver already calls `facts::lock_holders`; check it needs no change.
3. Status and routes. Read each Linux-only block in `status.rs`: where the block only needs a holder listing, enable it
   for macOS; where it needs `/proc` or a scan (quiesce scan, `maybe_same_user`), leave it Linux and Windows and make sure
   macOS answers `unavailable` by name, not by a silent empty list. List the decision per block in the phase report.
4. Exchange. Add `exchange_paths(a: &Path, b: &Path) -> io::Result<()>` to `fgos-durable-file`: `renameat2` with
   `RENAME_EXCHANGE` on Linux, `renamex_np` with `RENAME_SWAP` on macOS, `Unsupported` elsewhere. Its test swaps a file and a
   directory while a second thread stats the path in a loop and asserts the path never reads as missing.
5. Tombstone. In `tombstone.rs` delete the Linux `renameat2` call and the macOS `Unsupported` stubs; `place` calls
   `exchange_paths` on Linux and macOS (Windows keeps its two renames). Sync the parent directory as Linux does.
6. Remove the macOS `cfg` exclusions from the holder-lock tests that need listing or admission, and add none. Add steps
   to the macOS job: `Holder-lock tests` (`cargo test --locked -p fgos-holder-lock --no-fail-fast`) and `Workflow lock tests`
   (`cargo test --locked -p fgos-workflow --test case_state`), run with `if: ${{ !cancelled() }}`.
7. Update `docs/platform/holder-lock/spec.md`: the `holders` row, the macOS row of the guarantee table, the line that says
   macOS `holders()` is unlistable (and the three places that repeat it), the doctor remediation item that stops
   applying on macOS, and a dated decision entry.

## Verify

```bash
cargo test -p fgos-holder-lock -p fgos-durable-file
cargo test -p fgos-workflow --test case_state
cargo check --locked -p fgos-holder-lock --all-targets --target aarch64-apple-darwin
cargo check --locked -p fgos-holder-lock --all-targets --target x86_64-pc-windows-msvc
fgos coding test run --base <branch point>
```

Pass condition: Linux green, then the macOS run shows the two `case_state` tests of criterion 4 passing, and the
holder-lock tests that call `holders` or `validate_quiescent` passing with no `borrow-unsupported`. A holder-lock test
that fails on macOS for a cause outside this plan is listed by cause with its row; it is never ignored.

## Rollback

Revert the phase's commits on the plan branch. Nothing outside the branch changed.
