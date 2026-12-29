# Retention: forever ledgers and window ledgers (design only, nothing built)

2026-12-28, read on main `5751d38400` and branch `allocator-ledger-and-board/plan`. Nothing built, tested, synced or
written to any store. "Unproven" marks a claim not shown by reading the code.

## 1. In plain words

A ledger is one of two kinds.

- **Forever.** As today: every event, on the machine's shared ref `refs/fgos/events/<machine-id>`.
- **Window.** Git holds only small, short-lived refs, one per ledger, period and machine. Each starts with a snapshot
  (the state so far), followed by that period's events. When a period is two periods old, its ref is deleted. Nothing
  is rewritten. `git gc` later frees the space.

One safety rule replaces any coordinator:

> **A machine deletes a ref only after its own snapshot, already pushed to origin, covers everything in that ref.**

So every event on origin is always inside some live ref, as itself or inside a snapshot. Clocks decide only *when*
deletion happens, never whether it is safe.

The older study (`pruning-design.md`) kept git complete. The new requirement rules that out for this kind of ledger.

## 2. The candidate, judged against alternatives

| Option | Verdict |
|---|---|
| **Own refs per period, one per machine (the candidate, with per-machine refs added)** | **Chosen.** Each ref has one writer, so no push race and no merge commits, as today |
| One shared ref per period | Fewer refs, but every machine races to push it and needs merge commits and a "who snapshots" rule |
| Rewrite the shared per-machine ref | Older releases refuse rewritten history. Breaks them |
| Keep the shared ref, trim only the database (old option B) | Git grows without bound. Fails the requirement |
| Period refs with no snapshot; each component re-states what is still open | No snapshot format, but a new machine sees writers starting mid-numbering and waits forever for the gap. A floor is needed anyway |

## 3. Declaring the class

In the component's own contract file:

```json
{ "ledger": "project:allocation", "durable": "git-window", "keep": 7, "state": "mergeable" }
```

- `durable: "git-window"` needs a number of days and `mergeable`. `durable: "git"` still needs `forever`.
- **The database records it as `durable: "none", keep: 7`**, a form every database-era release already accepts
  (`LedgerPolicy` refuses unknown fields and `policy()` falls back to the recorded value). Recording `git` + days would
  be worse: a rolled-back release would push the events onto the shared ref until its first prune (`due_for_durable`
  skips only ledgers that have a floor).
- No config key in v1. `store.ledgers` is read by older releases, so it gets no new value.
- **The class is set when the ledger is born.** A ledger with history on the shared ref cannot become a window ledger:
  that history can never be removed. The allocator has zero events and is not on main, so it can still be born one.

## 4. The snapshot

**Mergeable state.** The store already has it: a `Floor` (fold states, highest number per writer `covers`, closed clone
ids, step). Two floors merge in any order (`core/src/floor.rs`). The git snapshot is a floor **without the per-number
hashes**, which grow forever.

One new floor field, `dropped` (per writer): an event at or below it is already counted and is ignored. It is needed
because today a covered number *without* a hash means "withdrawn, fold it again". Cost: a forked clone's other version
of a number older than the window is no longer noticed.

A fold must implement `MergeRule` or nothing is pruned (`merge_rules`). Whether the allocator's fold does is unproven.

**Snapshot size = state size.** The allocator contract keeps the ids of all ended entries, waits and holds. Then each
snapshot grows for good. History no longer accumulates, but the state does (decision 3).

**Ordered state: not supported.** A late event that sorts before the snapshot cannot be inserted into an ordered fold.
Making a cut safe needs every writer to confirm it: a coordinator, or one offline machine blocks all pruning. All
ordered ledgers stay `forever`.

## 5. Refs, writers, deleters

Name (one path segment, so the existing Remote family rules apply):
`refs/fgos/window/<slug>.<period>.<machine-id>`, `period = unix_time / (keep * 86400)`, slug `allocation`.
Mirrors: `refs/fgos/remotes/<remote>/window/*`.

**Writing** (at a sync, under `event-seal`, never under the store lock):

1. Fetch and take in all window refs: merge snapshots, then fold events.
2. Append to *my* ref of the current period. If it is new, first commit my snapshot (no parent: an orphan chain).
3. Append my own unpublished events as ordinary `seal` commits. Push.

A machine writes only its own ref. Other clones' events received over the link travel inside its next snapshot, so
"publish others' causes first" is not needed here.

