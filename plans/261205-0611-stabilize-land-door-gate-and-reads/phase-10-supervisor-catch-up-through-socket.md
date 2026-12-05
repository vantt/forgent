# Phase 10: The supervisor runs `fgos land --catch-up` through its request socket

Capability: `code:implement`. Row: `p-ym7iigm6yp`. Owner answer A (2026-12-05 09:51, recorded as q-t7z2kp3z5b): the
request socket forwards `fgos land --catch-up` for the supervisor persona only, still under the merge slot. Depends on
phases 8 and 9 (the permission table, `apps/fgos/src/routing.rs` and `head_request.rs`).

## Facts

Every time main moves ahead of the main checkout, a confined supervisor mails lead:SUPERVISOR for the catch-up; it
stalls when that session cannot be woken (tier-9 lead, 2026-12-04 21:44). `land::catch_up`
(`packages/supervision/rust/src/land.rs`) already runs under the merge slot and is composed in the host; the head's
argv window refuses it today (`flag-not-forwarded`, `apps/fgos/src/routing.rs:754`), and the supervisor skill lists it
under Never.

## Steps

1. One row in `packages/session-host/contracts/head-permissions.v1.json`: `land --catch-up` allowed for the supervisor
   persona only, forwarded to the host's existing catch-up (no new verb, no second path); every other persona, and any
   other flag with it, stays refused.
2. Tests: through the socket, the supervisor's catch-up runs under the merge slot (a busy slot answers busy, as the host
   verb does); a lead's or secretary's `land --catch-up` is refused.
3. The supervisor skill (`core/skills/fgos-supervisor/SKILL.md`, its generated projections regenerated, never edited by
   hand) moves catch-up from Never to the verbs it runs.

## Verify

`cargo test -p fgos-session-host --test permissions`, `cargo test -p fgos-run-supervisor --test head_request` and the
skill projection check pass.
