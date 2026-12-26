# Phase 17: Clone-id rules and falling back to git

Capability: `code:implement`. Decisions: §6.3, §6.4, §6.9; R1, R3, R6, N1, N4, F1, G2.

## Inputs
- The rules and `reports/model.md` of phase 5; phase 16; discussion §6.3, §6.9.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Apply the clone-id rules exactly as modelled; the store calls the functions the model checked, not a copy of them.
2. Refuse to write, and say why, while this clone's own ledger is set aside; a problem in one ledger never stops another.
3. When a clone is unreachable for more than 2 minutes, or a clone on origin is not linked, sync git ledgers through git
   every 5 minutes until all such clones are reachable (as phase 16 defines it).
4. A machine that starts work fetches once: the start of the host's first store command after a boot or after an hour idle
   (`apps/fgos/src/invocation_doors.rs`), in the background. Say when each clone was last seen; never conclude that it is dead.

## Verify
`cargo test -p fgos-store-open`. Pass: a disk restored from an older copy, once and twice, loses no event some clone holds and
gives out no number twice; a clone on the previous release is served through git without interruption.

## Rollback
`messageBus.enabled: false`, then revert.
