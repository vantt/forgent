# Phase 13 report: a re-logged-in account leaves quarantine by itself

Status: DONE_WITH_CONCERNS

## What changed

`packages/execution/engine/src/accounts/state.rs`
- A passing probe already cleared `quota-limit` and `auth-token` quarantines in `apply_account_probe`, under the state lock, and a failing probe re-quarantines through the fault door. That half of step 1 needed no change; the new tests pin it.
- New: a login quarantine (`reasonCode: auth-token`, which is the `manual-clear` kind) leaves when any file under the account's login store directory (`provider_account_dir`, which holds `stores/<cli>`) is newer than the quarantine's `quarantinedAt`.
  - `login_renewed_since` and `newest_file_ms` do the check.
  - `account_states_of` (every lockless read: `read_account_states` and the overlay) no longer reports such a quarantine.
  - `acquire_named_account_lease` calls `clear_if_relogged` under the state lock before its quarantine check. It records the clear with the same `clear-quarantine` audit line as a hand clear, and the lease then goes through.
- No caller changed. Probe callers already record through `record_account_probe`. I did not read the `apps/fgos` wiring for bypasses.

`packages/execution/engine/tests/accounts.rs` (three tests)
- A passing probe clears a login quarantine and a failing probe keeps it.
- A newer login store clears the quarantine on read and at lease with an audit line; a store older than the quarantine clears nothing.
- A quarantine of another cause (`model-unavailable`) survives a passing probe. A `quota-limit` quarantine survives a new login.

## Verify

`cargo test -p fgos-execution-engine --test accounts`: `test result: ok. 19 passed; 0 failed`. This meets criterion 13. The one compiler warning (`unused import std::process::Child` in `assignment_runner/launch.rs`) was there before this change.

## Concerns

- **Narrower than the brief's wording.** I limited the fresh-login clear to `auth-token`, because a new login cannot fix a quota stop. The brief said "provider-capacity quarantine". If the owner wants quota stops cleared too, drop the `reasonCode` guard in `login_renewed_since`.
- **Mtime proxy.** The check looks at the newest file mtime under the account's store directory. A credential write-back or renewal also counts as "newer", which is harmless since it is a fresh credential. A clock set before `quarantinedAt` would hide a re-login until the next probe.
- **Persistence.** Reads show the quarantine as cleared without writing; the state file is only rewritten at the next lease (or a passing probe). `inspect_provider_capacity` still uses the stored record until then.