**Deleting.** Live periods: current and previous. For any older ref, of any machine:

1. Its content is taken in (no hole, nothing deferred, nothing set aside unread).
2. My pushed snapshot covers it; if not, append and push a fresh snapshot first.
3. Delete on origin with an exact lease on the tip I read (the claim-ref delete path already does this), then delete
   the local ref and mirror. A failed lease means someone else moved or deleted it: look again next sync.

Mirrors of refs that are gone from origin must be deleted too, or they keep the objects alive.

**Concurrency.** Two deleters: one wins the lease, the other finds the ref gone. A ref vanishing between listing and
fetching: fetch again; the deleter's snapshot was pushed first. A skewed clock deletes early or late, still only what
its snapshot covers. Nobody syncing for a month: old refs simply stay until someone does.

**Local pruning.** The existing daily retention, gated: remove only events older than `keep` **and** covered by a
snapshot this clone pushed. A machine that never reaches origin prunes nothing.

**Cross-ledger order.** A window event's `seen` names only its own ledger, and no other ledger names a window position.
Otherwise an older release would wait forever for a cause it never receives. `store.rs` (~line 1062) already restricts
git ledgers to causes with `durable == Git`; the window ledger needs its own branch there.

## 6. Offline, duplicate and late events

| Case | What happens |
|---|---|
| Offline longer than the window, nothing unpublished | Old refs are gone. It merges the live snapshots and continues |
| Same, **with unpublished events** | It never pruned them. After merging the snapshots it pushes them into the *current* period. A period is when an event was **published**, not written, so nothing expires unseen |
| Their effect | Folded normally. Newer steps win. An assignment under an old seat epoch is dropped at read (allocator contract) |
| Duplicate of an event already in a snapshot | At or below `dropped`: ignored |
| Late event for a record already forgotten | Safe only while the fold remembers the id. If ids expire (decision 3), the fold must also ignore a late event older than the window for an unknown id |
| Disk lost while offline | Unpublished events are lost, as today |
| New machine | Reads only live refs: merged snapshots plus events gives the same state |

## 7. Older releases

| Point | Finding |
|---|---|
| Git reads | They list only `refs/fgos/events/` and mirrors containing `/events/` (`git/src/refs.rs`). Window refs match neither |
| Git fetch | Their refspecs cover `events/*`, `legacy*`, `mail-bodies/*` (`repository_config.rs`). Window refs are never fetched |
| Git push | An undeclared ledger has no durable place (`LedgerPolicy::UNDECLARED`): never pushed to git |
| Link, older machine | It does not know the allocator's types, so it should refuse them for that ledger only. Unproven; needs the previous-release test |
| Rollback on the same machine | Recorded `none, 7`: it does not push; it prunes locally into a floor. State survives and reaches git in the first snapshot after upgrading. Unproven |
| Rollback with an interrupted window push in git's journal | The old release does not know the family. `wal.rs` checks `refs/fgos/` resources, so this **might block recovery**. Unproven; must be tested |
| Config | Unchanged |
| `git push --mirror` / `clone --mirror` | Can keep or bring back deleted refs. Harmless to state (duplicates ignored), but space returns |

## 8. Upgrade and rollback

- Window support ships **before or with** the allocator. Then no release ever puts allocation events on the shared ref.
- Upgrade: no database schema change, no conversion. The new fetch mapping goes in the *granted* set
  (`fgos doctor --fix` installs it) and is required only for window ledgers, so other sync keeps working until then.
- Rollback: the ledger stops meeting through git until upgraded again; nothing is lost on a whole disk.
- Turning the class off later: a pruned ledger cannot go back to the shared ref (`store-ledger-pruned`). To stop, stop
  the component and delete its refs.

## 9. When space is really reclaimed

- **Database:** pages are reused after pruning. The file shrinks only with `VACUUM` (not done here; not proposed).
- **Local git:** after the ref and mirrors are deleted, objects are unreachable. `git gc` drops them after
  `gc.pruneExpire` (default 2 weeks). `refs/fgos/*` gets no reflog under the current `core.logallrefupdates=true`.
  fgOS itself runs git with automatic gc off, so the user's ordinary git commands trigger it. fgOS should not force
  `gc --prune=now` on a shared repository.
- **Origin:** on a self-hosted bare repository, at its next gc. On a hosted service, on the provider's schedule, which
  cannot be forced (unproven, provider-specific).

