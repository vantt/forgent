# Phase 4: Claims, presence and mail bodies leave the store's lock

Capability: `code:implement`. Decisions: X1, criterion 6, D2 (claims stay on origin; only their lock changes).

## Inputs
- Discussion F3, F3a, F3b, X1; row `p-r3th6yhciw`.
- `GitClaims::on_ref` in `apps/fgos/src/wiring/backlog_door.rs`; `mailbox_body.rs` (`publish` under `SEAL_NAME`);
  `HolderAuthority::new` in `packages/git/rust/src/publication.rs`; `packages/holder-lock/contracts/lock-registry.v1.json`;
  `docs/platform/git/spec.md` sections 9 to 11 (lock ranks, publication supersession).

## Files
`packages/git/**`, `packages/holder-lock/**`, `apps/fgos/src/wiring/{backlog_door,mailbox_body,presence}.rs`,
`apps/fgos/tests/backlog_door.rs`, `packages/execution/node-addon/**`.

## Steps
1. Write down every lock a caller of the publication port holds when it takes the ref lock today, from the code, before
   choosing ranks. No caller may hold two ref locks at once.
2. Add the registry rows `claim-ref`, `presence-ref`, `mail-body-ref`, in the band of `event-seal` (58), under the same
   rule: never beneath `state` or `event-append`.
3. Let the publication port take the lock named by the class of the ref (`refs/fgos/claims/`, `/presence/`,
   `/mail-bodies/`, `/events/`) and refuse any other pairing. The recovery log binds an operation to that lock name.
4. Make recovery accept an unfinished operation an older release logged under `event-seal` for one of the three classes:
   it takes both locks in rank order to finish it. Test it with a log written by the old code.
5. Move the outside users, delete their use of `SEAL_NAME`, and hold the new lock only around local ref work, never across a
   fetch or push.
6. During an upgrade an old process still guards a claim ref with `event-seal`. The compare-and-swap on the ref and origin's
   refusal of a non-fast-forward push already decide between them; prove it with an old-style and a new-style writer racing.

## Verify
`fgos coding test run --base store-fast-front/plan`. Pass: a sync stalled on its remote does not delay a claim read (test with a
remote that never answers), rank violations are refused, and steps 4 and 6 have tests.

## Rollback
Revert. An operation left unfinished under a new lock name must be finished first: run any claim verb of the new release once.
