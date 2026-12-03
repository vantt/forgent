# Phase 2: Secrets never stored

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-nykfevjxqf`, `p-slkn4zybwm`.

## Inputs

- `plan.md` Outcome 2, criterion 2; the two rows (Done when).
- `packages/secrets` `RedactionSet` (no consumer yet); the secrets spec `docs/platform/secrets/spec.md` for how
  declared secrets are named and loaded.
- `packages/event-store/rust/src/append.rs` (append path), `packages/event-store/rust/Cargo.toml` (no `fgos-secrets`),
  the promote path (must pass no masking); `packages/event-store/rust/tests/append_recovery.rs`.
- `packages/observe/rust/src/friction.rs:503-520` `stamped_detail` (trims and cuts, yet stamps
  `friction-detail-cap.v1` at 87); `packages/observe/rust/src/record/store/door.rs:257` (checks only that a stamp
  exists); friction's inline tests near 1625.
- `.fgos/observe/records/` is excluded only by `.git/info/exclude:19` on this machine, not by `.gitignore`.
- Draft plan `261122-2110` phase 3 adds an opt-in `--private-detail` in the same function; it does not redact the
  default `--detail`. Leave its opt-in alone.

## Files it may write

`packages/event-store/rust/Cargo.toml`, `packages/event-store/rust/src/append.rs`,
`packages/event-store/rust/tests/append_recovery.rs`, `test/event-store/facade.test.mjs`,
`packages/observe/rust/Cargo.toml`, `packages/observe/rust/src/friction.rs`, `.gitignore`, `Cargo.lock`,
`changelog.d/261203-0930-secrets-never-stored.md`, and its report.

## Steps

1. Mask declared secret values in an event payload before it is hashed and stored, through `RedactionSet`; promote
   passes bytes through unmasked. Rust proof in `append_recovery.rs` (stored and pushed payload masked, hash over the
   masked bytes, replay of an existing store unchanged); one wiring proof in `test/event-store/facade.test.mjs`.
2. Redact friction `detail` through the same `RedactionSet`, plus credential patterns in remote URLs and error text,
   before the stamp; the stamp names redaction. Prove with a secret-looking error text; print no secret value.
3. Add `.fgos/observe/records/` to `.gitignore`.
4. Write the changelog fragment (stored events and friction lines are masked).

## Verify

`cargo test -p fgos-event-store -p fgos-observe -p fgos-secrets`; `node --test test/event-store/facade.test.mjs`;
`cargo metadata --locked`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit. Events written while masking was on stay masked; that is the safe direction.
