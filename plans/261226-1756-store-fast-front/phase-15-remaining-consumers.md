# Phase 15: Mail, choices, authority scores and documents on kept state

Capability: `code:implement`. Decisions: X5, Y3, §6.1, §6.6.

## Inputs
- `apps/fgos/src/wiring/{mailbox_remote,mailbox_ingest,knowledge}.rs`; `packages/choice/event-log`;
  `domains/coding/rust/src/authority/score.rs`; `packages/documentation/rust/src/knowledge/fold.rs`; their stream contracts.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Move choices, authority scores, and documents with topics to ledgers declared in their owners' own contract files, one each; old `work.*`, `executor.*` and `decision` events
   stay in `project`, read through the legacy reader of whoever needs them.
2. Read old and new ledger as one and switch writing with the same rule as phase 13, step 5.
3. Hand each fold to the store as its rule. Mail is `mergeable` (sent, settled: sets that only grow); choices, scores and
   documents are `ordered`, `git`, `forever`.
4. Let mail take what is new from the store instead of keeping its own position per clone and number; it keeps only which mail
   it held back and why (M3).
5. Leave `project:identity` exactly as it is (R10, `p-ofj47ikhk4`).

## Verify
`cargo test -p fgos-choice-event-log -p fgos-documentation` with the mailbox crates, and
`fgos coding test run --base store-fast-front/plan`. Pass: on the scratch copy each component reads the same data before and
after the split (criterion 10).

## Rollback
Revert; the old ledger was never emptied.
