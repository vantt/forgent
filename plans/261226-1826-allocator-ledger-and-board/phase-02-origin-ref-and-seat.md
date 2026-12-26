# Phase 2: One door for refs on origin, the seat, one discussion address

Capability: `code:implement`. Decisions: D13, D22. Criteria 21, 22 (seat), 35.

## Inputs
- `GitClaims` (`apps/fgos/src/wiring/backlog_door.rs`, from `impl GitClaims` to `delete`), `wiring/presence.rs`,
  `delete_claim_ref` (`packages/git/rust/src/remote.rs`), `discussion_id` and `discussion_status_on_record`
  (`packages/supervision/rust/src/portfolio.rs`), `plans/backlog/p-7mquufufe4-*.md`.
- **Starts after land point 2 of `261226-1756-store-fast-front`** (its phase 4). That phase gives claims and presence locks of their own
  and puts the ref families in a table; this phase builds on both and changes neither.

## Files
`apps/fgos/src/wiring/{origin_ref,allocator_seat,mod,backlog_door,backlog_host,presence}.rs`,
`packages/git/rust/src/{remote,publication}.rs`, `packages/supervision/rust/src/portfolio.rs` and `tests/portfolio.rs`,
`apps/fgos/tests/backlog_door.rs`, `packages/git/rust/tests/publication.rs` (the owning proof of each ref family),
`packages/work-item/rust/src/model/{event,item,view}.rs`, `packages/work-item/rust/tests/**`, `packages/work-item/contracts/**`,
`packages/holder-lock/contracts/lock-registry.v1.json`.

## Steps
1. Move the signed read, the compare-and-swap publish, the take-over and the delete out of `GitClaims` into `origin_ref.rs`,
   with the ref name and the signature domain as arguments. `GitClaims` and presence call it; the old bodies are deleted.
2. Give every claim an id of its own, the commit that made it, and record it beside the epoch as an optional field of the claim
   fact. Prove that the previous release reads a claim event that carries it.
3. Add the seat as one row of the table of ref families, with its own lock at the rank of the claim lock. Write it over the shared door: `refs/fgos/allocator/seat`, holding machine, epoch and the time of the last run that
   succeeded, under a signature domain of its own. Take it when absent, at an epoch above the highest one in the ledger.
4. Renew the time at most every sixth of `supervisor.claimTakeoverAfterSec`, only after a run that succeeded. Another machine takes
   the seat over, epoch plus one, when that value has stood unchanged past the limit on its own clock, also when the
   holder's presence is fresh: a live machine whose allocator fails must not keep it. A holder that knows it cannot run (watcher off)
   gives it up by writing an empty holder. The ref is never deleted.
5. Read the seat with the short lock wait presence uses (500 ms). A busy lock skips this run; it never reads as "no holder".
6. One discussion, one address: the item door resolves the short form to the directory form, for status, wake view and claims, and
   the latest status wins. The ref on origin keeps the directory form, which every release writes today, so an old and a
   new release still exclude each other. A short-form ref, if one exists, is honoured and released under its own name.
7. Test with two clones and one bare origin: a race for the seat; a stale holder replaced once; a live holder whose runs fail,
   replaced; an old-style planner claim against a new one, in both orders; both address forms meeting in one claim.

## Verify
`cargo test -p fgos --test backlog_door`, `cargo test -p fgos-supervision portfolio`, then
`fgos coding test run --base allocator-ledger-and-board/plan`. Pass: every existing claim and presence test is green unchanged,
and `git grep` finds one `push_refs` caller for our refs.

## Rollback
Revert. The seat ref stays and nothing reads it; claims keep the form the previous release reads.
