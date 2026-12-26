# Phase 4: Claims, presence and mail bodies leave the store's lock

Capability: `code:implement`. Decisions: X1, criterion 6, D2 (claims stay on origin; only their lock changes).

## Inputs
- Discussion F3, F3a, F3b, X1; row `p-r3th6yhciw`.
- `GitClaims::on_ref` in `apps/fgos/src/wiring/backlog_door.rs`; `mailbox_body.rs` (`publish` under `SEAL_NAME`);
  `HolderAuthority::new` in `packages/git/rust/src/publication.rs`; `packages/holder-lock/contracts/lock-registry.v1.json`;
  `docs/platform/git/spec.md` sections 9 to 11 (lock ranks, publication supersession).

## Files
`packages/git/**`, `packages/holder-lock/**`, `packages/store/rust/store/**` (it calls the port: `seal`, `sync`, `refspec`),
`apps/fgos/src/wiring/{backlog_door,mailbox_body,presence}.rs`, `apps/fgos/src/wiring/doctor/git.rs`, `apps/fgos/src/main.rs`,
`apps/fgos/tests/{backlog_door,mailbox_routes}.rs` (the latter holds `event-seal` to block a mail body), `packages/execution/node-addon/**`.

## Steps
1. Write down every lock a caller of the publication port holds when it takes the ref lock today, from the code, before
   choosing ranks. No caller may hold two ref locks at once.
2. Add the registry rows `claim-ref`, `presence-ref`, `mail-body-ref`, all at rank 59: above `event-seal` (58), below `state`
   (60). The lock component refuses an equal rank, so 59 allows `event-seal` and then one of them, and never two of them.
3. Replace the ref names inside `packages/git` by a table of ref families (prefix, lock, fetch mapping) that each owner
   declares and the host hands in (G1), also in `remote.rs:12-28` and `wal.rs:1410`. The port takes the lock its family names and refuses any other pairing. The recovery log binds an operation to that lock name.
4. The recovery log binds each operation to the lock's name and path, and admission checks every kept chain of the ref, also
   finished ones (`publication.rs`, `admit_pending`). So accept the old binding for the three classes: look for an
   old chain before taking the new lock, since 58 cannot follow 59; finish an unfinished chain while holding `event-seal` and
   then the new lock, and compact finished ones. Mail bodies never compact today, so the first body after an upgrade would
   fail: from now on compact a finished body chain at once, as claims do. That also keeps a development run in a linked
   worktree, which shares this log, from blocking the active release. Test with a finished and an unfinished chain written by the old code.
   Add the way back as a function of `packages/git` that finishes and compacts the chains of all three classes under the new
   locks; `revert-conversion` calls it (phase 24), and `fgos internal git drain-ref-chains` runs it alone.
   If `refs/fgos/allocator/seat` exists by then (plan `261226-1826-allocator-ledger-and-board`), it is a family of its own; if
   not, adding it later is one row. Claim code may already be in `apps/fgos/src/wiring/origin_ref.rs`.
5. Move the outside users, delete their use of `SEAL_NAME`, and hold the new lock only around local ref work, never across a
   fetch or push.
6. During an upgrade an old process still guards a claim ref with `event-seal`. The compare-and-swap on the ref and origin's
   refusal of a non-fast-forward push already decide between them; prove it with an old-style and a new-style writer racing.

## Verify
`fgos coding test run --base store-fast-front/plan`. Pass: a sync stalled on its remote does not delay a claim read (test with a
remote that never answers), rank violations are refused, and steps 4 and 6 have tests,
and the previous release's binary writes a claim, a presence and a mail body after the way back.

## Rollback
Run the way-back verb of step 4, then revert.
