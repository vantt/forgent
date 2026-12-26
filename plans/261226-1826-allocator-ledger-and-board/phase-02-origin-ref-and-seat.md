# Phase 2: One door for refs on origin, the seat, one discussion address

Capability: `code:implement`. Decisions: D13, D22. Criteria 21, 22 (seat), 35.

## Inputs
- `GitClaims` (`apps/fgos/src/wiring/backlog_door.rs`, from `impl GitClaims` to `delete`), `wiring/presence.rs`,
  `delete_claim_ref` (`packages/git/rust/src/remote.rs`), `discussion_id` and `discussion_status_on_record`
  (`packages/supervision/rust/src/portfolio.rs`), `plans/backlog/p-7mquufufe4-*.md`.
- `plans/261226-1756-store-fast-front/phase-04-ref-locks.md`: it changes the lock these refs take. Read whether it landed.

## Files
`apps/fgos/src/wiring/{origin_ref,allocator_seat,mod,backlog_door,backlog_host,presence}.rs`,
`packages/git/rust/src/{remote,publication}.rs`, `packages/supervision/rust/src/portfolio.rs` and `tests/portfolio.rs`,
`apps/fgos/tests/backlog_door.rs`.

## Steps
1. Move the signed read, the compare-and-swap publish, the take-over and the delete out of `GitClaims` into `origin_ref.rs`,
   with the ref name and the signature domain as arguments. `GitClaims` and presence call it; the old bodies are deleted.
2. Write the seat over it: `refs/fgos/allocator/seat`, holding machine, epoch and time under a signature domain of its own.
   Take it when absent; keep it when ours with no push; take it over, epoch plus one, when the holder's presence is stale or
   retired. An unknown presence is never taken over and is reported.
3. The seat needs no heartbeat of its own: the holder's presence is the proof of life.
4. Give a discussion one address, the short `discussion:ds-<id>`, at the item door: status reads, writes and claims resolve
   either form to it, and the latest status wins. A claim ref already on origin under the directory form is found, honoured
   and released under its own name; new ones use the short form.
5. Test: two clones with one bare origin race for the seat; one wins and the other names it; a stale holder is replaced once;
   both address forms meet in one claim, with an old-form ref already on origin.

## Verify
`cargo test -p fgos --test backlog_door`, `cargo test -p fgos-supervision portfolio`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: every existing claim and presence test is green unchanged,
and `git grep` finds one `push_refs` caller for our refs.

## Rollback
Revert; delete `refs/fgos/allocator/seat` on origin only if it is in the way. A claim taken under the short form is still a
claim the previous release reads by that address.
