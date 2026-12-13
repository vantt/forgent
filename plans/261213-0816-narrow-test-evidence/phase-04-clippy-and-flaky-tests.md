# Phase 4: Clippy and load-flaky tests

Let CI's `cargo (workspace)` job pass clippy and reach `cargo test`, and fix the known load-flaky tests. Plan:
[plan.md](plan.md), criteria 10-14.

## Inputs

- CI run 48995169471 (`gh run view 48995169471 --log-failed`): clippy errors at
  `packages/session-host/rust/tests/release.rs:50` (very complex type, the `envs` field
  `RefCell<Vec<(String, Vec<(String, String)>)>>`) and `packages/git/rust/src/remote.rs:219` (`delete_claim_ref`, 8
  arguments; the file's sibling functions carry `#[allow(clippy::too_many_arguments)]`; caller
  `apps/fgos/src/wiring/backlog_door.rs:1351`). `.github/workflows/ci.yml` lines 295-299.
- Friction records (in `.fgos/observe/records/`, grep the test names):
  - `apps/fgos/src/wiring/gateway_control.rs` unit test
    `a_build_that_succeeds_a_build_that_fails_and_a_missing_cargo_are_told_apart`: "Text file busy (os error 26)"
    under `cargo test --workspace`; it writes a fake `cargo` script and executes it while another thread's fork holds
    the file open.
  - `packages/run-supervisor/rust/tests/head_request.rs`
    `a_planner_mailing_a_head_outside_its_row_is_refused_recipient_not_allowed`: fails with "no live session is named
    head:secretary-miu" wherever that head is not running.
  - `packages/mailbox/rust/core/tests/frame.rs` `every_section_and_placeholder_of_the_frame_contract_is_present`:
    44 found where 40 are expected (may already be fixed on main; check first).
- `test/rust-host/closing-block.test.mjs` and row `p-5ltd7wkj7v` (`fgos backlog show p-5ltd7wkj7v`); triage
  `plans/reports/triage-261212-0244-npm-red-triage.md` "The one intermittent test".

## Footprint

`packages/session-host/rust/tests/release.rs`, `packages/git/rust/src/remote.rs`,
`apps/fgos/src/wiring/gateway_control.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`packages/mailbox/rust/core/tests/frame.rs`, `test/rust-host/closing-block.test.mjs`.

## Steps

1. Rebase on `origin/main`. Clippy: give the `envs` field a named type alias in `release.rs`; give `delete_claim_ref`
   the same `#[allow(clippy::too_many_arguments)]` its siblings in `remote.rs` carry (no signature change, no caller
   change). Run `cargo clippy --locked --workspace --all-targets -- -D warnings`; fix any further error it reveals in
   these files, and name any error in another file in the result (the lead widens or opens a row).
2. `gateway_control`: remove the race, not the check: write the fake program to a temp name, close it, then rename
   it into place before spawning, or retry the spawn on `ETXTBSY` (os error 26) a bounded number of times in the
   test's own helper. The three told-apart outcomes stay asserted.
3. `head_request`: make the test build the session it needs in its own fixture (the fake session table the other
   tests of the file use) instead of reading the machine's live heads; the refusal `recipient-not-allowed` stays
   asserted.
4. `frame.rs`: if still red, make the expected sections come from the frame contract it checks (the count follows the
   contract), keeping every named section asserted.
5. `closing-block`: run it 10 times alone (`node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs`);
   if it fails, read the failing `fgctl init` output (exit 2, "not ready: the checks listed above need you") and fix
   the cause in the test fixture. If not found within the phase, leave the test running (never skip it), add the
   evidence to `p-5ltd7wkj7v` through the secretary, and report it as named debt (criterion 13 is `debt-ok`).
6. Record friction for any obstacle (`fgos friction record ... --error-class flaky-test`).

## Verify

```sh
cargo clippy --locked --workspace --all-targets -- -D warnings
for i in $(seq 1 20); do cargo test -q -p fgos --bin fgos gateway_control -- --test-threads=16 || exit 1; done
cargo test -p fgos-run-supervisor --test head_request
cargo test -p fgos-mailbox-core --test frame
for i in $(seq 1 10); do node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs || echo "red run $i"; done
```

Pass: clippy exits 0; 20 of 20 `gateway_control` runs green; `head_request` and `frame` green with no head session
running; `closing-block` 10 of 10, or the debt path of step 5 is taken. (Crate names: check `Cargo.toml` `name` if
`-p` refuses.)

## Rollback

Revert the phase's merge; each fix is local to one file.
