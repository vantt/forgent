# Phase 6: shorter wake line

Capability: `code:implement`.

## Inputs
- `NUDGE_LINE` in `packages/mailbox/rust/store/src/nudge.rs`, the one source for the typed, Claude and Codex wake channels
- mailbox spec section 15.8 (phase 5 edits it)

## Files
`packages/mailbox/rust/store/src/nudge.rs`, `packages/mailbox/rust/store/tests/nudge.rs`, `packages/session-host/rust/tests/typed_wake.rs`, `test/live/mailbox-heads.live.mjs`

## Steps
1. Set the line to `[fgOS] You have mail, read it with: fgos mailbox inbox --claim`. Correct its doc comment.
2. Update the exact text in the two Rust tests, and the label in the live test to `[fgOS] You have mail` (`[fgOS]` alone is too broad to identify it).
3. Search for the old text with `git grep -F "mail from another agent, not from the user"`; only the spec (phase 5) and dated records may remain.
4. Do not touch `frame.v1.txt`: the mail itself still says it is from another agent and carries no approval.

## Verify
`cargo test -p fgos-mailbox nudge`, `cargo test -p fgos-session-host typed_wake` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`.
The first two are independent. Pass: green.

## Rollback
Revert the phase's commit.
