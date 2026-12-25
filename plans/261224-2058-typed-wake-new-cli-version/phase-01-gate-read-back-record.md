# Gate, read-back, record, list removal

## Inputs
Section 6 of `plans/discussions/ds-2zp4wajcnj-typed-wake-new-cli-version/DISCUSSION.md`;
`packages/session-host/rust/src/pane_io.rs`; `packages/agent-protocol/rust/src/terminal/`.

## Footprint
As in `plan.md`.

## Steps
1. Capture a real idle frame of the installed Claude version (read-only) as a fixture.
2. Each terminal profile reads its composer as text; the adapter answers whether it holds exactly one line.
3. Add the per-machine version record (5 per CLI, most recently used).
4. `typed_wake` drops the version refusal, reads an unrecorded version back before Enter, records on submit.
5. Remove the version lists from the profiles, the banner check and the adapters contract's typed channels.
6. Update both callers, specs and the changelog fragment.

## Verify
`fgos coding test run --base ff6340d82bf5f990a620c338ad191c64b0dd68eb` green, `cargo fmt --all --check` clean.

## Rollback
Revert the phase commit.
