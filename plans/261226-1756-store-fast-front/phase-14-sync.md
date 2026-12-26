# Phase 14: Sync over the link and catching up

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
4. Apply the clone-id rules exactly as modelled; the store calls the functions the model checked, not a copy of them.
5. Refuse to write, and say why, while this clone's own ledger is set aside; a problem in one ledger never stops another.
6. When a link is down for more than 2 minutes, or a clone on origin is not linked, sync git ledgers through git every
   5 minutes until all such clones are reachable. A machine that starts work fetches once. Say when each clone was last seen;
   never conclude that it is dead.
7. Extend the test world to three machines and replay each counterexample of the model against the real store.

## Verify
`cargo test -p fgos-store` (`three_machines`, `slow_far_side`), `fgos coding test run --base store-fast-front/plan`
(`apps/fgos/tests/store_link.rs`). Pass: criteria 3, 6 and 12; in the test world a write is readable on the others in under
5 s, p95 over 100 writes.

## Rollback
`messageBus.enabled: false` returns to git at once; then revert. Events that arrived over the link stay valid.
