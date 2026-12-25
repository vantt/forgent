# Phase 06: Notices and machine status

Capability: `code:implement`. Decisions D4, D7, D9, D10. Criteria 2 and 3 (host half).

## Inputs

- Phases 1, 3 and 5; in `apps/fgos/src/wiring`: `RepoLock` and the call of `watcher::tick` in `supervision.rs`, `presence heartbeat` there and `heartbeat_if_due` in `presence.rs`,
  the end of a branch land and of a paths land in `land.rs`, `answer` in `questions.rs`, `publish` in `mailbox_sync.rs`.

## Files it may write

The phase row's footprint in `plan.md`. The running plan `261222-1321-free-agent-slots-per-machine` also writes `supervision.rs` and
`presence.rs`; read main again first.

## Steps

1. Send `main-moved` once after a land that pushed. Send `question-answered` after an answer's event is really pushed (the waiting form again), from a detached child, so the verb does not wait.
2. Receiver `notice.rs`: do nothing when `watcher.enabled` is off. Wait 0 to 1 s at random. Take the lock `watcher`, the one the tick itself uses, by *waiting* for it (a second
   implementation of the tick's lock port), print `began`, then fetch events without pushing, with the waiting form of the event sync (the opportunistic one gives up when another sync
   runs), and run the same tick under that held lock. The fetch happens for every notice, so
   merged notices lose nothing.
3. The `presence heartbeat` verb, on every run and outside the "is it due" check of the heartbeat, only while the lock `message-bus` is held, `messageBus.enabled` is on and `endpoint.json` exists:
   - publish this machine's signed bridge record in this project's stream when the last own record *there* differs in endpoint or in signing key, then one event sync;
   - read the records of others;
   - while this project has no record of a confirmed machine, or that machine is not reachable over the link, fetch events after 5 minutes, then at growing intervals up to 1 hour. This also finds a changed key or address;
   - submit one `status` item with what presence already says (handle, sequence, and the free places once that plan has them).
4. Receiver `status.rs`: write the live register. Link up and link lost come from the bus as items of the same channel.
5. Tests: a delivered notice submits nothing; an unchanged endpoint publishes nothing; a second project publishes too; a new machine key publishes again; the watcher off; a tick started
   by the scheduler's verb delays the call and does not drop it; no bus, or a disabled one, means no extra fetch; two shared projects where only one has the record; another sync running; a failure in any of these never fails the land, the answer or the heartbeat.

## Verify

`cargo test --locked -p fgos --bin fgos message_bus`, `cargo test --locked -p fgos --test supervision_verbs`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit.
