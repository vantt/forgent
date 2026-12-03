# Phase 3: An ack watch names its recipient

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-gao5iqcu7j`.

## Inputs

- `plan.md` Outcome 3, criterion 3; the row (Done when).
- `packages/mailbox/rust/core/src/ack.rs:49` (`to_machine`, no `to_label`); `notices.rs:72-85` (`Notice`);
  `policy.rs:179` builds the remote `AckWatch`; the notice shows the recipient through `about_to`
  (`sweep.rs:103,124`, `frame.rs:268`).
- Prior design: draft `261109-1147` `plan.md:59` (stale, read only).
- Tests: `core/tests/remote.rs` (the `to_machine` cases at 358 and 436 are the pattern), `core/tests/snapshot.rs`.

## Files it may write

`packages/mailbox/rust/core/src/{ack,notices,policy,sweep,frame}.rs`,
`packages/mailbox/rust/core/tests/remote.rs`, `packages/mailbox/rust/core/tests/snapshot.rs`, and its report.

## Steps

1. Add `to_label: Option<String>` with serde default to `AckWatch` and `Notice`; set it where the remote watch is
   built; let the notice show it next to `about_to`. The frame stays as it is (frozen; `261117-0831` owns its
   wording): only a recipient label that already prints may use it.
2. Tests: a remote watch carries the label into its notice; a record written without it still reads.

## Verify

`cargo test -p fgos-mailbox-core -p fgos-mailbox`. Pass condition: criterion 3.

## Rollback

Revert the phase's merge commit.
