---
contract: plan-v1
title: "A backlog write waits for a short append, never for a git land, a push or a search"
status: withdrawn
blockedBy: []
base: a8ee012430f5b4c919ba992c329a5af011cd8df4
footprint:
  - packages/holder-lock/rust/src/port.rs
  - packages/holder-lock/rust/src/scope.rs
  - packages/holder-lock/rust/tests/scope_rank.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/holder-lock/contracts/holder-lock.port.v1.json
  - test/holder-lock/registry-contract.test.mjs
  - docs/platform/holder-lock/spec.md
  - apps/fgos/src/wiring/identity_log.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/backlog_add.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/backlog_door_schema.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/work-state/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261224-2126-short-record-lock-holds.md
  - plans/261224-2126-short-record-lock-holds/**
source:
  - p-ieeze5slnl
  - p-ln6kvsltgm
created: 2026-12-24
---

# A backlog write waits for a short append, never for a git land, a push or a search

## Withdrawn

Withdrawn on 2026-12-25 before any code was written: plan `261224-2100-work-item-record-lock-short-holds` landed the same
change first (`fadc582c82`, `bd2f8ea3d6`) and closed `p-ieeze5slnl`. The rest of this file is the old scope, kept as history.

`p-ln6kvsltgm` needs no further code. That change moved the search of an add out of `work-item-record`; adds queue among
themselves on `work-item-effect--add`, for up to 30 s instead of 10 s. Measured on fg-server at `69501eef8f`, debug build,
`TMPDIR` on ext4, assertions unchanged, the test
`two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate`:

| run | passed | whole test |
|---|---|---|
| 20 runs, one at a time | 20 of 20 | 14.2 to 32.0 s |
| 20 runs, four at a time | 20 of 20 | 16.6 to 38.3 s |

Limit that stays: the wait is bounded, so an add whose turn does not come within 30 s is still refused `lock-busy` with
nothing written. Not measured: fg-server2, where the row was first seen, and a slower disk.

Mode: high-risk (flags: concurrency, existing covered behaviour, public contract, data written by every project). Not
smaller: the lock's holders share one rule, and fixing only the checkpoint leaves the claim and the add.

## Outcome

One lock (`work-item-record`) protects the record of backlog rows, plans and discussions. Today some commands keep it
while they do slow work: a checkpoint through its whole git land, a claim through its push to origin, an add through its
similarity search. Every other writer waits 10 s and is refused `lock-busy`.

After this plan the lock covers only "check that nothing changed, then append". The slow work runs before or after it. A
writer that meets a busy lock waits inside its own call and gets one answer: written, or one refusal that says nothing
was written, who holds the lock and for how long. Every lock's hold time is recorded.

## Acceptance criteria

1. [core] No holder keeps `work-item-record` while git lands, syncs or runs a write admission, origin is contacted, a
   merge slot is waited on, the whole record is read, a similarity search runs, or an owner question is filed. Proofs, each
   of which completes a second write while the first command is stopped inside its slow step:
   `a_backlog_write_lands_while_a_checkpoint_is_landing` and `a_backlog_write_lands_while_a_session_write_is_landing`
   (backlog_checkpoint.rs), `a_backlog_write_lands_while_a_claim_is_being_pushed` (backlog_door.rs),
   `a_backlog_write_lands_while_an_add_is_searching` (backlog_add.rs).
2. [core] A write made between a checkpoint's render and its settle is neither lost nor recorded as rendered: the next
   checkpoint renders it, and a later hand edit of the same field asks the owner instead of replacing it. A deferred write
   whose target changed meanwhile is not applied over it; the answer's warnings name it. Proof:
   `a_write_between_render_and_settle_is_kept_and_rendered_next` (backlog_checkpoint.rs).
3. [core] `fgos supervisor widen --withdraw` never answers success for a path a checkpoint is landing. Proof:
   `a_withdraw_waits_for_a_landing_checkpoint` (supervision_verbs.rs).
4. [core] Of two sessions on one machine that claim one plan at once, exactly one succeeds. Proof:
   `two_claims_on_one_machine_end_with_one_holder` (backlog_door.rs).
5. [core] When the origin step of a claim, `--advance`, `--release`, `--handoff`, `--take-over` or a claim-ending
   `set --status` succeeded and its record step did not, the same command run again by the same holder completes it. Another
   holder is still refused, and a late release never clears a newer claim. Proof:
   `a_repeated_claim_command_completes_a_missing_record_fact`, one case per command (backlog_door.rs).
6. [core] Two adds of one idea at once end with one row and one `near-duplicate` refusal, also when a search takes 15 s.
   Proof: `two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate` passes 20 of 20 runs with
   `TMPDIR` on disk, its assertions unchanged, plus a case with a slowed search (backlog_add.rs).
7. [core] A backlog write waits for busy locks by itself, 45 s in all, then answers one `lock-busy` that names the
   holder's pid, its verb with the subcommand (`fgos backlog checkpoint`) and how long it has held the lock, and says
   nothing was written, or which command to run again after a finished origin step. Proof:
   `a_busy_lock_names_its_holder_and_how_long_it_has_held` (scope_rank.rs) and the refusal case in backlog_door.rs.
8. [core] The time a registry lock is held is recorded when its exclusive holder lets it go. Proof:
   `a_released_lock_records_its_hold` (scope_rank.rs).
9. [core][live-proof: supervisor] On fg-server2, the longest hold of `work-item-record` in 24 hours of normal use after
   the release is activated is under one second, read from `.fgos/locks/work-item-record.holds.jsonl`.
10. [core] `docs/platform/work-state/spec.md`, `docs/platform/supervision/spec.md`, `docs/platform/holder-lock/spec.md` and
    the lock registry state the new rules.

## Non-goals

- The `event-seal` lock and the watcher's 10 s waits on it (`p-r3th6yhciw`).
- Making a checkpoint faster, or its 60 s limit in a confined head (`p-b2gs5epuy2`). It stops blocking other writers; it
  takes as long as before.
- The speed of the similarity search, and of a watcher or keeper pass (`p-n6navlplnv`).
- A background queue of writes: a write that has answered is written, as today.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Hold stamp, hold record and held time in the busy text | `holder-lock` | at the one place a handle is made and dropped; at: packages/holder-lock/rust/src/port.rs |
| Registry rows `backlog-add` (rank 56) and `item-claim` (rank 35) | `holder-lock/lock-registry.v1` | order adds among themselves and claims among themselves; the record lock stays the only lock of the record |
| Read before the lock, checked under it | `work-item` | uses the event store's own stale-position check; at: apps/fgos/src/wiring/identity_log.rs |
| Claim publication outside the record lock | `work-item` | origin decides between machines, `item-claim` between sessions of one machine; at: apps/fgos/src/wiring/backlog_door.rs |
| Checkpoint from one snapshot, settled against it | `work-item` | reuses the snapshot, overlay and render position that exist; at: apps/fgos/src/wiring/backlog_checkpoint.rs |

## Design

**Who holds the lock through slow work** (read in code): `checkpoint` and `land_reverse_loaded` in
`backlog_checkpoint.rs` (sync, land, settle, and `ask_through_cli`, which starts another `fgos`); every `claim` verb and a
closing `set`, through `with_door` in `backlog_host.rs` and `GitClaims` in `backlog_door.rs`; `add_row` in `portfolio.rs`
(search). `run_withdraw` in `supervision.rs` holds it briefly.

**A write.** Before the lock: run the git write admission, read and fold the record, read any plan files the verb needs. Under
the lock: compare the stream's own position. Unchanged means what was read is still true, so the whole verb, all its checks
and all its appends, runs in this one hold against the kept read. Changed means let go, read again, retry until the time
budget ends; the whole record is never read under the lock. A budget that ends this way, with no holder met, answers
`lock-busy` and says the record kept changing. The event store already refuses an append at a stale position
(`StaleCursor`); `StoreLog::append` drops that position from its cursor today, and the new path keeps it. After letting go,
one fresh read confirms the event was accepted: another machine's event may have won, and that answers
`stale-base-version`, as now.

**Time budget.** A head's verb is stopped after 60 s, so all lock waits of one command, `event-seal` included, share one
deadline of 45 s. An add waits at most 30 s for `backlog-add`, which leaves time for its search. A claim starts its origin
step only with 20 s left, else it refuses with nothing done. After a search or an origin step the record step always gets
at least 5 s.

**A claim.** `item-claim` is held from the first origin step until the fact is appended; only claim commands wait on it.
The record lock covers the append alone. The push names the shared local ref, so a session could push another's commit and
be told it succeeded. The lock prevents that among new binaries, and a check that origin holds this command's own commit
(its `nonce`) catches a mix-up with an old binary in one of the two orders (see Risks). A release is recorded only while the recorded claim is still
the one released.

**An add.** Adds hold `backlog-add` around search and record. The record lock covers the record step alone.

**A checkpoint.** The merge slot still orders checkpoints and `session write`. Within a 30 s budget it reads the record first, then under the
record lock checks the position and lists pending files and widens: one snapshot. It renders and lands from that snapshot
with the lock free. Deferred writes settle in short holds, each against the version the snapshot had, with one 30 s budget
for all their waits because the merge slot is held. What does not settle becomes a warning and keeps no render record, so
the next checkpoint reads it again. The position saved with a render is found in the real stream, per target: the first
event on that target (or its phases) that is neither in the snapshot nor written by this settle, or the end. Owner questions are filed with no lock held.

**A withdraw** takes the merge slot, then the record lock. This is a change: it now also waits behind any other land on that
branch, up to its budget, then refuses `lock-busy` with nothing changed.

**Hold time.** Taking a lock exclusively sets the lock file's modification time; a refusal reads it, and leaves it out when
it is older than the holder's process. Letting go appends one line (`at`, `heldMs`, `pid`, `verb`) to
`<registry name>.holds.jsonl` beside the lock file, before the unlock. One file per registry name, not per lock file, so
single-use locks add no files. At 1 MiB the newer half is kept. A failed write is ignored.

**Alternatives rejected.** Origin alone deciding a claim: false within one clone (above). A longer wait alone: writers would still stand behind a land of minutes. A queue in the run
supervisor (`wait_busy`): it serves heads only and answers later. Observe records for holds: one file per process, a
folder `p-n6navlplnv` already names as too large.

**Prior art.** The lock came with `bc00ac6954`; claim publication joined it with `e39a049419`. The stale-position check was
dropped from the shared log by `49ca4a0164`, for a stream whose writers did not need it.

impact-analysis: full (GitNexus present). Callers were cross-checked by text search.

### Risk map

| Part | Risk | What proves it |
|---|---|---|
| A check judged on a stale read | high | existing `concurrent_writers_through_the_record_lock_end_with_one_accepted_and_the_rest_refused`, unchanged |
| Checkpoint loses or overwrites a write | high | criterion 2; existing `a_row_blocked_between_load_and_settle_keeps_its_value_and_never_stops_a_later_land` and `a_checkpoint_started_while_another_settles_waits_and_cannot_revert_its_import` |
| Two holders on one machine | high | criterion 4 |
| Claim moved on origin, fact missing | medium | criterion 5 |
| A hold passes one second: slow disk sync, or up to 5 s on the store's own `event-append` lock | medium | criterion 9 |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record and name lock holds](phase-01-lock-holds.md) | - | packages/holder-lock/rust/src/port.rs, packages/holder-lock/rust/src/scope.rs, packages/holder-lock/rust/tests/scope_rank.rs, packages/holder-lock/contracts/lock-registry.v1.json, packages/holder-lock/contracts/holder-lock.port.v1.json, test/holder-lock/registry-contract.test.mjs, docs/platform/holder-lock/spec.md | 1 | draft |
| 2 | [Short writes and adds](phase-02-short-writes.md) | 1 | apps/fgos/src/wiring/identity_log.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_add.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, packages/work-item/contracts/backlog-door.v1.json | 2 | draft |
| 3 | [Claims outside the record lock](phase-03-claims.md) | 2 | apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, packages/work-item/contracts/backlog-door.v1.json | 3 | draft |
| 4 | [Checkpoint, session write and withdraw](phase-04-checkpoint.md) | 3 | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/supervision_verbs.rs | 4 | draft |
| 5 | [Integrate and close](phase-05-integrate.md) | 4 | docs/platform/work-state/spec.md, docs/platform/supervision/spec.md, packages/work-item/contracts/backlog-door.v1.json, packages/host-runtime/contracts/command-manifest.json, changelog.d/261224-2126-short-record-lock-holds.md | 5 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land 261224-2126-short-record-lock-holds/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Criterion 8 is narrower than "the time each lock is held is recorded": a hold ended by killing its process, a shared hold, the `hot-mutex` locks, locks the registry does not name (such as `discover`, `keeper`, `scheduler-job`), locks taken through the Node addon, and the time a child keeps a lent lock leave no record. | pending |
| Criteria 6 and 7 are narrower than "whatever the disk speed" and "queued or retried": the waits end at 45 s in all, 30 s of them for other adds, so an add behind searches that take longer is refused `lock-busy` with nothing written. | pending |

### Split
Five serial phases and one land: each layer stands on the one below, and one revert undoes all of it, because no stored
format changes.

## Owner questions

None asked yet.

## Reality check

Reader: two fresh agents that did not write the plan and wrote no file: a reality check and a red team. Both read the first
landed draft (01a6868070) and then the revision (5aeff41219). The last edits, which answer that second reading, were not
read again.
Worst case: a hold still passes one second when the disk sync stalls or the store's `event-append` lock is busy (up to 5 s);
one such hold in the day fails criterion 9. In a queue of adds with 15 s searches, about the fourth is refused after 30 s.
A checkpoint takes as long as before (about 3 minutes once, `p-b2gs5epuy2`) but no longer blocks writers.
Not checked: no build or test was run and no race was reproduced, all are from reading; real hold times (none are recorded
today, and a 55 s sample saw no hold); how many record writes happen in a day; the time of one record read under load.

| finding | disposition |
|---|---|
| Both: two claims on one machine can both succeed, because the push reads the shared local ref | accepted: checked in `remote.rs`; `item-claim` lock, own-commit check, criterion 4 |
| Red team: a late release clears a newer holder's claim | accepted: checked in `view.rs`; same lock and a re-check, criterion 5 |
| Red team: without the re-read, a dropped write is answered as written | accepted: the re-read stays, after the lock |
| Red team: the saved render position counts deferred writes and can skip another writer's | accepted: position taken from the real stream for each target, criterion 2 extended |
| Red team: locking each append makes "nothing was written" untrue | accepted: one hold covers all appends of a command |
| Reality check: the snapshot, the fallback read and the git admission stay under the lock | accepted: all three moved out; the fallback is gone |
| Both: waits add up past the 60 s limit | accepted: one 45 s deadline per command, 30 s for a settle |
| Both: handoff, takeover and `set ready` cannot be completed by a repeat | accepted: criterion 5 names every command |
| Red team: an old withdraw beside a new checkpoint can still answer success | accepted: the checkpoint warns about it, and the risk note is corrected |
| Both: withdraw now waits behind other lands, and `merge-slot-busy` is not mapped | accepted: stated as a change; mapped to `lock-busy` |
| Both: the refusal prints `fgos backlog` without the subcommand | accepted: criterion 7 |
| Both: hold files pile up for single-use locks | accepted: one file per registry name |
| Reality check: 256 KiB may not cover a day | accepted: 1 MiB, and the live proof counts only when the file covers 24 hours |
| Reality check: an add's search can miss a row while a checkpoint moves it | accepted: pending files are read first, phase 2 |
| Reality check: four narrowings of the rows are not listed | accepted: two fixed in the criteria, two put to the owner |
| Reality check: phase 2 is too large and does not say where the lock sits | accepted: split; the lock stays in `backlog_host.rs` |
| Reality check: four active plans share files | accepted: named under Risks |
| Red team: the supervision spec and a comment say the fast-lane check runs under the lock | accepted: phases 4 and 5 |
| Second reading, both: one position for all renders asks false owner questions | accepted: taken per target, phase 4 step 4 |
| Second reading: a claim can finish on origin with no time left to record it, and an add can reach 60 s | accepted: reserves under Time budget |
| Second reading: a repeated `set --status` can end a newer claim; a caller's `--base` can strand a claim | accepted: phase 3 steps 3 to 5 |
| Second reading: a real `--advance` can be taken for a repeat | accepted: phase 3 step 4 |
| Second reading: the snapshot loop has no limit | accepted: 30 s, phase 4 step 1 |
| Second reading: `item-claim` at rank 56 is out of order with `worktree-admin` | accepted: rank 35 |
| Second reading: phase 3 does not say where the record lock is taken | accepted: phase 3 step 1 |
| Second reading: an old binary can still become a second claim holder, and can show a wrong `held_ms` | accepted: stated under Risks |
| Red team: the runner spec's RUL45 text may need a change | rejected: it states once-per-run and deduplication, and both still hold |

## Risks and rollback

- Until every session runs the new release, an old binary can hold the lock for long, an old withdraw can answer success for
  a path being landed (the checkpoint then warns), an old and a new add at one moment can both pass the search (two similar rows to
  merge), an old and a new claim of one plan at one moment can both succeed when the old one pushes last, and `held_ms` can
  be too long when the holder is old. Activate when no old session is claiming or landing.
- Active plans that share files: `261222-1321-free-agent-slots-per-machine` (port.rs, registry, supervision.rs),
  `261224-0738-land-refuses-second-plan-branch` (session_write_publish.rs), `261224-1020-paths-land-clean-no-op`
  (backlog_checkpoint.rs) and `261224-1547-fgosd-machine-daemon` (registry). Refresh between waves and before the land.
- Rollback: revert the one land commit. No stored format changes; the hold files are plain logs and can stay.
