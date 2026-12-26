# Phase 16: Sync over the link: send, receive, compare

Capability: `code:implement`. Decisions: D3, §3 `{#catch-up}`, §6.3, §6.9, §6.10. The riskiest phase.

## Inputs
- The rules and `reports/model.md` of phase 5; the channel of phase 8; the door of phases 9 and 10; discussion §6.3, §6.9.
- `apps/fgos/src/wiring/message_bus/{send,notice,mail}.rs`; `apps/fgos/src/wiring/mailbox_sync.rs`.

## Files
The phase's footprint in `plan.md`.

## Steps
1. After a write is answered, hand the events to the outbox outside every lock. A failure changes nothing for the caller.
2. Receive in a delivery process: check hashes, write events and state in one transaction, confirm the numbers held on
   disk. Any clone that holds an event may give it, so A reaches C through B.
3. Compare numbers and hashes with every reachable clone when a link comes up and at each pulse, and ask for what is
   missing. Split one event that exceeds the item limit and put it together before it is written.
4. Free a place in the send window at the item's deadline as well as on confirmation: the bus sends `events` once and does
   not repeat it, and the next comparison asks for what was lost.
5. Call a clone reachable only after a recent exchange of numbers with that clone's store, never because a link is up.
6. While the hold marker of the way back (phase 24 step 2) is there, take in nothing: answer that this clone is not receiving, so the
   sender counts it as unreachable and keeps its events for git.
7. Measure delay on the sending machine, from the write to the receiver's confirmation, so two clocks are never compared.

## Verify
`cargo test -p fgos-store-open` (`slow_far_side`) and `fgos coding test run --base store-fast-front/plan`. Pass: criterion 6; two
stores over the test adapter converge after lost, repeated and reordered items; an event above the item limit arrives whole;
1,000 catch-up items keep the send window; 32 lost confirmations do not stop it; a clone with the hold marker stores no event it is sent.

## Rollback
`messageBus.enabled: false` returns to git at once; then revert. Events that arrived over the link stay valid.
