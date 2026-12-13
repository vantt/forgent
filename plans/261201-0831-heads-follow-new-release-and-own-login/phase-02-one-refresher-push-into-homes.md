# Phase 2: One refresher per Claude login, pushed into live homes

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-5i2avek4we`.

## Inputs

- `plan.md` Outcomes 2-3 and criteria 3 and 5; row evidence (2026-11-29 repeat) in
  `plans/backlog-archive/p-5i2avek4we-one-shared-claude-login-lets-a-renewal-log-out-other-running-heads.md`.
- `docs/platform/agent-confinement/spec.md` §13.1 point 4 and §13.2 (copies carry the source's refresh token; claude
  renewals in homes are staged, never applied).
- `packages/execution/engine/src/credentials/renew.rs` `refresh_ahead` (line 237; account lock, threshold),
  `credentials/mod.rs` (refresh window line 79), `credentials/layout.rs` (`seat_must_not_refresh` 186),
  `credentials/copy.rs` `copy_credential_files` (19), `credentials/store.rs` `write_back_renewed_credential` (796).
- Live homes: `packages/execution/engine/src/confinement/cleanup/record.rs` (`attempt-home.json`, host-only) and
  `confinement/cleanup/marker.rs`; provisioning in `confinement/driver/bwrap.rs` (`provision_selected_credential`
  about 395).
- Owning tests: `packages/execution/engine/tests/credentials.rs` (refresh-ahead about 480), `tests/confinement_cleanup.rs`.

## Files it may write

`packages/execution/engine/src/credentials/**`, `packages/execution/engine/src/confinement/cleanup/record.rs`,
`packages/execution/engine/tests/credentials.rs`, `packages/execution/engine/tests/confinement_cleanup.rs`,
and its report under `plans/261201-0831-heads-follow-new-release-and-own-login/reports/`.

## Steps

1. Measure first (criterion 5): in a scratch `CLAUDE_CONFIG_DIR` holding a copy of a login, run a short Claude
   session under `strace -f -e trace=openat` and record whether `.credentials.json` is opened per request or only at
   start; if the CLI logs a refresh point, record it. Never print token values. Write
   `reports/phase-02-claude-reread.md` with the verdict.
2. Record provider and account in the host-only attempt-home record when a home is provisioned (additive field).
3. Add one function in the credentials module: for a provider/account, run `refresh_ahead` under the account lock
   and, when the store holds a newer login than a live home's copy, copy the store's files into that home through
   `copy_credential_files` (write then rename, 0600). Homes come from the attempt-home records of live dispatches;
   a home that vanished is skipped. Only Claude layouts (`seat_must_not_refresh`) need the push; other layouts keep
   their path.
4. Tests in `credentials.rs`: two homes on one account get the renewed login after one renewal; a home of another
   account is untouched; a vanished home is skipped; the store is renewed once.

## Verify

`cargo test -p fgos-execution-engine --test credentials --test confinement_cleanup` passes. Pass condition: criteria 3 and 5.

## Rollback

Revert the phase's merge commit; homes go back to being copied only at start.