So git holds at most about 2 periods of events plus snapshots as *reachable* data, and about 2 more weeks as garbage.
At 2,000 events a day: about 14 days x 390 bytes = 11 MB of events (estimate), plus snapshots per machine and period.

## 10. Changes

**Spec** `docs/platform/store/spec.md`: 2 (words: window, period), 3 (owns `refs/fgos/window/*`), 5 (the class, the
recorded form), 9 (`dropped`), 11 (new subsection: window refs), 13 (gated pruning), 14 (way back skips window
ledgers: file-era releases do not know them), 18 (limits), 19 (proof), one new decision entry. Also
`docs/platform/git/spec.md` (ref family, fetch mapping).

| Code | Change | Rough lines |
|---|---|---|
| `contracts/ledger-declaration.schema.v1.json`, `core/src/declaration.rs` | `git-window`, its check, the recorded form | 60 |
| `core/src/floor.rs`, `store.rs` | `dropped`; prune gated by a pushed snapshot; `seen` rule; snapshot export | 180 |
| `core/src/ports/durable.rs`, `memory.rs`, `conformance.rs` | small window port: list, read, append, delete | 150 |
| new `git/src/window.rs` | names, snapshot commit, walk, push, delete; reuses `seal` commits | 350 |
| `packages/git/rust` (`repository_config.rs`, `remote.rs`) | family, mapping, generalise the claim delete | 60 |
| `open/src/transfer.rs`, `retention.rs`, `rebuild.rs`, `report.rs`, `export.rs`, `revert.rs` | call it; rebuild reads window refs; export says pruned events are gone | 200 |
| allocator contract and fold | `git-window`, merge rule, id expiry | 60 |

About 1,000 lines of code and about as much test code. A judgement, not a count. Medium to large.

## 11. Test proof (one owning test each)

1. A ref is not deleted until a pushed snapshot covers it (also with a hole or a deferred event in it).
2. Three machines, concurrent sync and delete, random order: same state everywhere, no event's effect lost.
3. A new machine after deletion reaches the same state as one that saw every event.
4. A machine offline for several periods with unpublished events publishes them and all converge.
5. A duplicate at or below `dropped` changes nothing.
6. A real previous release beside it: the shared ref gains no window event, over git and link.
7. Roll back (including after a killed window push), prune, upgrade: nothing lost.
8. Over 10 periods, reachable git size stays flat; after `git gc --prune=now` in a throwaway repo the old objects are
   gone.

## 12. Owner decisions

1. **What may git hold for "7 days"?** A (recommended): period = 7 days, so 7 to 14 days of events; 2 refs per
   machine. B: daily periods, 7 to 8 days; 8 refs per machine and a snapshot a day (more snapshot bytes).
2. **Window class only for mergeable ledgers?** A (recommended): yes; no extra cost. B: ordered too; needs a confirmed
   cut or a coordinator, a separate and much larger design.
3. **May the allocator forget ended ids after the window?** A (recommended): yes; snapshots stay bounded; a very late
   event for a forgotten id is ignored. B: keep all ids; snapshots and state grow for good.
4. **Unpublished events of a long-offline machine?** A (recommended): publish and apply them; nothing silently lost.
   B: discard those older than the window; simpler to reason about, but answered "done" writes disappear.
5. **Order with the allocator.** A (recommended): build this first; the allocator lands as a window ledger, and its
   landing waits. B: land it now as `durable: "none", keep: "forever"` (link only), switch later; no wait, but offline
   machines do not meet for this ledger meanwhile. Landing it as declared today (`git`, `forever`) makes its history
   on git permanent.

## Unresolved

- Whether older releases' git journal tolerates the new ref family after a rollback (test 7). If not, window pushes
  need another journalled form; settle this first.
- Whether the allocator's fold satisfies `MergeRule` as written.
- How much a snapshot of real allocator state weighs; no events exist yet.

## Owner answers, 2026-12-28

- Decisions 2, 3, 4 and 5: A (mergeable only; the allocator forgets ended ids; a long-offline machine's unpublished
  events are published and applied; build this before the allocator lands).
- Decision 1 was asked too narrowly: this is a store feature for any window ledger, not for one ledger. Re-asked.

Decision 1, re-asked in general terms and answered 2026-12-28: A. Each window ledger declares its number of days; the
period defaults to that number; a ledger that needs a tighter bound declares a shorter period.
