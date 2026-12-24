# Phase 06: Notices and machine status

Capability: `code:implement`. Decisions D4, D7, D9, D10. Criteria 2 and 3 (host half).

## Inputs

- Phases 1 and 3; in `apps/fgos/src/wiring`: `job_lock` in `scheduler.rs`, the watcher tick and `presence heartbeat` in
  `supervision.rs`, the end of a branch land and of a paths land in `land.rs`, `answer` in `questions.rs`, and `publish` in
  `mailbox_sync.rs` as the example of an event sync.

## Files it may write

The phase row's footprint in `plan.md`. The running plan `261222-1321-free-agent-slots-per-machine` also writes `supervision.rs` and
`presence.rs`; read main again first.

## Steps

1. Send `main-moved` once after a land that pushed. Send `question-answered` after an answer's event is pushed, from a detached
   child, so the verb does not wait.
2. Receiver `notice.rs`: do nothing when `watcher.enabled` is off. Wait 0 to 1 s at random. For `question-answered`, fetch events
   without pushing. Wait for `scheduler-job:detect`, then run the same tick as `fgos watcher tick`. The bus already merges, so no
   counting is needed here.
3. The `presence heartbeat` job, on each run: sign and publish this machine's bridge record when `endpoint.json` changed, followed by
   one event sync; read the records of others; while a confirmed machine has no record yet, fetch events at most every 5 minutes;
   submit one `status` item with what presence already says (handle, sequence, and the free places once that plan has them).
4. Receiver `status.rs`: write the live register. Link up and link lost come from the bus as items of the same channel.
5. Tests: a delivered notice submits nothing; an unchanged endpoint publishes nothing; the watcher off; a tick already running delays
   the call and does not drop it; a failure in any of these never fails the land, the answer or the heartbeat.

## Verify

`cargo test --locked -p fgos --bin fgos message_bus`, `cargo test --locked -p fgos --test supervision_verbs`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit.
