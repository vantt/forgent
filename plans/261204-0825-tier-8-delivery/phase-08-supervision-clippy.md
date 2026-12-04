# Phase 8: Clippy is clean on supervision

Capability: `code:implement`. Wave 3, after phases 1, 2, 3 and 7 (all write supervision Rust). Row: `p-nyqgn6nfwl`.

## Inputs

- `plan.md` Outcome 8, criterion 11; the row (Done when: clean, and the land gate or CI runs the same command).
- CI already runs `cargo clippy --locked --workspace --all-targets -- -D warnings` (`.github/workflows/ci.yml:415`).
- No land gate change: `land` is a protected key.

## Files it may write

`packages/supervision/rust/**`, and its report.

## Steps

1. Run `cargo clippy -p fgos-supervision --all-targets -- -D warnings` on the tree with phases 1, 2, 3 and 7 merged.
2. Fix each warning without changing behaviour or any test assertion. An `allow` needs a one-line reason.
3. Record in the report whether CI's workspace step was red before, so the row's "CI runs the same command" half is
   shown met.

## Verify

The clippy command is clean; `cargo test -p fgos-supervision` passes. Pass condition: criterion 11.

## Rollback

Revert the phase's merge commit.
