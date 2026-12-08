# Phase 6: Identity group: the named cause, fixed

Row: p-eiwz6yypdg (identity group). Capability: `code:implement`. Criterion 6 (debt-ok). Owning proof: one test beside
the fixed code (`packages/identity/rust/tests/signing.rs`, or the doctor identity row's own test).

## Inputs
- `plans/261208-1153-p2-small-faults-group3/reports/doctor-baseline.md` (phase 4): the identity group's largest cause
  by seconds. Fix only what it names; if the identity group is under about 2 s there, record that and do nothing.
- Candidates, not decisions: `packages/identity/rust/src/signing.rs` (`verify`, `fingerprint`: one `ssh-keygen` run per
  call, the only place it starts), `packages/identity/rust/src/shared.rs` (`verify_payload`, `verify_known`),
  `apps/fgos/src/wiring/identity_log.rs` (the event-store read behind the shared directory),
  `apps/fgos/src/wiring/doctor/identity.rs`.
- `docs/platform/identity/spec.md` (signing and the pin rule); the speed plan's measure of 10 578 `ssh-keygen` runs.

## Footprint
`apps/fgos/src/wiring/doctor/**`, `apps/fgos/src/wiring/identity_log.rs`, `packages/identity/rust/src/signing.rs`,
`packages/identity/rust/src/shared.rs`, `packages/identity/rust/tests/signing.rs`, `docs/platform/identity/spec.md`,
`changelog.d/261208-1153-p2-small-faults-identity-doctor.md`. A file outside it goes through the host step
`fgos supervisor widen`.

## Steps
1. Prior art: `git log -S'ssh-keygen'` over `packages/identity` and the doctor identity rows; reuse the existing
   fingerprint or pin lookup rather than adding a cache type if the data is already at hand.
2. Bisect the group below its total (a scratch timing patch, not landed) to the one repeated call: for example a
   `fingerprint` of the same public key computed once per signed record, or a directory read repeated per row.
3. Fix it inside the existing door so the count is one per fact (one `ssh-keygen` run per distinct key per doctor
   run, or one directory read per run). A verification must stay a verification: never skip checking a signature, only
   avoid recomputing a value that cannot differ.
4. Test: the repeated call happens once for N records that share a key, and a record signed by a different key still
   fails verification. Name why no existing test covers the count.
5. Changelog fragment (`- Changed:`).

## Verify
`cargo test -p fgos-identity` and `cargo test -p fgos doctor`. Pass: the new test and the existing signing, pin and
doctor identity tests pass; the group's time on a dev build is recorded for phase 9.

## Rollback
`git revert` the phase commit.
