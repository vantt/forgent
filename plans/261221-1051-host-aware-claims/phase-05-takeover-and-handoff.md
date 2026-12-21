# Phase 05 — Takeover, handoff and presence on the tick

Discussion task T4 (§7 `#task-takeover`, the transfer parts); design §6 components 3 and 4; decisions D3, D4; V20
for pinned items. Criteria 4 (wiring), 5, 8 (pinned holder silent), 9 (hint at assignment).

## Inputs

- `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` §3 V17, proposal P3, P4, D4.
- Phase 02's `apps/fgos/src/wiring/presence.rs` and the identity staleness judge; phase 01's epoch.
- `packages/supervision/rust/src/watcher.rs` (`tick`), `apps/fgos/src/wiring/supervision.rs` (the tick's ports).
- `core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`.
- `packages/supervision/rust/src/queue.rs` (`COORDINATION_KINDS`), `packages/supervision/contracts/event-streams.v1.json`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Config key `supervisor.claimTakeoverAfterSec` (default 1800, minimum 300) with its `@fgos:doc` line and schema.
2. Claim door: `fgos backlog claim <ref> --handoff --to <machine-id> --reason <text>` (holder only; writes the new
   host and epoch+1, the receiving machine's supervisor adopts it) and `--take-over --reason <text>` (any machine;
   allowed only when the holder machine's presence is stale past T or retired, and the item is not pinned; epoch+1;
   CAS on the ref tip read, so two takers race and one wins). Refusals: `holder-fresh`, `item-pinned`,
   `claim-not-held`.
3. Publish this machine's presence from both existing timers' verbs, the watcher tick and `mailbox sync`
   (`apps/fgos/src/wiring/mailbox_sync.rs`), at most once per `max(interval, T/6)`; `watcher.enabled` defaults to
   `false`, so the watcher alone would leave machines silent. A warn-only doctor row (registry
   `packages/distribution/contracts/doctor-registry.v1.json`, judged in `apps/fgos/src/wiring/doctor/identity.rs`)
   names a machine that holds claims and runs neither timer.
4. In the watcher tick, read all presences, then for each claim held by a stale or retired machine: unpinned → take over through the door and
   raise one owner-facing coordination event `claim-taken-over` (one line: item, old host, new host, reason);
   pinned → raise `pinned-host-silent` for the owner once per episode and take nothing. A holder whose presence
   is `unknown` (never published) is never taken over; raise `holder-presence-unknown` for the owner once.
5. Assignment honours the hint: when this machine takes over or admits, a hinted item goes to its preferred machine
   if that machine is fresh (the takeover is left to it).
6. Register the new coordination kinds in `COORDINATION_KINDS` and the event-streams contract.
7. Tests: takeover after T on the observer clock, none before T, none for a fresh holder, none for a pinned item
   (event raised instead), none for an `unknown` holder, handoff by the holder only, retire makes takeover immediate, race of two takers.

## Verify

`fgos coding test run --base <branch point>`; pass when the affected tests and the new tests above are green.

## Rollback

Revert the phase commit; set `supervisor.claimTakeoverAfterSec` very high on a live machine to stop takeovers
without a revert.
