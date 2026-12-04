# Phase 13 report: a re-logged-in account leaves quarantine by itself

Status: DONE

## What changed

`packages/execution/engine/src/accounts/state.rs`
- A passing probe already cleared `quota-limit` and `auth-token` quarantines in `apply_account_probe`, under the state lock, and a failing probe re-quarantines through the fault door. That half of step 1 needed no change; the new tests pin it.
- New: a provider-capacity quarantine (`reasonCode` `quota-limit` or `auth-token`, whatever its kind) leaves when any file under the account's login store directory (`provider_account_dir`, which holds `stores/<cli>`) is newer than the quarantine's `quarantinedAt`. Other causes (such as `model-unavailable`) stay held.
  - `login_renewed_since` and `newest_file_ms` do the check.
  - `account_states_of` (every lockless read: `read_account_states` and the overlay) no longer reports such a quarantine.
  - `acquire_named_account_lease` calls `clear_if_relogged` under the state lock before its quarantine check. It records the clear with the same `clear-quarantine` audit line as a hand clear, and the lease then goes through.
  - `inspect_provider_capacity` applies the same `login_renewed_since` test, so a relogged account shows `healthy: true` and `quarantine: null`, agreeing with the read.
- No caller changed. Probe callers already record through `record_account_probe`. I did not read the `apps/fgos` wiring for bypasses.

`packages/execution/engine/tests/accounts.rs` (four tests)
- A passing probe clears a login quarantine and a failing probe keeps it.
- A newer login store clears an `auth-token` quarantine on read and at lease with an audit line; a store older than the quarantine clears nothing.
- A new login clears a `quota-limit` quarantine (until days ahead) on read, and `inspect_provider_capacity` shows the account healthy.
- A quarantine of another cause (`model-unavailable`) survives a passing probe and a new login.

## Verify

`cargo test -p fgos-execution-engine --test accounts`: `test result: ok. 20 passed; 0 failed`. This meets criterion 13.

## Concerns

- **Review fix applied.** The fresh-login clear first covered only `auth-token`; it now covers every provider-capacity quarantine, as the brief and Outcome 12 say.
- **Mtime proxy.** The check looks at the newest file mtime under the account's store directory. A credential write-back also counts as "newer", which is harmless. A clock set before `quarantinedAt` would hide a re-login until the next probe.
- **Persistence.** Reads and inspection show the quarantine as cleared without writing; the state file is rewritten (with an audit line) at the next lease or passing probe. Lockless reads were kept on purpose.
