# Phase 2: Short writes, claims and adds

Capability: `code:implement`. Serves criteria 1, 4, 5 and 6.

## Inputs

- `../../apps/fgos/src/wiring/identity_log.rs`: `StoreLog::append`, `read_stream`.
- `../../apps/fgos/src/wiring/backlog_host.rs`: `StoreItemLog`, `with_door`, `serialize_write`, `hold_write`, `add_env`.
- `../../apps/fgos/src/wiring/backlog_door.rs`: `append_all`, `add`, `set_artifact`, `claim`, `advance`, `handoff`,
  `take_over`, `release`, `record_claim`, `GitClaims`.
- `../../apps/fgos/src/wiring/portfolio.rs`: `add_row`, `BacklogAddEnv`.
- `../../packages/event-store/rust/src/append.rs`: the `StaleCursor` check (read only).

## Files this phase may write

The footprint of row 2 in `plan.md`.

## Steps

1. Let `StoreItemLog` keep the read it made before the lock and reuse it under the lock while the stream's own position
   is unchanged. Append with that position in the cursor, and extend the kept read with the appended event instead of
   reading the stream again. Other users of `StoreLog` keep today's behaviour.
2. Take the record lock around the position check, the checks that depend on the record, and the append; not around the
   whole verb. On a changed position release, read again and repeat; after three rounds read once under the lock. A
   caller's own `--base` still refuses `stale-base-version`.
3. Move every origin step of a claim, and the ref deletion of a closing `set`, before the lock. Remove
   `with_record_lock` and the `held` field of `GitClaims`. The fact after a successful origin step is appended against
   the current version: it never pushes twice.
4. A claim refused because origin already names this holder and this machine, while the record holds no such claim,
   records the missing fact and succeeds. A release that finds no ref, while the record still holds this holder's claim,
   records the release.
5. In `add_row`, take `backlog-add` (wait 40 s) around search and record, and the record lock around the record step only.
6. Raise `WRITE_WAIT_MS` to 40 s, below the 60 s limit of a head's verb. The final `lock-busy` says nothing was written;
   after a successful origin step it says which command to run again.
7. Replace `host_claim_publication_and_release_obey_the_record_lock_order` with the proof of criterion 1 for claims: the
   order it proved no longer exists. Keep its checks of the three recorded facts and of the free lock at the end.

## Verify

`cargo test -p fgos --test backlog_add --test backlog_door` and `cargo test -p fgos --test all backlog_door_schema`, then
`fgos coding test run --base 261224-2126-short-record-lock-holds/plan`. For criterion 5, run the named test 20 times with
`TMPDIR` on disk, in batches that run side by side. Pass: all green, with the assertions of the two existing concurrency
tests unchanged. Record the longest hold the tests wrote in the phase report.

## Rollback

Revert the phase commit.
