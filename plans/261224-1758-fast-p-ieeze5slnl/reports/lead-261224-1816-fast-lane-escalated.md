# Row p-ieeze5slnl does not fit the fast lane

Nothing was built: no case, no worktree, no code change. The plan is withdrawn and the row needs the full path.

## Rule that stopped it

The files the row's "Done when" needs were put into a copy of `plan.md` and checked with
`fgos coding plan check <plan> --only fast-lane --input -` (the rule `supervisor widen` applies; no widen was sent). Answer:

- `fast-lane-not-small: packages/holder-lock/contracts/lock-registry.v1.json matches a guarded path`
- `fast-lane-not-small: 11 code paths (maxFiles is 6)`

## Who holds `work-item-record` through slow work (read in code, not measured)

| Holder | Slow work under the lock | Where |
|---|---|---|
| `backlog checkpoint` | fetch and fast-forward, render, git land, settle | `checkpoint` in `apps/fgos/src/wiring/backlog_checkpoint.rs` |
| `session write` of a rendered file | the same sync and land, for one file | `land_reverse_loaded`, same file |
| `backlog claim`, `--advance`, `--release` | inspect, fetch and push of the claim ref on origin | `with_door` in `backlog_host.rs`; `GitClaims` in `backlog_door.rs` |
| `backlog add` | the near-duplicate search | the `env.hold` call in `portfolio.rs` |

`checkpoint` and `land_reverse_loaded` take the lock after the merge slot, so they do not hold it while waiting for the
slot. The row's note names only the checkpoint; fixing only that leaves the claim and the add.

## What the full plan has to settle

1. **Checkpoint.** Render from a fixed store position, land without the lock, then settle against that position. Two
   behaviours rely on today's hold: a write between render and settle must not be recorded as rendered, and
   `supervisor widen --withdraw` (`run_withdraw` in `supervision.rs`) must not answer success while a checkpoint lands
   the path it takes back.
2. **Claim.** The lock registry states that claim publication runs inside this lock, and
   `test/holder-lock/registry-contract.test.mjs` holds that rank order. Moving the push out changes a contract. A push
   that succeeds with no event appended afterwards needs a recovery rule.
3. **Add.** The lock stops two adds of one idea from both passing the search. Searching outside it needs a recheck
   under the lock.
4. **Busy answer.** The refusal already names the holder's pid and verb (`packages/holder-lock/rust/src/scope.rs`), not
   how long it has held. The wait is one fixed 10 s (`WRITE_WAIT_MS`). The run supervisor already queues a busy
   `session write` on a ticket; check whether that can serve here before adding a queue.
5. **Hold time.** I found no record of hold times in the code read. "Longest hold under one second in a day" can only be
   proven on an activated release, so it needs a `[live-proof]` mark and an owner.

`docs/platform/work-state/spec.md` ("Render and reverse load") states that the checkpoint holds the lock from its sync
to its settle, and has to change with item 1.
