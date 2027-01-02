# Store Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one component that keeps every ledger of fgOS events: how an event becomes durable, how it reaches other machines, how it reaches git, and how it is read back
Design status: Accepted by the owner with discussion ds-oeexio66vo section 6 (2026-12-26); decision D-ADR0105, which supersedes D-ADR0055
Implementation: Built for the database, the ports, sync over the link, clone ids, the conversion, the paced push to git, floors and retention, declaring a writer lost, and window ledgers. One ledger is a window ledger, `project:allocation`. The pace and every ledger's way off git are off until a project's config turns them on. Not built: what section 18 lists. A clone uses the database only after a release with it is activated there
Canonical: Yes (D-ADR0105)
Owner: Store component
Source: packages/store/rust (crates fgos-store-core, fgos-store-sqlite, fgos-store-git, fgos-store-open, fgos-store-model)
Contracts: packages/store/contracts/
Provenance: First committed in 6a614a669 (2026-10-17) as the signed design of D-ADR0055; rewritten for D-ADR0105 (2026-12-27). The text before the rewrite is this file at commit 4b617278b9
Writer type: Human + agent coauthor
Last reviewed: 2026-12-28
Canonical for: How an fgOS event becomes durable, is kept on disk, is passed between machines, is put into git and is read back
Use this when: Changing or reviewing the store, its ports, ledger declarations, refs or readers, or a component that keeps a ledger in it
Do not use this for: What an event means (the owning component's spec), the link itself (docs/platform/message-bus/spec.md), git's ports (docs/platform/git/spec.md)
Related:
- docs/platform/platform-foundations.md (L3, L7, L10)
- docs/platform/message-bus/spec.md
- docs/platform/git/spec.md (Publication port)
- docs/platform/holder-lock/spec.md
- docs/platform/identity/spec.md
- plans/discussions/ds-oeexio66vo-shared-state-fast-front/DISCUSSION.md
- plans/261226-1756-store-fast-front/plan.md
```

## 1. Purpose

Store is the database of the running system. A command reads and writes shared state at the speed of the local disk;
what one machine writes, another linked machine reads within seconds over the direct link; git receives batches, only
for the ledgers that declare it. A write answered "done" is on this machine's disk. Store keeps every ledger of every
component and knows none of their meanings.

An event is not a signal. An event is a durable past fact with its full payload, pulled by whoever reads the ledger;
losing one is a defect. A signal only says that something changed; losing one only delays a reaction. Store owns events.
Its exchange over the link is a copy that may be lost and is asked for again (section 10); Store runs no process of its
own.

## 2. Words

| Word | Meaning |
|---|---|
| ledger | one stream of events, for example `project:work-item` |
| clone id | the random 32-hex id this component mints for a clone at its first write (`store.json`, the event's `origin`) |
| writer | a clone id together with a ledger; its events are numbered 1, 2, 3 without gaps |
| machine id | owned by Identity (`docs/platform/identity/spec.md`), or the clone's `git config fgos.machineId`; it names the machine's ref |
| kept state | the folded result the store keeps beside the events |
| floor | the point below which one clone has replaced a ledger's events by state |
| durable place | somewhere outside this machine's disk that keeps a ledger's events: git, git for a recent window only (`git-window`), or none |
| window | the number of days git keeps a window ledger's events at least |
| period | the number of days during which one window ref is appended to; from 1 to the window |
| window ref | a ref of one window ledger, one period and one machine (section 11) |
| snapshot | a floor over everything a clone has counted of a window ledger, without the hashes it may give up; a window ref starts with one |

## 3. Ownership boundary

Store owns the event envelope, the numbering and order of events, the declaration form of a ledger, the database, the
kept state, the rules of exchange between clones, what is written to `refs/fgos/events/*` and `refs/fgos/window/*`, the reader of the history
written before it, and the conversion of older stores.

Store does not own:

- what an event means, which events a component writes, or how two writes of one item are reconciled: the component
  that keeps the ledger does;
- the link and its trust (`message-bus`, identity); Store puts items into the outbox and takes what is delivered;
- git transport and ref mechanics: the Git component's ports;
- when a command ends, a worker is dispatched or a session stops: the host decides when to call the store;
- work ownership, claims and locks of other components. Claims, presence and mail bodies under `refs/fgos/` belong to
  their components and take their own locks.

No ledger or component decides which machine holds work.

## 4. Parts and ports

| Crate | Path | Holds |
|---|---|---|
| `fgos-store-core` | `packages/store/rust/core` | envelope, order, ledger declaration, the ports, and the rules of exchange and floors as pure functions; no input or output |
| `fgos-store-sqlite` | `packages/store/rust/sqlite` | the local-storage port: every SQL statement of the store |
| `fgos-store-git` | `packages/store/rust/git` | the durable port and the window port on git, and the one door that reads the history written before the store |
| `fgos-store-open` | `packages/store/rust/open` | opening a store: the adapters put into the ports, the lock, sync over the link, the transfer to git, status, conversion, the way back and rebuild |
| `fgos-store-model` | `packages/store/rust/model` | the model of sync, clone-id closing and floors; never shipped |

The ports of the core are local storage, durable place, window place, peers, lock, clock and random ids, masker, and the ledger port
that components are handed (`append`, `append_after`, `read`, `get`, `select`). `packages/store/rust/core/src/memory.rs`
holds one in-memory adapter per port and `packages/store/rust/core/src/conformance.rs` the suite every adapter passes,
so the core opens without git and without a project.

A component imports `fgos-store-core` only and is handed an open ledger. Only a program's entry opens a store
(`apps/fgos/src/wiring/store_host.rs`, the coding pack's `domains/coding/rust/src/main.rs`); it hands in every
component's declarations and fold rules. `test/architecture.test.mjs` holds the boundary: no other crate links the
SQLite, model or git adapter (the Git publication port of the add-on links the git one), no product code takes the
store's lock, the core depends on no adapter, and the store names no component.

## 5. Ledgers and their declarations

A component keeps its declaration in its own contract file, in the form of
`packages/store/contracts/ledger-declaration.schema.v1.json`: its event types and, per ledger, four values.

| Value | Choices | Default |
|---|---|---|
| `sync` | `peers`, `machine` (never sent to another machine) | `peers` |
| `durable` | `git`, `none`, `git-window` | `git` |
| `keep` | `forever`, or a number of days | `forever` |
| `state` | `ordered`, `mergeable` (the same events give the same state in any order, and one applied twice changes nothing) | `ordered` |

A number of days is only allowed for a mergeable ledger with no durable place, or with `git-window`. A dotted type starts with its domain;
types are unique across documents; the domain `store` is the store's own. A document without `ledgers` stands for
`project` and one `project:<domain>` per domain. A ledger nobody declares and the database has not recorded travels to
peers, has no durable place and is never pruned. A store keeps no branch or local ledger. `store.ledgers` in a project's
config gives this project's durable place and number of days for a ledger, both together; one the ledger does not
allow is left out, and `fgos config check` names it. A ledger that was pruned cannot go back to git
(`store-ledger-pruned`).

**Window ledgers.** `durable: "git-window"` with `keep: N` days and, optionally, `period: P` days says that git holds
only a recent window of the ledger: its events for at least N and under N+P days (section 11). P is from 1 to N and
defaults to N; only a `git-window` ledger has one. Such a ledger is mergeable, is a `project:<name>` ledger, declares at
least one fold, and takes no `store.ledgers` override. Forever ledgers are not changed by it.

The database does not record `git-window`: it records `durable: none`, `keep: forever`, `state: mergeable`, and the
window and period stand only in the declaration. A release that knows no windows reads the record, so it neither pushes
nor prunes the ledger. A recorded number of days would let such a release prune it without its fold rules, into a floor
that holds no state (`packages/store/rust/open/tests/previous_release.rs`).

The class is set when the ledger is born: a ledger declared with a window that already has history on the shared event
ref is refused by name, because that history can never be removed from git. Every sync checks before the ledger's pass
and runs none for a refused one, so it is never published to a window ref, deleted or pruned; the warning and
`store status` name it.

Declared today, all `peers`, `git`, `forever`, but `project:allocation`, which is `git-window` with `keep: 7`:

| Ledger | Component | State |
|---|---|---|
| `project` | the shared ledger of older releases, and work-state types | ordered |
| `project:work-item` | work item | ordered |
| `project:questions` | questions | ordered |
| `project:human-gate` | human gate | ordered |
| `project:identity` | identity | ordered |
| `project:mailbox` | mailbox | mergeable |
| `project:supervision` | supervision queue and keeper history | mergeable |
| `project:release-check` | release checks | mergeable |
| `project:allocation` | the allocation ledger ([supervision spec §1.5](../supervision/spec.md#15-the-allocator)); a window of 7 days | mergeable |
| `project:documentation`, `project:choice`, `project:authority` | documentation, choice, component authority | ordered |

The last three rows of the table (supervision, release checks, documentation, choice, authority) are ledgers that left
`project`. `store.splitLedgers` (default `false`) says which one takes the writes: off, a component writes `project` as
before; on, it writes its own ledger. Both are read as one either way (`packages/store/rust/core/src/split.rs`),
interleaved by each writer's time, and for good, because a machine on an older release may still write the old one. Turn
it on only once every machine active in the last 30 days runs a release that reads the new ledgers.

## 6. Events and identities

An event is a canonical JSON object, `v` 4: `type`, `scope`, `origin`, `stream`, `seq`, `seen`, `ts`, `src`,
`schemaVersion`, `payload`, `h` (the hash of the rest). Its exact form is
`packages/store/contracts/envelope.v4.schema.json`; the hash vectors are under `packages/store/contracts/vectors/`.
`seen` names the positions of other writers it was written after. `ts` is the writing machine's clock and is only the
last tie-break of the order. Refusal codes are listed in `packages/store/contracts/result-codes.v1.json`.

- An undeclared type or schema version is refused (`store-unregistered-type`). The store adds its own types, such as
  `store.writer-closed`.
- Every payload is masked before it is checked, hashed and stored: the project's declared secrets for every writer, and
  what the writer's own masker hides.
- History converted from releases before the database may carry `eventStoreId` (origin, stream, sequence), an extension
  no reader uses.
- A clone id is random, made at the first write and never given out twice. A copied clone is refused, a moved one keeps
  its store: the record holds the identity of the git common directory (`fgos_git::common_dir_identity`,
  `docs/platform/git/spec.md`; on Linux a disk that gets another device number stays the same repository).

## 7. Local storage

The store of a clone lives in the git common directory, shared by every linked worktree:

| File under `<git-common-dir>/fgos/events` | What |
|---|---|
| `store.db` (with `-wal`, `-shm`) | the database |
| `store.json` | the record: form `v` 2 (database) or 1 (files of older releases), clone id, machine id, common directory and its identity |
| `locks/` | the store's locks, closed to other users |
| `sync.json` | what the last sync did |
| `place-summary.json` | what the last sync saw on git, so `store status` need not walk history while the mirrors are unchanged |
| `mirrors-<remote>.checkpoint`, `own-<machine>.checkpoint` | what was verified on git before, so a process reads only what is new (section 11); a cache |
| `hold.json` | present while the way back holds the clone |

The database is SQLite in WAL mode with `synchronous=FULL` (and `fullfsync` on macOS). One commit holds a group of
events together with the kept state they change and the store's notes: all of it or none. Data tables hold events, set
aside events, per-writer counts, floors, recorded policies and notes; the three kept-state tables are derived and may be
dropped and made again. A damaged database is reported at the open, never read as empty; a record that names a database
that is not there refuses (section 15).

Two indexes over the events (the store's own statements, and the order key) hold nothing of their own. A database made
without them gets them at the next open for writing, and a release that does not know them reads and writes it as
before, so they change no schema version.

## 8. Writing

1. The writer takes the store's short lock, a first-come queue (`locks/queue`), and waits at most 5 s
   (`store-lock-timeout`). Each take checks that the record and database are still those opened, else `store-moved`.
2. It checks the types, masks, assigns the writer's next numbers and commits events and kept state together.
3. The answer is given only after the commit is on disk. Then, outside the lock, the new events go to the link
   (section 10). Nothing waits for another machine or for git, and no lock of the store is held while anything does.

`append_after` is the read-then-write: the caller gives what it read, the check is handed under the lock only what
arrived since, and answers what to write or that its condition changed. There is nothing to retry, and a busy store
never fails such a write for having moved.

While this clone's own events of a ledger are held back because something they were written after is missing, a write to
that ledger is refused (`store-seq-recovery-conflict`): nothing is answered "done" that nobody could see. Other ledgers
are unaffected.

A write makes no git call and starts no child.

## 9. Order, missing events, kept state

**Order.** Events are ordered by causality: an event comes after its writer's previous number and after everything in its
`seen`; among the ready ones the smallest (`ts`, clone, ledger, number) goes first. The result depends only on the set
of events, so every clone that holds the same set reads the same order. A cycle is corruption (`store-order-cycle`).

**Missing.** An event whose predecessor is not held is deferred. A read answers what is complete, lists the deferred
events and what they wait for, and marks kept state `incomplete`. A missing event of one writer defers only what was
written after it.

**Kept state.** A component gives a fold rule, with a version, and names the fields its rows are filtered and sorted by;
the store keeps the rows, updates them in the write's commit, and answers a query on those fields by index without
reading the rest. It folds again from the floor when the rows are absent, damaged or older than the events. When a
newer rule version wrote the rows, or the program has no rule, the answer is the rows as they are, marked `behind`. A
reading store writes nothing: it folds in memory. A kept state equals a fold from zero (from the floor, on a ledger that
has one); `packages/store/rust/open/tests/kept_state.rs` holds this. A stored event was validated when it was stored
and is not hashed again by a read.

A consumer of a mergeable ledger can also ask for the events it has not taken yet, in whatever order they arrived, and
records what it took once the effect is on disk. The mailbox reads remote mail this way.

**Cost of taking events in.** Events from git or the link are judged from what is new, not from the whole history. Each
one handed over is looked up by its number: held or set aside exactly as given, or withdrawn and replaced, it changes
nothing. New plain events at free numbers are ordered from the positions already applied. The whole copy of the ledger
is judged, as section 12 describes, whenever something else arrives (another event at a held number, something under
this clone's own or a former id, a statement of the store, a rewritten line still arriving), when the ids, statements or
set aside events differ from those the rules last ran to the end over, after events of another ledger were withdrawn,
and on a ledger with a floor. Kept state takes new events on top only when a fold of the whole ledger would give the
same: none of them is under an applied position, at a waived number, a statement, withdrawn or written again, and an
ordered state takes none that sorts before one it folded; otherwise it is folded again. The first taking-in of each
ledger after an upgrade is such a whole judging. Finding declared lost writers reads the statements only.
`packages/store/rust/core/tests/incremental/against_the_whole_judging.rs` compares both ways over random histories.

**Dropped numbers.** A floor of a window ledger also carries `dropped`, a number per writer: every event up to it is counted and its hash is
given up, so one that arrives there is ignored, neither folded nor set aside. Only an unbroken run of hashed numbers is
dropped. It stops before the first number covered without a hash, which was never folded and is still taken. Two floors
merge to the higher `dropped`.

## 10. Exchange between machines over the link

While the message bus of the machine accepts items, the events of ledgers with `sync: peers` travel on its `store-sync`
channel (`packages/message-bus/contracts/channels.v1.json`). Nothing remembers a message: what is lost, repeated or
reordered is asked for again when numbers are next compared.

- **A write** goes to the outbox after it is answered. A body over the item limit is cut into parts and put together
  before anything is written.
- **Comparison.** When a link comes up, and again each minute, the bus hands the store of every project shared with that
  peer a link item, and the two clones compare, per ledger, numbers and hashes, not numbers alone. Each asks for what it
  lacks; a restored or diverged writer is asked for from number 1.
- **Receiving.** The receiver writes first and then answers with the numbers on disk. One invalid event, or one ledger
  that cannot take its events, refuses only itself. While the way back holds the clone nothing is taken and the sender
  is told.
- **Passing on.** New events are handed on to reachable machines that did not give them (at most 32 at once; a larger
  batch is a clone catching up, which compares numbers for itself), so a machine in the middle serves two that are not
  linked.
- **Reachable.** A clone counts as reachable for two minutes after numbers were exchanged with it. A clone with events
  in git that was never heard counts as not reachable.

What the link measures of each peer, including the delay from a write here to that machine's confirmation, is kept
beside the database and shown by `store status` (`linkDelay`). The coding pack's binary writes over the same link.

## 11. Git: the durable place

Each machine writes one ref, `refs/fgos/events/<machine-id>`; the mirrors of the remote's refs live under
`refs/fgos/remotes/<remote>/events/*` through the fetch refspec that setup installs and doctor checks. Git's format is
the one every release has written: a `seal` commit holds one writer's unbroken run of events in `events.jsonl`, closed
by a batch marker, with `seal.json`; its author and committer are `fgOS Event Store <event-store@fgos.invalid>`; a run
over 8 MiB is split over several commits; a push rejected because another clone moved the ref is joined by a two-parent
`merge` commit, never forced. Refs move through the Git component's Publication port under the publication lock
`event-seal`, never under the store's lock. No write and no trigger makes a commit: a publish makes them when it
pushes, and `store seal` on request.

- **Reading a ref** verifies every commit of it: its `seal.json` in canonical form, the sealing machine and scope
  against the way the commit was reached, the segment digest and batch marker, every event's hash, identity and range,
  merge and promotion ancestry, no two events at one number, and no hole that a declaration does not waive.
- **Only what is new is read.** After a look that contacted the remote, the store writes down per mirror the verified
  tip and, per commit, what it was verified as, its writer and numbers, and the closings and declarations of lost
  writers. The next process verifies only the commits above that tip, against what is written down, and reads other
  events from git when they are asked for (checked against their header again). The own ref keeps its tip and each
  writer's highest number the same way. The files are a cache (L3): each carries its digest and form version, a missing,
  damaged or other-version file is not believed, nor is a tip the ref no longer descends from, nor any file in a shallow
  clone, and the history is then read and verified whole. A mirror that is refused is forgotten and read whole again
  next time. When a ref is found to disagree
  with what another one holds, every ref is read again without the files, so the one refused is decided by the order
  they are listed in, as without a checkpoint. A call that only looks (`store status`) writes none. A later change of the verification rules raises the
  form version. Damage to a git object below a written-down tip is met when the object is next read, not by every
  process. Proof: `packages/store/rust/git/tests/checkpoint.rs`.
- **Seal** closes what this clone's own ref lacks of the git-durable ledgers into commits, with no contact.
- **Sync** seals, fetches and takes in what the mirrors hold, refuses a legacy ref that does not match the tracked fence,
  pushes what the remote lacks of this clone's writers, those of the ids it left among them, and takes in the remote
  again. A rewound mirror keeps its
  earlier tip (`store-mirror-rewound`). A paced clone also pushes for a clone it cannot reach once that clone's events
  are overdue.
- **Causes first.** Git takes no event before those it was written after, so a sync also publishes, as far as its own
  events were written after them, the other clones' unpublished events, each on its own machine's ref (the machine
  heard over the link when git holds none of that clone's yet), in causal order. It does not wait for their clone,
  which may publish late or never. A rewritten line of another clone is left to that clone.
- **Pinned remote.** Fetch and push go only to the remote URL the fetch refspecs were approved for
  (`store-refspec-missing`, `store-remote-changed`; `docs/platform/git/spec.md`).
- **The event refs carry only git-durable ledgers.** A program that knows few ledgers cannot push one that left git,
  because an undeclared ledger has no durable place. A window ledger's events are never written to an event ref.
- **Pace** (`store.sync.paceByCopies`, default off). Off, a publish is due by `store.sync.intervalSec`. On, a push
  happens only when git lacks something: at that interval while another machine confirmed it holds the data, at
  `sync.linkDownIntervalSec` while some clone is not reachable, at `sync.aloneIntervalSec` while the data is on one
  disk, and at once when a writer closes with no copy. The timed fetch stops while every known clone is reachable
  (`packages/store/rust/core/src/pace.rs`). `store sync` by hand pushes at once.

### Window ledgers: refs of their own

A window ledger (section 5) meets through git on refs named
`refs/fgos/window/<slug>.<end-day>.<machine-id>`, mirrored under `refs/fgos/remotes/<remote>/window/`. `<slug>` is the
name of `project:<slug>`. A day is a count of days since 1970-01-01, and a period of P days ends at a multiple of P, so
the end day in the name stays right when a later declaration changes the window or the period. Each ref has one writer,
its machine. It is one line of commits: the first, without a parent, holds a snapshot (`snapshot.json`); the others are
further snapshots or `seal` commits as above. Nothing on it is rewritten. A snapshot is at most 32 MiB.

`store sync` runs one pass for each declared window ledger after the event refs, on the same remote and pinned URL,
with no lock of the store held during a git call. A failure is a warning in the sync record for that ledger and does not
stop the other ledgers. Without a remote, with `--no-push` or while the way back holds the clone, a pass takes in at most
and never deletes. The pace and the count of what waits to be published include window events. A type's `sealOnWrite` starts nothing: no
part of the store reads it, for a window ledger as for a git ledger.

The pass runs only after the event refs were exchanged: when that fails (an unreachable or changed remote, a legacy
mismatch, a refused push of this clone's own ref) the sync reports the error and runs no pass. Nothing is lost by
waiting: an unpublished event is never pruned and no ref is deleted, and every later sync tries again.

A pass (`Store::window_pass`, `packages/store/rust/core/src/window.rs`):

1. **Refresh.** Lists the remote's window refs, fetches them, and removes the mirror and local ref of one that is gone.
   A ref that cannot be used (foreign name, no readable snapshot first, another machine's or ledger's commit) is named in
   a warning and left as it is.
2. **Take in.** Events first, so that what is still there as an event reaches the ledger's consumers; then each snapshot
   that gives this clone something it has not counted. A current clone takes no snapshot and keeps its events.
3. **Append.** The events this clone has to publish (written under its own id or one it left, or of a writer declared
   lost) that no ref holds, as an event or inside a snapshot, go to this machine's ref of the current period. A ref that
   does not exist yet starts with a snapshot. Another clone's events heard over the link travel inside the next
   snapshot. An unpushed local ref of an earlier period is never pushed: its events are appended to the current one. A
   clone offline for several periods therefore publishes what it holds late, and nothing expires unpublished.
4. **Delete.** A ref, of any machine, is past the window when today is at least its end day plus N.

**A new clone** gets the state, not every event: what is already inside a snapshot reaches it only as state, so a
consumer of a window ledger's events must read its state instead. Only events still on a live ref reach it as events.

**The safety rule of deletion.** A ref is deleted only when all of it is taken in here and a snapshot this machine
pushed, on a ref of its own that is not past the window, counts all of it; otherwise a fresh snapshot is appended first.
So every published event is always inside some live ref, as itself or inside a snapshot. A ref with an event set aside
or with something a snapshot made here does not count (a hole or a deferred event) stays, with a warning. The deletion
on the remote holds a lease on the tip that was read: a ref that moved is left for the next pass, and one another
machine deleted first counts as deleted. Then the local ref and the mirror go. Clocks say when a ref is old, never
whether deleting it is safe.

A snapshot, a deletion and pruning (section 13) need a merge rule in this program for every declared fold. Without
them a pass only takes in events, with a warning: it takes in no snapshot, appends nothing and deletes nothing.

A window ledger's events name no position of another ledger in `seen`, and no other ledger names one of theirs: they
come and go with their window, and a release without them would wait for a cause it never receives.

**Older releases.** The previous release fetches and pushes no window ref and its recorded policy for the ledger gives
it nothing to push or prune; unfinished journal records of window refs block none of its writes, syncs or lands. Over
the link it takes and stores events of a ledger it does not declare, puts none of them on its event ref, and keeps
exchanging the ledgers it knows. Its `store status` lists window refs among the `refs/fgos/` refs
(`packages/store/rust/open/tests/previous_release.rs`).

## 12. Clone ids, copies and forks

A number held with another hash is never overwritten: the arriving event is set aside, kept beside its ledger, shown by
`store status` and passed on, so that it reaches the clone that answers for that id.

A clone that is shown something under its own id that it did not write (a copy, a restored disk) closes that id: it
mints a new one, writes again under it everything it holds from the place the two copies part, and writes a
`store.writer-closed` event naming the fork, the highest number known and the withdrawn hashes. Only those hashes are
dropped; a number above the highest, or another hash at a withdrawn number, is still taken. An event written again
counts once, as the event it first was. A rebuild records the old id among the ids the clone left.

A release older than closings reads a rewritten event and the one it replaces as two events. So the rewritten line stays
off git while the replaced one is there and some machine with an event in the last 30 days was never heard over the
link; `store sync` warns and names the machines. A restored clone's own unpushed commits do not block it, and a clone
that wrote past the origin sees the fork through git too.

## 13. Floors and retention

The core holds the rules of floors: two floors merge, an event below a floor that has no number in it is still folded,
and a closed clone id is kept by the floor's closings. A floor only moves forward. A clone takes a floor another clone
sends, except of a ledger it keeps on git, which it never prunes.

Retention runs once a day from the end of a command. It prunes a ledger that is mergeable, has no durable place and has
a number of days: events older than that are replaced by their floor. A consumer keeps what it has not taken. No ledger
is declared with a number of days and one, `project:allocation`, with a window, so no other is pruned until a project's
`store.ledgers` says so. Nothing is pruned in the 30 days after the conversion or while a file of the older form is left.

A window ledger is pruned too, although it is recorded as kept for ever: events older than its window that the last pass
saw on the remote, whichever clone pushed them, are replaced by a floor that gives up their hashes. It is pruned only
while every declared fold has a merge rule here. A clone that never reaches its remote prunes nothing and keeps
working.

## 14. Conversion, way back, upgrade

A store of older releases is files (`store.json` `v` 1); the database is `v` 2. Only the host of the clone's activated
release converts, and a store that is not converted refuses `store-not-converted`, naming the upgrade to run again.

- A release declares `store-database` in its manifest. Activating it runs `fgos internal store convert`; `fgctl`
  refuses to activate a release without it over a converted clone, by `init`, `upgrade` or `repair`. `fgctl repair`
  therefore goes back to a previous release that declares it, and leaves the store as it is. The declaration says
  "reads the database"; a release that changes the database's schema has to declare a new capability, or an older one
  would be taken for a reader.
- **Two upgrades.** The `fgctl` of the previous release performs the first activation and cannot convert. The clone
  answers `store-not-converted` until `fgctl upgrade` is run a second time, with the new `fgctl` in place. Every clone
  must expect this once.
- **Conversion** copies the events of git and of the open files without any lock, compares them, then takes `event-seal`,
  `event-append` and the short lock for what arrived meanwhile, and switches by writing `v` 2 into `store.json`. Killed
  before that write, the files are the truth and the next run starts again. An existing database is moved aside, never
  overwritten. Measured on a copy of this repository's 66,231 events: 20 s in all, writers stopped 0.06 s.
- **The old files** are deleted by the daily retention run 30 days after the conversion, once the database holds every
  one of them byte for byte; what a conversion or the way back moved aside goes under the same rule.
- **Way back.** `fgos store revert-conversion` pushes what git lacks, writes the files an older release reads and sets
  `v` 1. It is refused while a ledger is not on git or origin does not answer. A window
  ledger does not refuse it: the run skips window ledgers and its answer says so, and the older release does not get
  their state. It leaves a hold marker so the clone is
  not converted again and takes no event of another clone in; `--release-hold` removes it. Killed at any step the clone
  is converted or not, and the same command finishes. Set aside events stay in the database and are not in git.

## 15. Lost or damaged files

- **Damaged kept state** is folded again by the read that meets it. Nothing to do.
- **Damaged or missing database** (`store.json` present): the verbs that read or write it refuse (`store-integrity`),
  naming the durable place to fill it from. `fgos store rebuild` builds a new database from the event refs under a
  new clone id, takes in what was sealed and never pushed, keeps the old files aside and records the old id as left. It
  changes nothing of a whole store. Events that were only in the lost file are gone with it. For a window ledger it
  takes in the window refs as a pass does, events first and then the snapshots, this clone's own local refs before the
  remote's, so what was committed there and never pushed survives.
- **Missing `store.json`** means no store: do not remove it to get rid of an error.
- **Origin lost or rewound** loses nothing local: each clone keeps its events and pushes them again.

## 16. Locks

| Lock | Kind | Holds |
|---|---|---|
| `locks/queue` | the store's own first-come queue | one commit: a write, a receive, a note of the link |
| `event-seal` (rank 58) | mutex of holder-lock | closing and pushing the own ref; appending to and deleting window refs; the conversion and the way back |
| `event-append` (rank 70) | mutex of holder-lock | taken only by the conversion and the way back, so that no older release appends while the form changes |
| `locks/conversion` | queue | one change of the store's form at a time |

No lock of the store is held while waiting for the network or for git (`packages/store/rust/open/tests/sync.rs`).
`event-seal` and `event-append` are declared in `packages/holder-lock/contracts/lock-registry.v1.json`; older releases
write under them.

## 17. Verbs, configuration, doctor

| Verb | What |
|---|---|
| `fgos store status [--remote <name>]` | refs, ledgers, last fetch and push, set aside, deferred and missing events, other clones and when each was last seen, skipped mirrors, declared lost writers, `linkDelay`, `switchConditions`, whether the way back holds the clone, and per window ledger its days, period, refs as last mirrored (each marked when past the window), unpublished count, any ref that cannot be read and so is never deleted, with the reason, and why the ledger is refused, if it is. Writes nothing and runs on a read-only mount |
| `fgos store sync [--no-push] [--opportunistic] [--remote <name>]` | section 11 |
| `fgos store seal --stream <ledger>` | closes one ledger into commits, for example `project:questions` |
| `fgos store export --out <dir> (--stream <ledger> \| --since <cursor>)` | writes `events.jsonl`, the history before the store first; one of the two bounds is required. It writes what the database holds and names the ledgers whose events below a floor are gone |
| `fgos store declare-lost <clone-id> --from <number> --reason <text>` | says a writer's missing numbers will never come, so what waits for them is applied; for the owner's terminal and the supervisor |
| `fgos store rebuild` | section 15 |
| `fgos store revert-conversion [--release-hold]` | section 14 |

**Triggers** (`apps/fgos/src/wiring/store_triggers.rs`, run by the host around a command; a trigger never fails its
caller):

- at the end of a command, a publish child (`store sync --opportunistic`) starts when a publish is due (section 11):
  with the pace off, when the last attempt is older than `store.sync.intervalSec`, capped at
  `store.sync.linkDownIntervalSec` while some clone is not reachable over the link. A dispatched worker never publishes,
  and no second publisher starts while one runs;
- the first command after a boot or an hour without one also starts that child;
- at the end of a command, the daily retention run (section 13);
- the scheduler's `mailbox-sync` job syncs on its own schedule, and `store-pace` every minute while the pace is on
  (`docs/platform/scheduler/spec.md`).

**Configuration**, section `store` (schema `core/config-schema/store.schema.yaml`, defaults
`core/config-standard/store.yaml`): `remote` (`origin`), `seal.intervalSec` (300; only doctor reads it),
`sync.intervalSec` (300; 0 turns publishing off), `sync.paceByCopies` (`false`), `sync.aloneIntervalSec` (120),
`sync.linkDownIntervalSec` (300), `sync.linkDownAfterSec` (120), `splitLedgers` (`false`), `ledgers` (empty). The section was `eventStore`, which
releases still in use read, so each config file is folded on its own before the layers merge (a key set under `store`
wins), the config write door changes both while a file holds the old key, and `fgos doctor --fix` copies what only the
old key holds and keeps it (row `config-old-store-section`, `packages/config/rust/src/old_section.rs`). The retired key
`eventStore.rebuild.maxAttempts` is dropped by `fgos config migrate`.

**Doctor** (`packages/distribution/contracts/doctor-registry.v1.json`): `store-open-root`, `store-machine-id`,
`store-legacy-layout`, and the read-only pointer row `store-incidents`; `store-lock-dirs` has the repair. The fetch
refspecs are judged and repaired by the Git rows (`docs/platform/git/spec.md`).

## 18. Support matrix and known limits

Linux, macOS and Windows (`store-unsupported-filesystem` where the file system gives no stable identity). One user; the
lock directory is private to its owner. A file system without reliable `fsync` weakens the promise of section 7;
SIGKILL tests do not prove power-loss safety.

- A ledger that is not in git survives only as long as one machine that holds it does. A ledger that is in git survives
  up to the last push.
- A secret that reached a pushed event cannot be erased: no tombstone exists, and a rewritten history is refused. Revoke
  it at its issuer.
- Not built: a ledger put back on git after it was pruned does not start a new ledger with its state; a bound on what
  `store export` holds in memory; a verb that approves a changed remote URL.
- A machine of the new release that is never linked counts as older, so a restored clone's rewritten line waits for it.
  A git-only clone never gets the other version of a forked number that only link peers hold. The way back pushes
  rewritten events whatever the other machines run.
- A clone that is dead or rebuilt and never announced it keeps a paced clone at the faster pace.
- A window ledger on git survives as its state and at least its window of events; older events are gone. A clone that
  cannot reach the remote neither deletes a ref nor prunes.
- Another version of a number at or below `dropped` (a forked or copied clone's) is not noticed. A copied disk's
  unpublished events under such numbers are ignored: they are lost.
- A window ledger whose snapshot is over 32 MiB cannot start a new ref. A snapshot is as large as the state.
- `git push --mirror` or `clone --mirror` can keep or bring back deleted window refs. The state is unharmed, and their
  space returns.
- Deleting a ref frees no space at once. The database reuses its pages and its file does not shrink. The local
  objects are unreachable and go at a `git gc` after `gc.pruneExpire` (two weeks by default); fgOS forces none. The
  remote frees them on its own schedule.
- Not built: a window for an ordered ledger, and turning a ledger with history on the event refs into a window ledger.
- The rules of floors and closings were checked by a bounded model (`packages/store/rust/model`: three clones, two
  messages in flight, one restorable disk); ordered ledgers were not modelled for closing.

## 19. Proof

Each behaviour has its owning test: `packages/store/rust/core/tests/no_project.rs` (the core without git or project),
`packages/store/rust/sqlite/tests/kill.rs` and `eight_writers.rs` (kill after "done", eight writers), and under
`packages/store/rust/open/tests/`: `kept_state.rs`, `conditional_write.rs`, `sync.rs` (lost, repeated, reordered,
stalled far side), `conversion.rs`, `previous_release.rs`; `apps/fgos/tests/store_link.rs` (three machines, two projects,
two clones on one machine). `cargo run --release -p fgos-store-open --example split-parity` compares a copy of real data
read from the older form and from the database, byte for byte; `--example read-cost` measures reads.

Window ledgers: `packages/store/rust/core/tests/declaration.rs` (the class and its recorded form),
`packages/store/rust/core/tests/window.rs` (the safety rule, convergence, `dropped`, `seen`),
`packages/store/rust/git/tests/window.rs` (the refs, the leased delete, a killed push),
`packages/store/rust/open/tests/window.rs` (sync and retention, a random run of three clones, a bounded size),
`packages/store/rust/open/tests/window_verbs.rs` (rebuild, status, the refusal, export, the way back) and
`packages/store/rust/open/tests/previous_release.rs` (older releases, and a window ledger beside one).

## Lịch sử quyết định

### D-ADR0106 — Git keeps only a recent window of a ledger that declares it

**D-ADR0106 (git keeps a recent window of a ledger): (owner answers, 2026-12-28; plan `261228-2010-store-window-ledger`).**
A ledger may be declared so that git holds its events only for a recent window, on small refs per period and machine
that each start with a snapshot and are deleted when old. It adds a class to the per-ledger durable place of
D-ADR0105 (events in the Store are the truth); forever ledgers are unchanged. No component declares one yet.

Why: every event of a git ledger stays in git for good, and a ledger whose old events no one reads again only needs its
state and its recent past there.

The owner's answers:

1. Each window ledger declares its number of days; the period defaults to that number, and a ledger that needs a tighter
   bound declares a shorter one.
2. Only mergeable ledgers may be window ledgers. An ordered one would need a cut every writer confirms.
3. The allocator may forget the ids of ended entries after the window; that rule belongs to its fold.
4. The unpublished events of a long-offline machine are published and applied, not discarded.
5. This is built before the allocator lands, and the allocator lands as a window ledger.

Rejected: one ref per period shared by all machines, rewriting the event refs, trimming only the database, and period
refs without a snapshot.

### D-ADR0105 — The Store's events are the truth, kept in a database per clone and passed between linked machines

**D-ADR0105 (events in the Store are the truth): (approved by the owner with section 6 of discussion `ds-oeexio66vo-shared-state-fast-front`, 2026-12-26;
recorded 2026-12-27; plan `261226-1756-store-fast-front`).** The events in the Store are the truth: in SQLite on each
machine and in each ledger's durable place; every state is a view that can be folded again. Machines the owner linked
pass events to each other directly, one that was off is served by any machine that holds them, and git receives batches
of the ledgers that declare it. A component declares per ledger whether it travels, where it is durable and how long it
is kept.

It supersedes:

- platform law L3 clause 1 and the law's name ("truth in JSONL, the database is a view"); clauses 2 and 3 stand;
- D-ADR0055 (event truth is sealed changesets as git objects on per-machine refs): an event is no longer an open log
  line that becomes truth when sealed;
- in the Store spec of D-ADR0055 (sealed event changesets on per-machine refs), "no daemon and no signal" as a rule of how events move;
- the first decision of `ds-tavwapf4xk` as the message-bus spec stated it: a machine that was off no longer gets what it
  missed only from git, and a machine does hand on what it holds.

Why: a command waited on git for state that only the running system needs; one day made 597 commits and reads folded
whole ledgers. Kept: git's format and refs, the event format, the `events` verbs, and the commit author of published events.
Rejected: a second machine-level or cluster-level store, and a ledger that decides which machine holds work. The
component was renamed from Event Store to Store the same day (owner).

Choices made in the build, not in the approved design, recorded here for the owner:

- A floor does not lower its covered number on a closing; it only removes the withdrawn hashes, because lowering could
  strand later events that only that floor holds. Reasoned from the model, not shown. The owner settled this on
  2026-12-27: the floor only moves forward, replacing the lowering in section 6.3 of the design.
- Rules the model needed: events held above a gap are sent with the set aside ones; two floors with different events at
  one number keep both hashes; comparison hashes the whole run; a withdrawn event is kept until its rewritten copy is
  held; a closed id takes further closings.
- The switch to the split ledgers is a config key, `store.splitLedgers`, because nothing tells which releases the other
  machines run.

### D-ADR0055 — Event truth is sealed changesets as git objects on per-machine refs (superseded by D-ADR0105 (events in the Store are the truth))

The record as it was signed, unchanged:

[valid_from:: 2026-10-17T10:13:47.517Z] [amends:: L3]

**D-ADR0055 (signed by the owner 2026-10-17, decision log seq 65) — Event truth is sealed changesets as git objects on per-machine refs.** An event is acknowledged when it is `fsync`ed in the store's open log outside the work tree, and becomes git truth when sealed, by compare-and-swap, into a commit on `refs/fgos/events/<machine-id>`; machines share by pushing the own ref and fetching the others; every view is a rebuildable cache. Supersedes L3 clause 1 ("truth = changeset JSONL committed in git, appended in the same transaction as the mutation") and clause 4 ("every write through one CLI door, single writer") of D-ID `ae461c8b`, and the data layout of D-ADR0003 (tracked `events.jsonl`, gitignored `state.json`). L3 clauses 2 and 3 (database is a view, graph store is a second-level view) stand. Review threshold: a recorded cross-machine conflict that a person had to resolve by hand more than once a month, or any acknowledged event lost while fgOS was running.

Its amendments of 2026-10-17 to 2026-10-23 (the model check corrections, the Git Publication port and combined add-on,
the facade, migration and checkpoint contracts) described the file store that this decision replaced; they are in this
file at commit 4b617278b9, together with the open items of its proof gate. The first migration's converted records
carry `eventStoreId` (origin, stream, sequence), an ignored extension that history still holds. That migration moved the
tracked event files once into `refs/fgos/legacy`; its importer, the `events migrate` verb and the rollback export were
removed in b6927cce91.

### Dated clarifications that still hold

- **2026-12-13, one opportunistic publisher at a time** (plan `261213-0816-stop-self-congestion`): 14 to 18 publish
  children ran at once, each reading the whole ledger before it found the lock busy. A trigger now sees the running
  publisher, and the child takes the lock before it reads.
- **2026-12-20, the Store runs on Windows** (plan `261220-1626-windows-ci-green`): the identity is
  `<volume-serial>:<file-id>`, a private lock directory is one whose access list lets no broad account write. NTFS has no
  directory `fsync`, so power-loss safety there is reasoned, not measured.
- **2026-12-23, identity survives a renumbered disk** (plan `261223-0017-reboot-keeps-repository-identity`): a reboot
  gave the root disk another device number and every store was refused; the store now uses the Git component's identity.
- **2026-12-25, porting reads retired** (owner): the distill skill left the repository and no workspace held a porting
  log.
- **2026-12-29, the commands and the channel are named after the store** (owner, 2026-12-28; backlog row
  `p-ox2elvs6kl`). the `events` verbs are `fgos store <verb>` and the old form is removed; the message-bus channel
  `events` is `store-sync`. It replaces "keep the `events` verb name" of discussion `ds-oeexio66vo` section 6.12 and
  of the entry above. Ref names, event types and the JSONL format keep their names. Machines on releases of both
  names carry nothing of the store over the link between them and exchange through git until both run the new one
  (`apps/fgos/tests/store_link.rs`, `packages/message-bus/rust/program/tests/program.rs`).
