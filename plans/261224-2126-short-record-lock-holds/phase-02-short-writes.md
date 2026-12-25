# Phase 2: Short writes and adds

Capability: `code:implement`. Serves criteria 1, 6 and 7.

## Inputs

- `../../apps/fgos/src/wiring/identity_log.rs`: `StoreLog::append`, `admit_write`, `read_stream`.
- `../../apps/fgos/src/wiring/backlog_host.rs`: `StoreItemLog`, `with_door`, `serialize_write`, `hold_write`, `add_env`.
- `../../apps/fgos/src/wiring/portfolio.rs`: `add_row`, `open_rows`, `BacklogAddEnv`.
- `../../packages/event-store/rust/src/append.rs`: the `StaleCursor` check (read only).

## Files this phase may write

The footprint of row 2 in `plan.md`.

## Steps

1. `StoreItemLog` gets a kept read: made before the lock together with the write admission, reused under the lock, and
   extended with each appended event. Its appends carry the stream's own position. "No position yet" (a new store) is
   compared as a value of its own. Other users of `StoreLog` keep today's behaviour.
2. In `with_door`, which stays the owner of the lock: read, take the lock, compare the position, and run the whole verb in
   that one hold. On a changed position let go, read again and retry until the deadline. Read the plan files a
   `set --status done` needs (`citing_of`) before the lock. Claim commands keep today's path until phase 3.
3. After letting go, confirm with one fresh read that the written keys were accepted; else answer `stale-base-version`,
   and for an add take its pending file back, as today.
4. One deadline of 45 s per command, shared by every lock wait, replaces `WRITE_WAIT_MS`. The final `lock-busy` says that
   nothing was written, and that the record kept changing when no holder was met. `hold_write` keeps its signature, so the checkpoint is unchanged in this phase.
5. In `add_row`, take `backlog-add` around search and record, waiting at most 30 s for it, and the
   record lock for the record step only, which always gets at least 5 s. The add tests stop passing `hold_write` as the
   outer hold.
6. `open_rows` reads the pending files before the tracked ones and skips a file that vanished in between, so a row that a
   checkpoint is moving is always seen.

## Verify

`cargo test -p fgos --test backlog_add --test backlog_door` and `cargo test -p fgos --test all backlog_door_schema`, then
`fgos coding test run --base 261224-2126-short-record-lock-holds/plan`. For criterion 6, run the named test 20 times with
`TMPDIR` on disk, a few side by side. Pass: all green, with the assertions of
`concurrent_writers_through_the_record_lock_end_with_one_accepted_and_the_rest_refused` unchanged. Record the longest hold
the tests wrote in the phase report.

## Rollback

Revert the phase commit.
