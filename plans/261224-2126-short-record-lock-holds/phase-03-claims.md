# Phase 3: Claims outside the record lock

Capability: `code:implement`. Serves criteria 1, 4, 5 and 7.

## Inputs

- `../../apps/fgos/src/wiring/backlog_door.rs`: `set_artifact`, `ends_claim`, `claim`, `advance`, `handoff`, `take_over`,
  `release`, `check_claim_kept`, `record_claim`, `GitClaims` (`publish`, `publish_doc`, `delete`).
- `../../apps/fgos/src/wiring/backlog_host.rs`: `with_door`, `serve_call`, `may_end_claim`.
- `../../packages/git/rust/src/remote.rs`: the push resolves the local ref when it runs (read only).
- `../../packages/work-item/rust/src/model/view.rs`: a release event clears the claim whoever holds it (read only).

## Files this phase may write

The footprint of row 3 in `plan.md`.

## Steps

1. A claim command, and a `set` that ends a claim, takes `item-claim`, checks, does its origin step, then appends its fact
   through the short write of phase 2. Split each claim method into an origin step and a record step; `backlog_host.rs`
   takes the record lock between them. `Door` gets no new field, and the combined methods stay for the checkpoint's
   `PublishedClaim`. Pass the time left to the `event-seal` waits; start the origin step only with 20 s left, and give the
   record step at least 5 s. Remove `with_record_lock` and the `held`
   field of `GitClaims`.
2. After a push, confirm that origin holds the commit this command made (`nonce`). If not, answer as for a claim someone
   else holds, and record nothing.
3. Under the record lock, append a release only while the recorded claim has the holder and epoch that were released.
   When it does not, a newer claim stands: `--release` answers success and writes nothing, and a `set` is refused
   and writes nothing.
4. Judge a caller's `--base` once, before the origin step, and append against the current version. A recognised repeat of a
   claim command skips that check. Make a repeat complete the missing fact, with no second push: claim (origin names this
   holder, machine and session handle, and the record lacks that claim), advance (the same, and origin's base is the one
   asked for; otherwise it is a new advance and pushes), release (no ref, the record still holds this claim), handoff (origin names the receiver, handed by this
   machine), take-over (origin names this holder and machine at a higher epoch than the record), and
   `set --status ready|done|withdrawn` (the ref is gone, the record still holds the claim). `GitClaims::publish` answers a
   taken ref with `held-claimed`, not `claim-exists`; handle the real code.
5. A `lock-busy` after a finished origin step names the command to run again. For a `set` that text carries
   `--base <version it read>`, so a repeat after a newer claim is refused `stale-base-version` before it touches origin.
6. Replace `host_claim_publication_and_release_obey_the_record_lock_order` with the proof of criterion 1 for claims: the
   order it proved no longer exists. Keep its checks of the three recorded facts and of the free lock at the end.

## Verify

`cargo test -p fgos --test backlog_door` and `cargo test -p fgos --test all backlog_door_schema`, then
`fgos coding test run --base 261224-2126-short-record-lock-holds/plan`. Pass: all green, including the two-machine claim
tests with their assertions unchanged.

## Rollback

Revert the phase commit.
