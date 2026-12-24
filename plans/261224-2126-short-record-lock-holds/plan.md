---
contract: plan-v1
title: "A backlog write waits for a short append, never for a git land, a push or a search"
status: draft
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

1. [core] No holder keeps `work-item-record` while git lands or syncs, origin is contacted, a merge slot is waited on, a
   similarity search runs, or an owner question is filed. Proofs, each of which completes a second write while the first
   command is stopped inside its slow step: `a_backlog_write_lands_while_a_checkpoint_is_landing` (backlog_checkpoint.rs),
   `a_backlog_write_lands_while_a_claim_is_being_pushed` (backlog_door.rs),
   `a_backlog_write_lands_while_an_add_is_searching` (backlog_add.rs), and
   `a_backlog_write_lands_while_a_session_write_is_landing` (backlog_checkpoint.rs).
2. [core] A write made between a checkpoint's render and its settle is neither lost nor recorded as rendered: the next
   checkpoint renders it. A deferred write of the checkpoint whose target changed meanwhile is not applied over it; the
   answer's warnings name it. Proof: `a_write_between_render_and_settle_is_kept_and_rendered_next` (backlog_checkpoint.rs).
3. [core] `fgos supervisor widen --withdraw` never answers success for a path a checkpoint is landing. Proof:
   `a_withdraw_waits_for_a_landing_checkpoint` (supervision_verbs.rs).
4. [core] A claim or release whose origin step succeeded and whose record step did not is completed by running the same
   command again, by the same holder on the same machine. Another holder is still refused. Proof:
   `a_repeated_claim_completes_a_missing_record_fact` (backlog_door.rs).
5. [core] Two adds of one idea at once end with one row and one `near-duplicate` refusal, even when one search takes 15 s.
   Proof: `two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate` passes 20 of 20 runs with
   `TMPDIR` on disk, its assertions unchanged, plus a case with a slowed search (backlog_add.rs).
6. [core] A writer that meets a busy record lock waits up to 40 s by itself, then answers one `lock-busy` that names the
   holder's pid, its verb and how long it has held the lock, and says nothing was written. Proof:
   `a_busy_lock_names_its_holder_and_how_long_it_has_held` (scope_rank.rs) and the refusal case in backlog_door.rs.
7. [core] The time each lock is held is recorded when it is released, for every lock taken through holder-lock. Proof:
   `a_released_lock_records_its_hold` (scope_rank.rs).
8. [core][live-proof: supervisor] On fg-server2, the longest hold of `work-item-record` in 24 hours of normal use after
   the release is activated is under one second, read from `.fgos/locks/work-item-record.lock.holds.jsonl`.
9. [core] `docs/platform/work-state/spec.md`, `docs/platform/supervision/spec.md`, `docs/platform/holder-lock/spec.md` and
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
| Registry row `backlog-add` (rank 56) | `holder-lock/lock-registry.v1` | orders adds among themselves; the record lock stays the only lock of the record |
| Read before the lock, checked under it | `work-item` | uses the event store's own stale-position check; at: apps/fgos/src/wiring/identity_log.rs |
| Claim publication outside the record lock | `work-item` | origin's compare-and-swap is the exclusion already; at: apps/fgos/src/wiring/backlog_door.rs |
| Checkpoint from one snapshot, settled against it | `work-item` | reuses the snapshot, overlay and render position that exist; at: apps/fgos/src/wiring/backlog_checkpoint.rs |

## Design

**Who holds the lock through slow work** (read in code): `checkpoint` and `land_reverse_loaded` in
`backlog_checkpoint.rs` (sync, land, settle, and `ask_through_cli`, which starts another `fgos`); every `claim` verb and a
closing `set`, through `with_door` in `backlog_host.rs` and `GitClaims` in `backlog_door.rs`; `add_row` in `portfolio.rs`
(search). `run_withdraw` in `supervision.rs` holds it briefly.

**A write.** Read and fold the stream before the lock. Under it, compare the stream's own position: unchanged means the
checks still hold, so append. Changed means release, read again and repeat; after three rounds read once under the lock,
so a writer cannot starve. The event store already refuses an append at a stale position (`StaleCursor`);
`StoreLog::append` removes that position from its cursor today, and the new path keeps it. Only this machine's writers
need the lock; writes of other machines are settled by the fold, as now.

**A claim.** Check, then move the ref on origin, then append the fact under the lock. The ref is a compare-and-swap, so it
decides between holders without the lock. The gap between push and fact exists today (a crash there); criterion 4 closes it.

**An add.** Adds take `backlog-add` around search and record, so two adds never both pass the search and no add rebuilds the
index while another reads it. The record lock covers only the record step, so no other writer waits for a search.

**A checkpoint.** The merge slot still orders checkpoints and `session write`. Under the record lock it takes one
snapshot: pending files, pending widens, events. It renders and lands from that snapshot with the lock free. It settles
each deferred write under its own short hold, with the version the snapshot had as its base. A target that moved is left
without a render record, the path `unsettled_rows` already uses, so the next checkpoint reads it again. Owner questions
are filed with no lock held.

**A withdraw** takes the merge slot, then the record lock. While a checkpoint lands, it waits or refuses `lock-busy` with
nothing changed: the answer it gives today.

**Hold time.** Taking a lock sets the lock file's modification time; a refusal reads it. Dropping the handle appends one
line (`at`, `heldMs`, `pid`, `verb`) to `<lock file>.holds.jsonl` while the lock is still held, so no second lock is
needed. The file is cut to its newer half at 256 KiB. A failed write is ignored: recording never breaks a lock.

**Alternatives rejected.** A longer wait alone: writers would still stand behind a land of minutes. A queue in the run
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
| Claim pushed, fact missing | medium | criterion 4 |
| A re-read under the lock on an overloaded machine passes one second | medium | criterion 8 |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record and name lock holds](phase-01-lock-holds.md) | - | packages/holder-lock/rust/src/port.rs, packages/holder-lock/rust/src/scope.rs, packages/holder-lock/rust/tests/scope_rank.rs, packages/holder-lock/contracts/lock-registry.v1.json, packages/holder-lock/contracts/holder-lock.port.v1.json, test/holder-lock/registry-contract.test.mjs, docs/platform/holder-lock/spec.md | 1 | draft |
| 2 | [Short writes, claims and adds](phase-02-short-writes.md) | 1 | apps/fgos/src/wiring/identity_log.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_add.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, packages/work-item/contracts/backlog-door.v1.json | 2 | draft |
| 3 | [Checkpoint, session write and withdraw](phase-03-checkpoint.md) | 2 | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/supervision_verbs.rs | 3 | draft |
| 4 | [Integrate and close](phase-04-integrate.md) | 3 | docs/platform/work-state/spec.md, docs/platform/supervision/spec.md, packages/work-item/contracts/backlog-door.v1.json, packages/host-runtime/contracts/command-manifest.json, changelog.d/261224-2126-short-record-lock-holds.md | 4 | draft |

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
| Criterion 7 is narrower than the row: a hold that ends because its process was killed leaves no record. The busy refusal still shows how long such a holder has held while it lives. | pending |

### Split
Four serial phases and one land: each layer stands on the one below, and one revert undoes all of it, because no stored
format changes.

## Owner questions

None asked yet.

## Risks and rollback

- An old and a new binary running together stay safe: both take the same lock and append through the same store. The old
  one may still hold the lock for long until every session uses the new release.
- Adds of an old and a new binary at the same moment could both pass the search, because only the new one takes
  `backlog-add`. The result is two similar rows, which a person can merge.
- Rollback: revert the one land commit. The hold files are plain logs and can stay.
