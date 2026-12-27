# Store Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the single authority for how an fgOS event becomes durable, how it is sealed into git objects on per-machine refs, how it is shared across machines, and how it is read back
Design status: Signed by the owner on 2026-10-17 (D-ADR0055). It is the contract for starting implementation under the gates of section 23; it does not claim the design is proven.
Implementation: Store layer proven by the store part of the section 23.2 gate on 2026-10-20 (plans/reports/verification-261020-2012-event-store-store-proof-gate.md). Work is a registered consumer on main (packages/store/contracts/consumers.v1.json; porting was one until 2026-12-15, when its state went back to the distill skill): the readers, triggers, Land policy, verbs and doctor rows are implemented, and parity is exact on copies of all three workspace repositories (plans/reports/verification-261023-1630-work-cutover-parity-and-docs.md). The section 23.2 status table records the evidence each gate item has; items 5-10 and 13 are still open, each with its backlog row (6 and 7 cannot run as written: the legacy importer, `migrate` and the rollback export were removed in b6927cce91)
Canonical: Yes (D-ADR0055, 2026-10-17)

Owner: Store component
Source (planned): packages/store/rust/store (crate fgos-store); Node facade src/store/ over the one combined N-API addon that links fgos-store and fgos-git (section 17)
Contracts (planned): packages/store/contracts/
Provenance: First committed in 6a614a669 (2026-10-17); signed as D-ADR0055 the same day
Writer type: Human + agent coauthor
Canonical for: How an fgOS event becomes durable, is sealed into git objects on per-machine refs, is shared across machines and is read back
Use this when: Changing or reviewing the store, its seals, refs or readers, or a consumer such as Work that registers with it
Do not use this for: Proof that the candidate-release gates of section 23.2 passed; the Implementation field lists what is still open
Last reviewed: 2026-12-03
Supersedes: L3 clauses 1 and 4 in docs/platform/platform-foundations.md#l3-luật-store-truth-ở-jsonl-db-là-view (D-ID ae461c8b, superseded by D-ADR0055); D-ADR0003 data layout
Related:
- docs/platform/platform-foundations.md (L3, L7, L10)
- docs/platform/holder-lock/spec.md
- docs/platform/identity/spec.md
- docs/platform/component-boundary.md
- docs/platform/git/spec.md (Publication port, section 4; combined addon, owner decision Q1)
- plans/261016-1306-main-checkout-single-door-hot-lock/plan.md (4.3-S)
- plans/261017-1313-fgos-platform-program-board/plan.md
- plans/reports/council-261017-1210-event-store-final-packet.md
- plans/reports/council-261017-1513-event-store-reopen-final-packet.md
- plans/reports/experiment-261017-1220-event-store-exp1-relocate-open-shards.md
- plans/reports/experiment-261017-1220-event-store-exp2-seal-first-merge-crash.md
- plans/reports/experiment-261017-1431-event-store-v-spawn-01.md
- plans/reports/experiment-261017-1527-event-store-model-check-reader-seal.md
- plans/reports/experiment-261017-1527-event-store-git-ref-mechanics.md
- plans/reports/research-261017-1102-fgos-event-store-drift-history.md
- council run wf-run-1792216377992-d45c6038 (final packet round 2, red-team round 2)
- reopen council run wf-run-1792222330384-ad2d44f3 (final packet round 2, red-team revisit round 2)
- proof run wf-run-1792224866445-9a03a834 (model check and V-REF-01)
- commit a4b1278ae (readClaims fan-out fix)
```

Run `wf-run-1792220971594-ec5449e2` wrote version 2 from the draft that council `wf-run-1792216377992-d45c6038` had rejected as an implementation contract. The reopen council `wf-run-1792222330384-ad2d44f3` then found that v2 fixed that council's blocking findings in substance, but that four text amendments (M1-M4) were still needed before v2 could serve as the implementation contract. The owner answered that council on 2026-10-17 15:13, and this text carries the amendments and the answers. Two agent proofs then ran before the signature, in run `wf-run-1792224866445-9a03a834` (section 23.1): a model check of the reader-versus-seal protocol and a local git experiment on `refs/fgos/*`. The model check ran against v2 before the amendment. This text folds in what both found. Four lists close the spec: the changes from the draft, the changes in the amendment, the changes after the proofs, and the questions still open for the owner. A last section records the dissent that is still unresolved.

## 1. Purpose

Store owns one decision: how an event of any fgOS domain becomes durable on the machine that wrote it, how it is sealed into immutable git objects on that machine's own ref, how those refs are shared between machines, and how the union of all of it is read back in one deterministic order. Work is the first consumer; porting, observe and decisions follow, and identity (the shared directory of agent sessions across machines, stream `project:identity`, docs/platform/identity/spec.md section 5) is a registered consumer (`packages/identity/contracts/identity-event-streams.v1.json`), whose rebuild only drops its cache because its fold lives in the Rust identity crate.

An event is not a signal. An event is a durable past fact with its full payload, pulled by whoever reads the union; losing one is a defect. A signal is a lossy push pointer that only says "something changed"; losing one only delays a reaction. A reactor woken by a signal re-reads events or state before it acts, so it must be idempotent and guarded against loops, and one signal may stand for many events. Store owns events only; it sends no signal and runs no daemon (section 3).

Event truth stops being files in the git work tree. An event is appended to an open log outside the work tree and acknowledged after `fsync`; it is then sealed, on a cadence, into a commit on `refs/fgos/events/<machine-id>` through git plumbing that touches no index, no work tree, no HEAD and no hook-running porcelain. Machines exchange events by pushing their own ref and fetching the others; the read side is the union by event hash. Views are caches owned by consumers and are rebuildable.

## 2. Decisions this spec implements

Owner decisions of 2026-10-17 (before the reopen council):

| Decision |
|---|
| Direction B "seal first" (the upstream repository-harness model), not a second operational database |
| The working database is a consumer-owned cache view, rebuildable from events |
| Claims and leases are runtime state, outside the store. The cross-machine exclusion of that runtime state is the create-only claim ref `refs/fgos/claims/<kind>/<id>` on origin (`fgos backlog claim`, `docs/platform/work-state/spec.md` section 1a): it holds exclusion only, and the claim's facts (`lead`/`planner`, `host`) are ordinary work-item events |
| Hybrid publication scope per stream type: `project`, `branch`, `local`; Work is `project` |
| The core is one Rust crate shared system-wide with a thin Node facade; reducers stay with their consumers |
| Q1 (a): sealed events live as git objects on a dedicated ref per machine, `refs/fgos/events/<machine-id>`, never as files in the work tree |
| Q2: the owner develops on three machines; events are shared by pushing the own ref and fetching the others; the view is the union by hash |
| The view is readable through the usual verbs and refreshable by commands (sync, rebuild, status, export), with an incremental cache keyed by ref tips |

Owner decisions of 2026-10-17 15:13 (answers to the reopen council, `plans/reports/council-261017-1513-event-store-reopen-final-packet.md`):

| Decision |
|---|
| No outside experts. Two of the named expertise gaps become agent tasks that run before the signature of section 26: a model check of the reader-versus-seal protocol, and a local git experiment on `refs/fgos/*` (CAS `update-ref`, packed refs, gc and prune, fetch into a mirror namespace, the DAG walk). The other four gaps stay as proof gates of section 23.2 |
| The amendments M1-M4 are made (sections 10, 11, 12, 13, 14, 16, 17, 23) |
| The Node-to-Rust route is an N-API addon of the crate. No exception to plan 4.3 P01's exec guard is granted; the per-call host facade is excluded. Seal, sync, export and status run outside the Work gate and may still spawn (section 17) |
| Cross-machine success is provisional, with recorded conflicts; there is no online coordinator (section 12) |
| Unsealed loss cap as written in spec v2: no event-count cap; doctor warns above twice the seal interval and fails above 3600 s (section 16) |

Agent defaults that the owner accepted on 2026-10-17 15:13. An agent chose them and the owner did not decide them; they are listed separately so that their authority is not overstated (M3):

| Default |
|---|
| Seal cadence: on lifecycle events (the runner batches them within `store.seal.coalesceSec`, owner decision 2026-10-23 17:57), else after 300 s (`store.seal.intervalSec`), else at clean writer exit (section 16) |
| Doctor thresholds for unsealed events: warn above twice the interval, fail above 3600 s (sections 16, 21) |

The spec also takes the following decisions inside that frame. They are agent decisions, reported here, and are not owner decisions:

- one open log per store and stream instead of one per writer (section 9);
- a batch is framed by a durable commit marker, and readers fold only committed batches, instead of dropping the all-or-nothing promise (section 9);
- the high-water mark of a stream is recovered from every local location before a `seq` is assigned (section 9);
- a per-store sequence and a `seen` vector instead of wall-clock order, ordered by the topological sort of section 12;
- the commit kinds on a ref and the coverage walk over the commit DAG, which prunes only at certified commits (sections 10, 11);
- no DAG walk and no spawn inside the Work gate (section 13);
- the storage location is the git common dir, with no override (section 8);
- a non-git directory is refused (section 8);
- publication never takes `main-checkout` or the Work gate (section 4);
- no consumer keeps a view the payload rebuilds: the rebuild verb went with the Work store in harden 5m (section 15);
- the fetch refspec is configured and the push refspec is not, and mirrors live under `refs/fgos/remotes/<remote>/`, the namespace V-REF-01 tested (section 14);
- `store.sync.intervalSec` defaults to 300 (section 14);
- `eventStore.rebuild.maxAttempts` is retired with the rebuild verb: nothing installs a rebuilt view, so nothing retries one (`fgos config migrate` drops the key);
- the 50 ms in-gate latency number is a proposed default and has not been measured (section 17).

The first council rejected the draft as an implementation contract for six reasons, and each is fixed here: C1 (section 13), C2 (section 12), C3 (section 11), the overclaim of experiment 2 (section 24), the rollback against `src/state/replay.mjs:876-880` (deleted in c59e306753) (section 18), and the O1-O7 labels (this section). The reopen council's four amendments are applied as follows:

- M1 splits the latency budget (section 17).
- M2 replaces the pairwise comparator with a defined sort (section 12).
- M3 separates agent defaults from owner decisions (this section, section 16).
- M4 defines the ref as a commit DAG with a bounded walk (sections 10, 11, 13, 14).

Red-team round 2 of the reopen council is answered where it is right. The walk has an explicit termination condition and never runs under the Work gate (sections 11, 13). Remote ref behavior is tested locally against a bare repository, with no owner authorization needed (section 23.1). The readiness wording is corrected in the header and in this section.

Readiness: once section 26 is signed, this spec is the contract for starting implementation under the gates of section 23. It does not claim that the design is proven. The owner chose direction B provisionally, and the gates, not this text, confirm it or reopen it.

## 3. Ownership boundary

| Owns | Does not own |
|---|---|
| The envelope v4, canonical serialization and event hash; the v3 legacy reading rule | What an event means; reducers and views of each domain |
| The stream registry: type, scope, `sealOnWrite`, schema version | Which domain owns which type (the consumer registers it) |
| The store id (section 5) | Writer identity (Session Identity) |
| The machine id (section 5): minting, reading and the one validity check | Identity (`packages/identity/rust`); Store depends on the crate without its host provider |
| Open logs: location, append, batch framing, `fsync`, recovery of uncommitted batches, per-stream sequence and its high-water mark | Business preconditions and the Work critical section (the consumer, under its own gate) |
| Sealing: rotation, git object layout, compare-and-swap ref update (through the Git component's Publication port), receipt, recovery | Locks as a mechanism (holder-lock); Store only declares its two lock rows |
| Reading: the reader protocol, verification, dedupe, deterministic order, cursors | Claims, leases, worker slots (runtime) |
| Sharing: fetch refspec, push of the own ref, reconciliation of the own ref, mirrors (fetch and push run through the Publication port) | Work-tree commits, merges and land (Git component; today the 4.3-R main door); git plumbing and the publication of `refs/fgos/*` (the Git component's Publication port) |
| The verbs `fgos events sync|status|seal|export`, the doctor checks of section 21, the migration | Scheduling any process; there is no daemon |

There is one implementation of the core: the Rust crate `fgos-store`. There is no Node facade: Node product code never opens the store, and repo scripts and tests reach the addon's store handle directly (the facade `src/store/` was removed after d0b341ec86). Rust consumers (observe, `fgos-work-state`) link the crate. Git access for `refs/fgos/*` goes through the Git component's Publication port (`docs/platform/git/spec.md` section 4: write objects, compare-and-swap a ref, read and walk a chain, fetch, push). Store is the only production writer of event refs and calls that port for every one of them; the crate has no git driver of its own. Store still decides everything the protocol decides: it supplies the seal and merge manifests and the parent order, and Git never computes an event union, coverage or a business conflict outcome. The protocol of sections 10 and 14 is unchanged by this placement (section 20).

## 4. Layering and locks

```text
consumers (Work, observe ...)    register streams; own gates, reducers, caches
     |  read(cursor) / append(stream, events, cursor) / seal / sync / export
Store (fgos-store)            envelope, open logs, seal, reader, order, sharing
     |                 |                    |
holder-lock         Session Identity     Git component (fgos-git): Publication port
(event-append,      (writer id, src)      -> git object store (refs/fgos/*)
 event-seal)                              plumbing only: no index, no work tree, no HEAD,
                                          no main-checkout lock, no main door
```

Store never imports a consumer. Store depends on the Git component, never the reverse: Git imports no consumer. A consumer never writes an open log or a ref itself.

Two new registry rows in `packages/holder-lock/contracts/lock-registry.v1.json`, both kind `mutex`, scope `repo`, path template `<eventOpenRoot>/locks/<name>.lock` (a new template resolved by section 8):

| Lock | Rank | Held for | Taken by |
|---|---|---|---|
| `event-seal` | 58 | one seal or one sync | any process of the store, `try` for opportunistic triggers, wait for explicit verbs |
| `event-append` | 70 | one append (recovery, write + `fsync`) or one rotation rename | the crate, in process, never across a git call |

Rank order today (`docs/platform/holder-lock/spec.md:114-126`): `main-checkout` 50, git `index.lock` 55, `state` 60. Consequences, enforced by the rank rule (`docs/platform/holder-lock/spec.md:155`):

- An append may run inside the Work gate: `state` (60) then `event-append` (70).
- A seal or sync can never run inside the Work gate: `event-seal` (58) under `state` (60) throws `lock-order-violation`. The facade also refuses `seal` and `sync` with `store-seal-under-state` when the caller's `LockScope` holds `state`, because the gate and the route may live in different processes.
- Publication takes no rank-50 lock at all. It never calls `withMainCheckout`, never uses the `checkpointMainFgos` adapter, and never touches `main-checkout.lock`.
- No Store route ever takes `state`, so a process holding `state` that waits on `event-append` cannot deadlock with a sealer: the sealer holds `event-append` only for a rename and never waits for `state`.

## 5. Identities

| Identity | Meaning | Source |
|---|---|---|
| Machine id | Names the published ref `refs/fgos/events/<machine-id>` | 1. repository-local git config `fgos.machineId` (per clone, never tracked); 2. `<stateRoot>/machine-id`, minted once by the Identity component (`fgos doctor --fix`, fix `identity-machine-id`) as `<hostname-slug>-<6 random base32>`. Format `^[a-z0-9][a-z0-9-]{1,62}$`, checked in one place, `fgos_identity::machine::valid_machine_id`; Store reads it through that crate and keeps only this ref-name rule (the per-clone override) and its own error codes. `stateRoot` is holder-lock's (`docs/platform/holder-lock/spec.md:168-178`), so a process with another state root is another machine, as holder-lock already defines |
| Store id (`origin`) | Ordering identity of one open root; one per clone | Minted at first append, random 128-bit, written once to `<eventOpenRoot>/store.json` with the machine id at creation. Moving the clone moves the file, so the store keeps its id. On Linux a renumbered block device does not change that (section 8) |
| Stream | One sequence space inside a store: `project`, `local`, or `branch:<branch-key>` | Scope of the registered type; branch key below |
| Project consumer stream (clarification, 2026-10-20) | `project:<name>`: a `project`-scope sequence space of its own for one consumer, for example `project:porting` (porting used it until 2026-12-15, when porting state went back to the distill skill; no stream of that name is read from legacy history any more, see the decision entry of 2026-12-25 at the end of this spec) (the plan’s project consumer stream clarification; Work keeps `project`). It has its own `seq` and open log but is sealed onto the same `refs/fgos/events/<machine-id>` and shared exactly like `project`. `<name>` follows the branch-key slug grammar | Declared by the consumer's registry entry; no protocol change |
| Writer | Who wrote the event (`src`) | Session Identity `{id, source}`; recorded, never used for order or lock authority |

The ref is per machine because that is the unit of sharing; the store id is per clone because two clones on one machine have independent open logs and must not share a sequence space (section 14).

## 6. Envelope

One event is one JSON line.

| Field | Meaning |
|---|---|
| `v` | 4 (3 is the legacy shape, read by its own rule) |
| `type` | Registered stream type, `<domain>.<name>` or a legacy name such as `decision` |
| `scope` | `project`, `branch` or `local`, copied from the registry at append |
| `origin` | Store id |
| `stream` | `project`, `local` or `branch:<key>` |
| `seq` | Per (`origin`, `stream`) monotonic counter from 1, assigned by the store under `event-append`, never reset by sealing, restart or rotation |
| `seen` | Map `"<origin>:<stream>" -> seq`: the highest event of each other stream the writer's view had folded when it decided (section 12). Own stream omitted |
| `ts` | Writer wall clock in UTC, fixed width `YYYY-MM-DDTHH:MM:SS.sssZ`, so that byte order is time order; informational and a last tie-break only |
| `src` | Writer id from Session Identity |
| `schemaVersion` | Payload version declared by the consumer |
| `payload` | Domain data, opaque to the store |
| `h` | Full SHA-256 hex of the canonical line without `h` |

Canonical serialization: keys sorted, no insignificant whitespace, UTF-8, one trailing newline. `h` is the event identity. The batch commit marker of section 9 is a line of the open log and of a sealed `events.jsonl`, but it is not an event: it has no `h`, takes no `seq` and is never folded.

Legacy v3 lines (`{seq, ts, type, payload, v, src, h}` with a 16-hex `h` of `JSON.stringify` in insertion order, `src/state/events.mjs:480-498` (deleted in 53523a917); baseline lines with no `h`) are verified and deduplicated by their own rule (`src/state/replay.mjs:882-889`: `h` when present, else the raw line), never re-canonicalized and never rewritten.

## 7. Streams, scopes and refs

A consumer registers each type once in a versioned contract file of its own package: `type`, owning domain, `schemaVersion`, `scope`, and `sealOnWrite` (true for lifecycle types). Rules:

1. A type keeps one scope for its life; changing scope is a new type.
2. Shared truth is `project` only. Anything another session or machine must rely on (item status, answers, decisions, approvals, land results) may not be `branch`. Every `work.*` type and `decision` are `project`.
3. A `branch` event may name a `project` entity; a `project` event never points into branch content.
4. Appending an unregistered type is refused (`store-unregistered-type`).

| Scope | Sealed into | Pushed | Visible to |
|---|---|---|---|
| `project` | `refs/fgos/events/<machine-id>` | yes, by sync | every worktree of the clone at once (open log); other machines after seal, push and their fetch |
| `branch` | `refs/fgos/branch-events/<machine-id>/<branch-key>` | never | that branch's consumers; the project after promotion |
| `local` | `refs/fgos/local-events/<machine-id>` | never | this clone only |

Branch key: a slug of the worktree's branch name at the stream's first append, recorded in the stream; it survives a worktree move; a branch rename is not followed (known limit). Promotion at land is a `project` event `store.promote {stream, throughSeq, tip}` appended by the land operation (a consumer policy of the Git component, like the Iron Law gate); the seal commit that carries it has the branch tip as a second parent, so the branch objects travel with the project ref. Promoted branch events are ordered at the position of their promote event. The store has no abandon operation (it had no caller and was removed); nothing in the project references an unpromoted branch's ref or open log. A branch stream whose worktree is gone without land is an orphan: `fgos events status` and doctor list it, and nothing promotes it automatically. No consumer registers a `branch` type today; the contract is fixed now so the first one does not invent another path.

## 8. Open root (storage-location port)

`<eventOpenRoot>` is `<git-common-dir>/fgos/events`, resolved once per process with `git rev-parse --path-format=absolute --git-common-dir` (Git's floor applies, section 21), environment scrubbed of `GIT_*`. Every linked worktree of a clone resolves the same root, so all sessions of one clone share one store. There is no environment or config override; tests use real temporary repositories. This removes the two-override precedence gap the council found in the draft.

Layout:

```text
<eventOpenRoot>/
  store.json                       {v, storeId, machineId, createdAt}; written once
  locks/event-append.lock, locks/event-seal.lock
  <stream>/active.jsonl            the one log being appended: batches of event lines, each closed by a commit marker (section 9)
  <stream>/closed/<first>-<last>.jsonl   rotated, immutable, awaiting publication
  <stream>/hwm.json                {lastSeq} written at rotation (tmp, fsync, rename, fsync dir); a hint, never the only source (section 9 step 4)
  <stream>/sealed.json             {lastSeq, commit, cover, certified} the last verified receipt, the coverage map and the certified commits of the last complete walk of the stream's ref (section 11); written durably before any segment is deleted; a cache, verified against the ref
```

Topologies: a plain repository, a linked worktree (also on another filesystem, because the open root is in the common dir), `--separate-git-dir`, and a bare repository with worktrees resolve to one valid root (measured by experiment 1, `N-2`). Implementation result (proof `packages/store/rust/open/tests/topologies.rs`): a plain repository, a linked worktree and a submodule with its own git directory resolve as stated, and a bare repository holds a store; a worktree of a bare repository is refused `untrusted-worktree` by the door every program opens. `--separate-git-dir` and an absorbed submodule (a `.git` file pointing into the superproject's `modules/`) are refused before any store exists with Git's `trusted-main-gitfile-unsupported` (Git spec sections 3 and 17), because Git's resolver does not trust a gitfile main checkout; support for them follows Git. A submodule has its own common dir and therefore its own store; that is correct and documented. A directory that is not a git repository is refused with `store-no-repository`; fgOS Work already depends on git worktrees and merges, so this spec does not add a second, non-git storage form. The open root must be on a local filesystem with atomic `rename` and directory `fsync`; holder-lock's `guarantee(path)` is asked for `<eventOpenRoot>/locks`, and `none` (NFS, SMB, CIFS) refuses with `store-unsupported-filesystem`. Decision (coordinator, 2026-10-20, within the approved frame): these two layouts are unsupported for now; Git's trusted-main model is revisited only if a workspace on the owner's machine list uses a gitfile layout.

Moving a clone (`mv`) keeps its store id: `store.json` travels with the common directory and is accepted while the recorded machine id equals the current one and the common directory still has the recorded file identity (`commonDirDevIno`: on Linux the form of `docs/platform/git/spec.md`, "Repository identity", that is `fsid:<16 hex digits>:<inode>` on ext4 and btrfs and `<st_dev>:<st_ino>` elsewhere, and a recorded `<st_dev>:<st_ino>` is accepted while that device is the present one or an alias in a counting `<git-common-dir>/fgos/identity.json`; `<volume-uuid>:<st_ino>` from `ATTR_VOL_UUID` and `st_ino` on macOS, because macOS does not guarantee `st_dev` across a remount or reboot; `<volume-serial>:<file-id>` on Windows, the volume serial number and the 128-bit file id that `GetFileInformationByHandleEx(FileIdInfo)` reports for the directory, and a volume that keeps no such id is refused like a macOS volume without a UUID). The recorded path is where the store was created and is not checked. A copy, or a move to another filesystem, has a new inode and is refused by name, so it can never reuse the store id (a block-level copy on Linux ext4 or btrfs keeps the filesystem id and inode and is not told apart); on Linux a store whose inode matches but whose device is unknown is refused with `store-moved`, and the refusal says the disk was renumbered and names `fgos doctor --fix --only git-common-dir-identity`; an `identity.json` that cannot be used refuses the store (`store-integrity`, or `store-io` when it cannot be read); a volume without a persistent UUID (such as a mount returning `ENOTSUP`, `EINVAL`, or an all-zero UUID) is refused with `store-unsupported-filesystem`; on macOS a volume copied block by block keeps its volume UUID and inodes and is not told apart from the original; a changed `fgos.machineId` is refused by name too.

Deleting a clone deletes its unsealed events. That is the price of keeping open logs with the repository they belong to; the seal cadence bounds it (section 16).

## 9. Append (the ack point)

`append(stream, events[], {cursor})`, one batch is one settlement unit:

1. Before any lock: validate types against the registry, resolve the writer id, canonicalize payloads.
2. Take `event-append` (in process, a kernel lock through the crate).
3. **Drop an uncommitted batch.** Bytes of `active.jsonl` after the last commit marker that verifies (step 6) belong to an appender that died before its ack. Truncate them, complete event lines included, and `fsync` the file; the lock proves no live appender is mid-write. No reader folded those lines (section 11), so their `seq` were never visible and are assigned again. This is automatic recovery, not a doctor step.
4. **Recover the high-water mark** before any `seq` is assigned, from local files only and with no git call. Its sources are:
   - the `lastSeq` of `sealed.json`, the verified receipt that section 10 step 2.4 writes before any segment is deleted;
   - the range of every closed segment;
   - `hwm.json`;
   - the committed events of `active.jsonl`.

   Closed segments that end at or below the receipt are published and await deletion. The other segments must run contiguously from the receipt's `lastSeq` plus one, and the first committed event of `active.jsonl` must follow them. The stream's last `seq` is the highest of these values.

   A gap, an overlap above the receipt, or an `hwm.json` above every location refuses the append with `store-seq-recovery-conflict` and assigns nothing. The consumer treats this like `catch-up-required` (section 13): it leaves the gate and runs `seal(stream)`, which rebuilds a lost receipt by a walk of the own ref (section 10 step 2.1), and then it enters again. A conflict that remains after that is corruption, and doctor fails. When `hwm.json` is behind, it is rewritten (tmp, `fsync`, rename, `fsync` dir).

   A crash between the rotation rename and the `hwm.json` write (section 10 step 1) therefore never makes a later append reuse a `seq`, because the renamed segment holds the value (model check C1, section 23.1).
5. If `cursor` names this stream and its `seq` differs from the current last `seq`, refuse with `stale-cursor`: the caller decided on a view that missed an event of its own stream. This is a stream-level second net, never business CAS.
6. Assign consecutive `seq`, set `seen` from the cursor, and compute `h`. Write the event lines and then one commit marker, all with one `write`. The marker is the canonical line `{v: 4, kind: "batch-commit", origin, stream, firstSeq, lastSeq, count, sha256}`, where `sha256` is that of the batch's event-line bytes. Then `fsync` the file, and `fsync` the directory when the file was created.
7. Release. Return `{origin, stream, firstSeq, lastSeq, h[]}`.

The ack point is the end of step 6. From there, the events survive a process crash, and they survive an operating-system crash on a filesystem that honors `fsync`. Until sealed they sit at the L7 local-only durability level (this machine only, `docs/platform/platform-foundations.md#l7-durability-ladder`); after seal they sit at the commit-retained level in the local object store; after push a remote copy exists.

A batch is all-or-nothing for readers. They fold an event line only when a commit marker that verifies (count, `seq` range and `sha256`) closes it. Any prefix of a batch that a short write or a crash leaves behind, complete lines included, is never folded and is dropped by step 3.

This spec keeps the promise and frames the batch, instead of dropping the promise, because a Work batch is one settlement unit (section 13). Its consumers fold it as one mutation. A visible prefix would fold a half-mutation that nobody acknowledged and would push the repair into every reducer. The model check showed that the rule of folding complete lines alone breaks the promise (C2, section 23.1).

One open log per stream, not per writer: the per-writer files of today (`src/state/store.mjs:146-180` (deleted in c59e306753)) existed so that tracked files would merge; outside the work tree that reason is gone, and one log under one lock gives the per-store total order section 12 needs.

## 10. Seal

`seal(stream)` runs under `event-seal`, never inside the Work gate (section 4). Steps:

1. **Rotate.** Under `event-append`, first run the recovery of section 9 steps 3 and 4. Then, if `active.jsonl` is non-empty (it now ends with a commit marker that verifies):
   1. `fsync` it;
   2. rename it to `closed/<first>-<last>.jsonl`;
   3. `fsync` both `closed/` and the stream directory, because the rename crosses two directories;
   4. write `hwm.json`.

   The next append creates a new `active.jsonl`. Release `event-append`. Appends wait only for this rename.
2. **Publish**, for each closed segment in `seq` order, with no append lock held:
   1. Verify the segment. Every event line's `h` must verify. Every batch must be closed by a commit marker that verifies, and the segment must end with one. The event `seq` must be contiguous. `first` must equal the own stream's last sealed `seq` plus one. That last sealed `seq` is `cover[(own origin, stream)]` after a coverage walk (section 11) from the ref's current tip. The walk starts from the `cover` and `certified` in `sealed.json`; when that file is missing, it starts from empty coverage and no certified commit, and runs to the roots. `sealed.json` is only a cache, and its `lastSeq` must not exceed the walked value. A gap stops with `store-chain-gap`.
   2. Write the objects of a sealed changeset (a commit of kind `seal`, table below):
      - blob `events.jsonl`: the segment bytes, commit markers included, unchanged;
      - blob `seal.json`: canonical `{v: 1, kind: "seal", origin, stream, scope, machineId, firstSeq, lastSeq, count, sha256}` where `count` is the number of events and `sha256` is that of the segment bytes;
      - tree with exactly those two entries;
      - commit: first parent is the ref's current tip (none for the first); a commit whose segment carries a `store.promote` event has the promoted branch ref's tip as second parent; author and committer `fgOS Event Store <event-store@fgos.invalid>`; message `fgos-events seal <origin>:<stream> <first>..<last>`.
   3. Compare-and-swap the ref with `update-ref <ref> <new> <old>`, where `<old>` is the tip read in step 2.1 (the all-zero id when the ref is new). The call goes through Git's Publication port (`docs/platform/git/spec.md` section 4), with no index, no work tree and no porcelain. Durability of the objects, the ref and their directories is the port's job: Git fsyncs the object fan-out directories, the directory chain of the ref and its WAL itself, and treats `core.fsync` only as a backend input (Git spec section 10, "Directory durability is Git's own job"). The store passes no fsync configuration.

      A failed compare-and-swap exits non-zero and changes nothing. In V-REF-01, eight concurrent swaps had one winner, and the seven losers each succeeded after rereading the tip. A caller rereads the tip and runs step 2.1 again from it before any retry; it never retries with the stale `<old>`. Inside the store, `event-seal` serializes seal and sync, so the reread tip either is the commit of the store's own receipt (crash recovery, table below) or was moved by an actor outside the store. In the second case, stop with `store-ref-moved`, keep the segment, and doctor fails.
   4. Receipt: read the ref back, then read the blob `<new>:events.jsonl`. The ref must equal `<new>`, and the blob's SHA-256 must equal the segment's. The receipt `{ref, commit, sha256, firstSeq, lastSeq}` goes to `sealed.json` together with the walk's `cover` and `certified`, with `lastSeq` kept apart from the emitted coverage. `<new>` is added to `certified` only when every event in `<new>` and its ancestors has been emitted, the coverage has been raised to match, and nothing is deferred (sections 11 and 12); otherwise the receipt is still written, so the deletion of step 2.5 may proceed, but `<new>` is not certified. The file is written with tmp, `fsync`, rename and `fsync` dir, so that it is durable before step 2.5.
   5. Only after the receipt: delete the closed segment and `fsync` the directory.
3. Re-list `closed/`; repeat while segments remain (bounded per call), so a lifecycle seal that lost the `try` race is picked up by the running sealer.

**Commit kinds.** A ref is a commit DAG, not a linear chain: promote commits and merge commits have two parents. Each commit's tree is that commit's own changeset, never cumulative, so a merge commit does not combine its parents' trees.

| Kind | Parents | Tree | Written on |
|---|---|---|---|
| `seal` | the ref's previous tip (none for the first) | exactly `events.jsonl` and `seal.json {kind: "seal", ...}` | own `events`, `branch-events`, `local-events` refs |
| `seal` carrying a promote | the ref's previous tip, then the promoted branch ref's tip | as `seal` | own `events` ref |
| `merge` | the own tip, then the mirror tip (section 14 step 3) | exactly `seal.json`: canonical `{v: 1, kind: "merge", machineId, parents}`; no `events.jsonl` | own `events` ref |
| `legacy` | none | the legacy files and `seal.json {kind: "legacy", ...}` (section 18) | `refs/fgos/legacy` only |

Chain invariant: for one (`origin`, `stream`), every seal commit descends from every earlier seal commit of the same (`origin`, `stream`). Only the store with that origin writes them, it writes them onto its own ref, and that ref moves only forward (compare-and-swap seal, fast-forward or merge, never rewind). Step 2.1 and the gap check of section 11 depend on this invariant. Pruning in the coverage walk does not depend on it: a covered seal can still have an unread ancestor of another origin under a merge (model check C4), so section 11 prunes only at certified commits.

Recovery is part of every seal and every sync; any process of the store runs it, so the events of a crashed session are sealed by the next fgOS command on that clone, with no `doctor --fix`:

| Crash point | What remains | Next seal does |
|---|---|---|
| During append | An uncommitted batch (a torn line, or complete lines without a commit marker that verifies), never acked | The next append or rotation drops it under `event-append` (section 9 step 3); readers never fold it |
| During the rotation rename | `active.jsonl` or the closed segment, never both (atomic rename) | Normal publish |
| After the rotation rename, before `hwm.json` | A closed segment and a stale `hwm.json` | The next append or rotation recovers the high-water mark from the closed segment and rewrites `hwm.json` before assigning any `seq` (section 9 step 4) |
| After objects, before `update-ref` | Unreachable objects; segment intact | Publishes again; old objects are garbage for git |
| After `update-ref`, before the receipt or the delete | Segment and a ref that already contains it | Finds the ref's last sealed `seq` covering the segment, checks the blob hash, writes the receipt, deletes. A hash mismatch stops with `store-seal-mismatch` and deletes nothing |
| After the receipt, before the delete | Segment, a ref and a receipt that cover it | Deletes the segment; section 9 step 4 treats it as published and awaiting deletion |
| After the delete, before the directory `fsync` | The segment may reappear after power loss | Same as the previous row |

Invariants: data moves only forward, `active` to `closed` to ref. Each move makes the next location durable before it removes the previous one. A ref moves only forward by compare-and-swap and is never rewound by the store. A segment is deleted only after a durable, verified receipt. Nothing is truncated except an uncommitted batch. No `seq` is assigned before the high-water mark is recovered from every local location.

## 11. Reader protocol and read boundary

`read(streams, cursor)` returns every event with `seq` above the cursor for each requested stream, verified, deduplicated by `h`, in the order of section 12, plus the new cursor. For the store's own streams it reads in the same direction the data moves:

1. Open `active.jsonl` and read it through that descriptor; fold only events of batches closed by a commit marker that verifies (section 9).
2. List `closed/` and read each segment; a segment that vanished (`ENOENT`) is recorded.
3. Read the tip of each ref that can carry a requested stream, then run the coverage walk below from those tips with the cursor's coverage map and certified commits, reading only the ranges the cursor lacks.

Why no acked event is lost and none is counted twice while a seal runs: an event acked before the read starts is in `active`, in `closed`, or in the ref. If it leaves `active` before step 1 opens it, the rename has already put it in `closed`, which step 2 lists later. If its segment is deleted before step 2 reads it, the ref already contained it (deletion follows the receipt), and step 3 reads the ref later; refs only move forward. Reading a range from both a segment and the ref is removed by the `h` dedupe. The result must be contiguous from the cursor to the highest `seq` read; a hole the ref does not fill is `store-gap` (corruption, never skipped).

**Coverage walk (M4, corrected after the model check).** The input has three parts:

- a set of tips;
- a coverage map `cover[(origin, stream)] -> seq`;
- a set `certified` of commit ids. Each one is a commit that an earlier complete walk processed together with every one of its ancestors.

The map and the set are taken from the cursor, and both are empty for a rebuild. The output is every sealed range above the coverage, the new coverage map and the new certified set. The walk order does not matter, because order comes from section 12.

1. Put the tips on a stack. The visited set starts empty.
2. Pop a commit. If it is already in the visited set, skip it; otherwise add it to the set.
3. If the commit is in `certified`, stop on this path and do not push its parents. This is the only pruning rule. A seal whose `lastSeq <= cover[(o, s)]` is **not** pruned. Coverage says that its events were folded. It does not say that its ancestors were read: a merge can place a seal of an origin the reader has never seen under a later seal of a covered origin (model check C4).
4. Otherwise read its `seal.json`. For a `seal` commit, read the part of `events.jsonl` above `cover[(o, s)]`, selected by the `origin` and `stream` in `seal.json`, and keep only the batches that commit markers close. For a `merge` commit, read nothing. Then push every parent.
5. When the stack is empty, the walk is complete. Only then is the cursor changed:
   - `cover[(o, s)]` is raised to the highest `seq` that section 12 emitted for each (`o`, `s`), and only if the ranges read for it are contiguous from the old value. A hole is `store-gap`. An event that section 12 defers raises no coverage, so `cover` stops before it (section 12).
   - If nothing was deferred, the walk's tips are added to `certified`.

   An incomplete walk (error or interruption) changes neither the coverage nor `certified`.

Termination: each commit is visited at most once, and descent stops at the first certified commit on each path; with no certified commit it reaches the roots. A walk therefore visits the commits added since the last complete walk, plus every commit reachable from them that no certified commit covers. That is O(V + E) of the reachable DAG in the worst case: on a rebuild, after a lost `sealed.json` or cursor, and when new commits attach below the old tips, for example a merge whose parent is an interior commit of another ref. An origin the reader has never seen has coverage 0, and its seals are read on every path until a certified commit or the root, so a new origin is discovered and never skipped. An implementation may keep more certified ids than the tips of complete walks, for example every commit they processed. Only complete walks with nothing deferred add to that set, and losing it only shrinks it, so the cost of a lost set is a longer walk and never a missed commit. Every walk runs outside the Work gate.

**In-gate bound.** Inside the Work gate (section 13), `read` runs only steps 1 and 2 for the store's own streams. It never runs step 3: no commit-DAG walk and no process spawn run inside the gate. Suppose the cursor's own-stream `seq` is below what `active` and `closed` still hold, either because a segment vanished or because the cursor is older than the oldest unsealed event. Then `read` returns `catch-up-required` without walking, and the consumer catches up outside the gate before entering again. Foreign and legacy streams are never caught up inside the gate. In steady state the cache cursor equals the own stream's last `seq`, because every gated append folds and writes the cache before the gate is released. The in-gate read is then a tail read of `active.jsonl`.

Read boundary: own-clone events are visible to every worktree of the clone from their ack, including unsealed ones. An append in progress may or may not be visible. An uncommitted batch is never visible. Events of other machines are visible after they seal and push and this clone fetches. Events of another clone on the same machine are visible after both sync, like another machine. An event whose causal predecessor has not arrived is held back (section 12).

Foreign streams are read from mirror refs (section 14), and the legacy history from `refs/fgos/legacy` (section 18). The model check of section 23.1 ran against spec v2 before this text. It found no lost acked event and no double count in the active, closed, ref read order. It found three defects that this text corrects: `seq` reuse after a rotation crash (section 9 step 4), exposure of a partial batch (section 9), and the coverage stop (step 3 above). The corrected rules are design arguments that the stress test of section 23.2 item 2 must confirm before code is accepted.

## 12. Order

Wall clock never decides order alone. The order is the output of one algorithm over a set of events, so that every machine holding the same set computes the same sequence (M2).

Placement before the sort:

1. **Legacy events** form a prefix in the legacy order `(ts, file, seq)` with the legacy dedupe, exactly as `src/state/replay.mjs:870-889` (deleted in c59e306753) does today, because the legacy import keeps every file name (section 18). They precede every v4 event and take no part in the sort.
2. **Promoted branch events.** A `store.promote {stream, throughSeq, tip}` event forms one block with the events it promotes. Those are the named branch stream's events up to `throughSeq` that no earlier promote named. The block is the promote event followed by the promoted events in `seq` order. In the sort the block is one node: it takes the sort key of the promote event and the causal inputs of all its members, minus the edges inside the block. Branch events that no promote names are not part of the project order.
3. **Dedupe** by `h`. Two different events with the same (`origin`, `stream`, `seq`) are `store-seq-conflict`, a corruption that is never ordered.

Causal graph: there is an edge `a -> b` when (i) `a` and `b` are in one (`origin`, `stream`) and `a.seq = b.seq - 1`, or (ii) `b.seen["<a.origin>:<a.stream>"] = a.seq`, which means `b`'s writer had folded `a` and everything before it in that stream. The graph has no cycle. `seen` names only events acked before `b` was decided, so every edge points from an earlier ack to a later one. A block adds no cycle either, because the promoted events and everything they saw were acked before the promote event was appended. A cycle found in an event set therefore means corruption. It is reported as `store-order-cycle` and is never broken by dropping an edge.

Causal closure: when an event's predecessor named by (i) or (ii) is absent from the set (not fetched yet), that event and everything that depends on it are **deferred**. A deferred event is handled as follows:

- It is not folded into any view. `read` reports it, and `fgos events status` lists it with the missing (`origin`, `stream`, `seq`).
- No cursor advances past it. For its (`origin`, `stream`) the coverage stays at the last emitted `seq`, so the next read returns the event again. A walk that leaves any event deferred certifies no commit (section 11). Deferral along edge (i) defers the rest of that stream, so the held part of a stream is always a suffix.
- It is incomplete data, not corruption. The remedy is a later sync, and nothing waits on the network inside the Work gate. Publication does not assume that the ref carrying a predecessor has been shared: `b` can arrive on one ref before `a` arrives on another (model check C5).
- It is emitted once its predecessor arrives.

The sort therefore runs over the causally closed subset, and its output is a function of that subset alone.

Sort: a deterministic topological sort (Kahn). A node is ready when all its predecessors have been emitted. The sort repeatedly emits the ready node with the smallest key (`ts`, `origin`, `stream`, `seq`), compared field by field as bytes. The keys sit inside the hashed bytes and are unique per event, so no tie remains and no engine-dependent comparator is involved. No pairwise comparator that mixes causality and timestamps is used anywhere. The model check showed that such a comparator can be cyclic (C3), and it ran this sort 36,864 times with one result per case (section 23.1).

Contract:

- Deterministic: the same event set gives the same sequence on every machine.
- Causal: when `b`'s writer had folded `a`, `a` is emitted before `b`.
- **Incremental fold equals the sort only in one proven case.** That case is new events of the store's own stream, appended under the Work gate, folded into the same view their writer decided on, with no foreign event, released deferred event or promote block added to the set since that view.

  The argument: an append's `seen` names the highest folded `seq` of every other stream in the view (section 9, step 6), and the new event's predecessor in its own stream is the previous event of that stream. Every event in that view is therefore a causal predecessor of the new events, and the new events become ready only after the whole view has been emitted. Appending them to the folded view gives the sequence that sorting the enlarged set gives.

  The reader checks the condition. Each new event's `seen` must cover the cursor's position in every other stream; if it does not, the new event was decided on another view and the claim does not hold. Work's single cache, read and written under the gate (section 13), meets the condition. Outside this case the store does not claim it.
- **The cursor is coverage, not an offset.** A cursor records which events a view has folded: per-stream positions, coverage and certified commits (section 15). It is not a position in an immutable global order. Store does not promise that the sequence of one event set is a prefix of the sequence of a larger set, because a late concurrent event can sort before events already folded. In model check C6, `[x(ts=2)]` became `[y(ts=1), x(ts=2)]`, and both views are causally closed. When the set grows in any way other than the proven case, the consumer replays the suffix from the first position where the new sequence differs from the folded one, or rebuilds (section 15). A global append-only prefix would need a publication watermark or a consensus protocol, and this spec has neither.
- On one clone, every acknowledged precondition holds again at replay, because the Work gate makes each writer's view current for its own stream.
- Across clones and machines, a success is final against every event its writer had seen and provisional against concurrent events it had not seen (owner decision 2026-10-17 15:13; no online coordinator). When a later sync brings a concurrent event that makes a replayed precondition false, the consumer's reducer must record a conflict instead of applying the event. Work must implement that reducer rule before a second store's `project` events are folded into its view (acceptance item in section 23). Store reports the concurrency; it never picks a business winner. The reducer stops with `work-replay-precondition` when the event's writer had seen every event that precedes it in the order (for each other stream, the highest earlier `seq` is covered by the event's `seen`; legacy events count as seen). Seen events always sort before the event, so the prefix then equals the writer's own view, and a failed precondition is a local bug. When an earlier event was not seen, a late concurrent event can reorder which of two writes applies, so the failure is a recorded conflict even when its writer had seen the event it fails against (2026-10-22: this replaces the earlier rule that threw only while the history held a single clone's events, which made the throw unreachable once a second clone had synced).

## 13. Work gate: the read-check-append serialization (C1)

Today every Work mutation runs read, precondition and append as one critical section under `events.lock`, and refreshes the view inside the same lock:

| Mechanism today | Code |
|---|---|
| The lock and its reason (duplicate `seq` without it) | `src/state/events.mjs:26-52` (deleted in 53523a917), `withEventsLock` at `:416` |
| Read-check-append plus view refresh in one section (tsk-1q5 lost-update fix) | `src/state/store.mjs:222-255` (deleted in c59e306753) (`refreshView`, `withEventsLockAndRefresh`) |
| Lock deliberately scoped to the whole `.fgos/`, because a per-file lock would stop serializing the CAS preconditions | `src/state/store.mjs:132-140` (deleted in c59e306753) |
| `moveWork` lookup, `expectedStatus` CAS and append | `src/state/store.mjs:646-668` (deleted in c59e306753) |
| `addWork` existence check and append | `src/state/store.mjs:275-284` (deleted in c59e306753) |
| `settleClaim`: `claims.lock` inside `events.lock`, re-read of the claim | `src/state/store.mjs:1147-1170` (deleted in c59e306753) |
| Registry: `state` hot-mutex, rank 60, replacing `events.lock` and `claims.lock` | `lock-registry.v1.json:164-170` |

This spec keeps that serialization and moves only the append target. The gate is Work's, not the store's: plan 4.3-S's `withStateTx` on the `state` hot-mutex (rank 60, one per clone; its files are owned by the holder-lock registry, which plan 4.3 P00 sets to `<fgosDir>/locks/state.hot` with the kernel lock `<fgosDir>/locks/state.reclaim.lock` for reclaiming a dead holder) is the Work gate. A Work mutation becomes:

1. Before the gate: resolve writer id and anything that needs a child process; catch the view up with the full reader (section 11, steps 1-3), replaying or rebuilding when a mirror or legacy tip changed or a deferred event became ready (section 15).
2. Inside `withStateTx(state)`:
   - `read(project, cursor)` with the in-gate bound of section 11, and fold into the cache view. On `catch-up-required`, release the gate and return to step 1.
   - Check the precondition (FSM, capacity, claim).
   - `append(project, events, {cursor})`. Treat `stale-cursor` as a bug. On `store-seq-recovery-conflict`, release the gate, run `seal(project)` and return to step 1.
   - Fold the new events and write the cache with the new cursor. Settle the claim if any.
3. Release the gate, ack to the caller.
4. After the gate: if any appended type is `sealOnWrite`, `seal(project)` with `try`.

No commit-DAG walk, no git call and no process spawn runs inside the gate. A foreign event fetched after step 1 is not folded by this mutation. Its `seen` then names exactly the foreign coverage of the view, so section 12 treats that event as concurrent and loses nothing. A rebuild computed outside the gate is installed under the gate only when the own-stream positions it was computed from are still current; otherwise it is computed again, at most 5 times (the retired `eventStore.rebuild.maxAttempts`; no consumer rebuilds a view any more). After the last mismatch the consumer stops with `store-rebuild-busy`: the current cache stays valid, no stale snapshot is installed, and the result is never reported as a successful rebuild. An ordinary mutation that keeps losing the catch-up race has its own budget of 5 attempts and stops with `store-catch-up-busy`; it never borrows the rebuild budget. Once the append is acknowledged, a failing staged effect or cache write is reported as `store-acked-effects-incomplete`, which carries the acknowledged events and the original error: the batch is durable, so a caller never retries it. Retrying alone cannot promise progress under sustained writes (the corrected model check found that livelock, N1); a handoff that guarantees installation is a later item that needs its own proof.

The per-stream `event-append` lock protects only the bytes and the sequence of one open log; it never replaces the gate. The draft's lines "Per-writer lock; writers never contend" (draft section 11) and "P01 and P02/P04 are re-cut around claims only" (draft section 15) are withdrawn.

## 14. Sharing across machines

Refs in each clone:

| Ref | Written by | Exchanged |
|---|---|---|
| `refs/fgos/events/<own-machine-id>` | this clone's store (seal, reconcile) | pushed by sync, never force |
| `refs/fgos/remotes/<remote>/events/<machine-id>` | `git fetch`, through the refspec setup writes | fetched; read-only to the store |
| `refs/fgos/legacy` | the cutover, once | pushed once, fetched like the others |
| `refs/fgos/branch-events/...`, `refs/fgos/local-events/...` | this clone's store | never |

A default clone or fetch carries only `refs/heads/*`; its refspec is `+refs/heads/*:refs/remotes/origin/*`. In V-REF-01 a fresh clone had no `refs/fgos/*` (`rev-parse` exit 128) until an explicit refspec fetched it. Setup therefore installs two fetch refspecs on the remote named by `store.remote` (default `origin`), in the repository-local git config:

- `+refs/fgos/events/*:refs/fgos/remotes/<remote>/events/*`
- `+refs/fgos/legacy*:refs/fgos/remotes/<remote>/legacy*`

2026-10-19: Git RepositoryConfig owns these mappings; Store reads its policy rather than maintaining a copy. The legacy wildcard tolerates a remote with no legacy ref before cutover; its empty suffix preserves the exact destination `refs/fgos/remotes/<remote>/legacy`. Setup also replaces the old exact legacy line without changing user settings.

Setup installs them before any reader expects mirrors. Until they exist, `status` and doctor report the refspec as missing (section 21), not as empty history. After that, every plain `git fetch` keeps the mirrors current. Setup never writes a push refspec, because a configured `remote.<name>.push` changes what a person's bare `git push` sends. Fetching into a mirror namespace means that a fetch can never overwrite the own ref; V-REF-01 confirmed that a fetch created no own ref.

`fgos events sync [--remote <name>] [--no-push]`, under `event-seal`:

1. Seal every pending segment of every stream.
2. Fetch the refspec.
3. Reconcile the own ref with its mirror:
   - If the own ref descends from the mirror, push.
   - If the mirror descends from the own ref (the own ref was restored from elsewhere), fast-forward the own ref by compare-and-swap.
   - If they diverged, write a commit of kind `merge` (section 10) whose parents are the own tip and the mirror tip, with the tree `seal.json {v: 1, kind: "merge", machineId, parents}` only. Compare-and-swap the own ref to it, then push.

   Never force-push. Every compare-and-swap here follows the failure and retry rule of section 10 step 2.3. The coverage walk reads both sides of a merge through the visited set (section 11).
4. `git push <remote> refs/fgos/events/<own>:refs/fgos/events/<own>` (and `refs/fgos/legacy` once). Sync pushes only the own ref, never a mirror or another machine's ref. A push the remote rejects as non-fast-forward (V-REF-01: exit 1) converges on the next sync by fetching, writing the two-parent merge of step 3, and pushing normally. It never converges by force.
5. Record the result (time, tips, error) for `status`; tell registered consumers that mirror tips changed.

Settled with the phase 05 review (2026-10-18):

- **Reconciliation is authenticated, never inferred from the graph.** Before the compare-and-swap of step 3, sync durably records the exact verified prior own tip and the computed candidate (merge or fast-forward target) as authorized; only that pair is accepted as the store's own later. A merge commit on the own ref that no such authorization names is refused (`store-ref-tampered`), even when its shape is valid. The authorization survives failures before and after the CAS, so a crash after the CAS recovers and publishes.
- **Each mirror is verified on its own.** A foreign mirror that is rewound, forged or otherwise fails verification keeps its last authenticated tip and position and is recorded as a typed warning in the sync status; own publication continues. A failure of the mirror of the own machine id refuses the sync.
- **The reader verifies each mirror on its own too (2026-10-25, owner-approved edge rule).** A peer's mirror that the read cannot use (an invalid machine name, a symbolic ref, a header that names another machine or scope, a blob over the reader's cap, a forged own-origin claim, any other verification failure) is left out of the answer and named in the read result's `skippedMirrors` (`refName`, `machine`, `code`, `detail`); it is never dropped silently. A peer's mirror that rewound or vanished keeps the tip the caller's cursor or the checkpoint already authenticated, so the events it vouched for stay in the answer, the cursor keeps that baseline for the next read, and the mirror is named with `store-mirror-rewound`. When the reader must walk that baseline (no certified checkpoint covers it) and its objects are gone from the clone (for example after `git gc`), the walk fails: the mirror is named a second time with that error and its events leave the answer. The machine's own history stays fail-closed: a failure on any event ref outside `refs/fgos/remotes/`, or on the mirror of the reading machine's id (named in the read request), refuses the read, even in a fresh clone with no own ref yet, because its first sync seals onto that history. `fgos events status` carries the same `skippedMirrors`, and the `store-incidents` doctor row warns, counting each one and each mirror warning the last sync kept (run `fgos events status` to name them). A clone with no open root yet (`fgos/events` in the Git common directory, made by the first write or `fgos setup` (retired in 12f8a187a)) reads as empty history; a write there refuses with `store-lock-dir-invalid`, naming the directory and `fgos setup`.
- **Certified sync positions.** Sync persists each mirror's authenticated position next to its tip and uses it as a certified stop, so a steady sync walks only new commits; a status file written before positions existed is verified in full once.
- **One tracked-fence authority per clone.** The tracked legacy fence is read at the HEAD of the trusted main checkout of the clone, so every linked worktree of one clone shares it, whatever commit the worktree is on. Every fence mismatch, in read and in sync, reports `store-legacy-mismatch`.

Triggers: the explicit verb; and the opportunistic check of section 16 when the last successful push is older than `store.sync.intervalSec` (default 300; 0 means explicit only). Network calls never run inside the Work gate.

Update, 2026-10-25: the opportunistic publish of a command's end trigger no longer runs in the command's own process. The end trigger decides that a push is due from the maintenance facts, starts one detached `fgos events sync --opportunistic` child through the same door as the seal child (`src/native/spawn-detached-fgos.mjs` at d0b341ec86, which starts the host binary; the verb is native, section 26 last entry) and exits; the command's result never waits on the network or on the seal lock a sync holds. Publication of a command's events therefore lags by at most the child's runtime: a few seconds on a healthy remote and up to about 120 s on a slow one (the longest network call), as before but off the reader's path. No event is at risk in that window, because events are durable and readable locally before any sync. The child tries the seal lock first, before it reads the config beyond the store's layout, the diagnostic facts or any ledger entry, and answers `{ busy: true }` and exits when another process holds it; once it holds the lock it writes its attempt time to `sync.json` before any network work, so commands that end while it runs see the push as attempted and start no second child. Update, 2026-12-13: the end trigger also probes the seal lock before it starts the child (`maintain` answers no sync due while another process holds `event-seal`), so no child starts while a publisher runs, and a burst of children started before the first one holds the lock leaves exactly one past the lock, the others exiting in milliseconds (last dated entry); runs no start or end trigger, returns no status, and answers a failed attempt it has recorded itself (`sync.json`, shown by `fgos events status` and counted by `store-incidents`) as `{ error }`. A dispatched worker never starts it, and a child that cannot be started is the trigger's error.

Offline: append, seal and read work fully; fetch and push fail, the failure is recorded, `status` shows "unpublished since", the next trigger retries; Work is never blocked by the network. A clone with no remote keeps everything local.

Two clones on one machine share a machine id by default (one `stateRoot`), so both write `refs/fgos/events/<id>` in their own repositories with different store ids. The first push wins; the second sync finds a diverged mirror and writes a merge commit, so both chains converge on the remote with nothing lost and no shared sequence (store ids differ). Doctor warns `store-machine-ref-shared` when the mirror of the own id carries another store id, and names the fix: `git config fgos.machineId <other-id>` in one of the clones.

Joining and leaving. A new machine needs no registration: setup mints its machine id and installs the wildcard refspec, the first fetch brings every existing machine ref and `refs/fgos/legacy`, the consumer rebuilds its view from them, and the machine's own ref appears on the remote at its first sync, where the other machines' wildcard fetch picks it up. A machine that leaves is not removed: its ref stays on the remote as history and every view keeps folding it, so nothing it published is lost and nothing breaks. Events it acknowledged but never pushed exist only on that machine; before retiring a machine run `fgos events sync` until `status` shows nothing unpublished. A reinstalled machine mints a new id unless `fgos.machineId` is set to the old one; either is safe, because store ids keep the sequence spaces apart. There is no retire or delete verb: deleting a machine ref would remove published truth, and the cost of a stale ref is one more tip in each walk.

Garbage collection: V-REF-01 kept refs and objects that only `refs/fgos/*` reached through `git gc`, `git gc --prune=now`, `git repack -ad` and `git pack-refs --all`. `git worktree add`, `stash`, `clean -fdx` and `checkout` left those refs unchanged. Objects that no ref reaches, such as those of an interrupted seal, are ordinary garbage.

A forge may hide custom refs in its UI; reading them goes through `fgos events export` or `git log -p <ref>`. V-REF-01 tested the behavior of `refs/fgos/*` under push, fetch, packed refs, gc and prune, fresh clones and divergence against a local bare repository used as the remote (section 23.1 item 2), which needed no external push and no owner authorization. Whether the owner's own forge accepts and serves `refs/fgos/*` stays an acceptance gate on the owner's real remote (section 23.2 item 5); a local bare repository cannot answer it.

2026-10-19 landing review: Mirror readers remove exactly one `<remote>/` segment below `refs/fgos/remotes/` and accept only exact `legacy` or the `events/`, `branch-events/`, `local-events/` stream prefixes. A suffix such as `legacy/events/<machine>` is ignored, never reinterpreted as an event tip. All `refs/fgos/legacy?*` names (nonempty suffix after `legacy`) are reserved and must never be created: the optional-source Git wildcard necessarily fetches those names too. the `git-repository-config` doctor row reports their mirrors for manual inspection and source/mirror cleanup.

**Over the link (2026-12-27).** Clones also exchange the events of the ledgers that travel over the `events` channel of `message-bus`, without waiting for git. After a write is answered, and outside every lock, the events go into the outbox; a failure changes nothing for the writer. The receiver checks and writes events and folded state in one transaction, then answers with the numbers it holds on disk, and hands on what it holds to any clone that asks, so a clone reaches one the writer cannot. Nothing remembers a message: when a link comes up, and at each pulse of the bus, the two stores compare numbers and hashes and ask for what is missing, so loss, repetition and reordering cost only time. An event larger than one item travels in pieces and is written whole. A clone counts as reachable only for two minutes after numbers were last exchanged with its store, never because a link is up. While the way back holds a clone it takes nothing in and says so. Delay is measured on the sending machine, from the write to the confirmation. The rules are `fgos_store_core::sync`; their transport is `packages/store/rust/open/src/sync`.

## 15. Views, cursors and verbs

A view is a cache owned by its consumer (Work's `.fgos/cache/state.json` was the one such view until harden 5m deleted the Node Work store; no consumer keeps one now), never tracked, never truth, rebuildable from zero. A consumer may choose another engine, SQLite included, without touching this spec; that engine's concurrency is the consumer's concern.

The cursor is the cache key, and it records coverage, not a position in a global order (section 12). It holds:

- per stream, the highest emitted `seq`, never past a deferred event;
- the coverage map and the certified commits of section 11;
- the tips of the mirror and legacy refs.

A consumer that reads with its cursor gets one of two answers:

- **Fold incrementally.** This applies to new events of the store's own streams in the proven case of section 12: no mirror or legacy tip changed, no deferred event was released, and every new event's `seen` covers the cursor. The new events come after everything already folded.
- **`rebuildRequired`.** This applies in every other case: a mirror or legacy tip changed, a deferred event became ready, or a new own event was decided on another view. Outside the Work gate, the consumer replays the suffix from the first position where the new sequence differs from the folded one, or refolds from zero, because such events can sort before folded ones.

Keying by tips bounds what is new. It does not make a walk cheap: a range walk `A..B` still traverses the reachable part it needs. In V-REF-01, on a DAG of 100,011 commits, the full `rev-list` took 224 ms and the range walk took 190 ms for 90,011 commits. Pruning at certified commits (section 11) limits a catch-up walk to what was added since the last complete walk, and a rebuild walks everything. Snapshot and compaction of the ref chain stay the follow-up for when a rebuild exceeds the budget (section 22).

**Checkpoint (2026-10-23).** A consumer may name a checkpoint file for its outside-gate reads (Work's `.fgos/cache/event-history.json`, beside its view, until harden 5m). It is a cache like the view: never tracked, never truth, rebuildable from zero, and nothing depends on it for correctness. It holds the cursor of the last complete read that deferred nothing, and the ordered events that cursor covers, so a process that starts with no retained history continues from it instead of walking the whole ref DAG: it reads the sealed commits added since, plus the header of the certified commit they sit on (section 11).

A read accepts the file only when all of these hold; otherwise it ignores the file, walks from zero and replaces it, and reports why:

- it parses, has the current version, belongs to this store id, and answers the same streams and order flag as the request;
- it holds no deferred event, its certified commits are exactly the commits of the refs it verified, and its coverage equals the highest `seq` of its own events per stream;
- every ref it verified still exists, and the walk from that ref's current tip meets the certified commit as a parent (the ref descends from it; a rewound, replaced or foreign history never does);
- every event of this clone's own origin it holds is published (at or below the receipt) or still in the local files, so a lost local file is never papered over;
- the mirror checks of section 14 pass, and the order, hash and contiguity checks of the read itself find nothing wrong: any error found while continuing from the file repeats the read from zero, so the answer is the one a read without a file gives.

The file is written when the read certified commits that the history it started from did not, never for a read with a deferred event, and never fails the read when it cannot be written. Writers replace the file atomically through the durable-file helper, so concurrent processes leave the old file or a new one; an older file is still valid, because acceptance depends on the refs and never on which writer was last. What it does not do: it does not authenticate the file against a local writer, with the same trust the view cache and the local segments have. Legacy history is not part of it (it is read from its pinned commit on every read).

The usual verbs (`fgos list` (retired before 468c61e7a6), `show`, `ready` and the others) read the consumer's view after one `read(cursor)` catch-up. Commands:

| Verb | Does |
|---|---|
| `fgos events sync [--opportunistic]` | Section 14; `--opportunistic` is the detached publish child's mode (try the seal lock, no status) |
| `fgos events status [--json]` | (a pure read: the oldest-age reading takes no `event-append` lock and creates no file, so it and `events export` answer on a read-only mount while a writer appends) Store id, machine id, every ref and tip, per stream unsealed count and oldest unsealed age, closed segments pending, last receipt, last fetch and push with result, own ref ahead/behind its mirror, a missing fetch refspec, orphan branch streams, deferred events and their missing predecessors (section 12), the guarantee level of the open root. Also the writers declared lost, `linkDelay` (count, p50 and p95 of what other machines' events took over the link) and `switchConditions` (active clones with their steady link hours, and whether the conditions for `store.splitLedgers` and for moving a ledger off git hold) |
| `fgos events declare-lost <clone-id> --from <n> --reason <text>` | States that a clone's numbers from `n` on will never arrive: what waits for them is applied and published, and an original that turns up later is still taken. Only the owner's terminal and the supervisor |
| `fgos events seal --stream <s> [--history <file>]` | Certify the open events of one stream now, waiting at most 5 s for the seal lock (busy after that: exits 0); `--history` names the consumer's history checkpoint under `.fgos/cache` that the seal extends. The detached child of a CLI Work command runs it (section 16) |
| `fgos events export (--stream <s> \| --since <cursor>) --out <dir>` | Canonical-order JSONL; refused without a bound. The legacy file layout with a parity report is the add-on's export (section 18) |

## 16. Seal cadence and loss budget

Agent default, accepted by the owner on 2026-10-17 15:13 (M3), configurable by `store.seal.intervalSec` (default 300):

| Trigger | Action | Who |
|---|---|---|
| A `sealOnWrite` type was appended (Work: status move, answer, decision, approval, land result) by a CLI command | mark the seal pending; after the gate is released and the command's answer is printed, start one short detached `fgos events seal --stream <s>` child (the same CLI entry, `src/native/spawn-detached-fgos.mjs` at d0b341ec86) and exit without waiting; the child waits for the seal lock (bounded, 5 s) and certifies every open event of the stream, then exits | the CLI process (hand-off) and its seal child |
| A `sealOnWrite` type was appended by the runner (`runOnce`, hence `--once` and `--watch`) | mark the seal pending; seal once when a dispatched wave settles, when `runOnce` returns, and at the latest `store.seal.coalesceSec` (default 30) after the first pending event | the runner process, which declares itself long-lived through `processSealCoalescer.scope` (`src/store/seal-coalescing.mjs`, removed after d0b341ec86 with the Node runner) |
| The oldest unsealed event is older than the interval | seal every stream | the opportunistic check at the start and end of every fgOS command that opens the store, and in the poll loop of the long-lived runner process (the only long-lived seal-on-poll loop) |
| Clean writer exit | seal every stream | session end (session deregistration) and shutdown of gateway and runner |
| A crashed process left an uncommitted batch or closed segments | repair and seal | the next fgOS command on the clone, through the same triggers |

Clarification, 2026-10-22: the long-lived gateway has no seal loop and seals on stop. Its Work writes go through `fgos` CLI invocations, and each of those seals in its own end-of-command trigger. No daemon and no timer exist only for sealing. When no fgOS process runs, unsealed events wait until the next command; that window is not bounded by wall clock and the contract says so. Sealing runs only git plumbing on refs, so the council's objection to sealing on every lifecycle event (one work-tree commit and `index.lock` each) does not apply.

Update, 2026-10-23 17:57 (owner decision, supersedes M3 for long-running processes only): the runner coalesces the seals of its own `sealOnWrite` appends as the table says. The CLI keeps sealing at once, and nothing else changes: append durability, `fsync`, crash repair and the clean-exit row stand. Appends are durable and readable before the seal, so a runner killed with a pending seal loses nothing beyond the rule that already covered a crash between an append and its seal: the events sit in the open batch and the next trigger certifies them: any later `sealOnWrite`, a clean writer exit, or a command's opportunistic seal once they are older than `store.seal.intervalSec`. The gateway has nothing to coalesce: its Work writes are `fgos` CLI invocations, each sealing in its own process. Children the runner spawns (settle, finalize) are CLI processes and seal once per command.

Update, 2026-10-24 (owner decision, option c, supersedes the 2026-10-23 sentence "The CLI keeps sealing at once" for CLI commands): a CLI command no longer waits for the seal. It appends and fsyncs its event as before, releases the gate, prints its answer, then hands the seal to a short detached child and exits. The child is not a daemon: no timer, no loop; it takes the seal lock with the bounded wait of the inline seal, seals everything open in the stream (its own event and any earlier unsealed one), writes the receipt and the history checkpoint like the inline seal, and exits. Nothing open: it returns at once. If the lock is still held after the wait the child exits 0, because the holder, or the next seal, covers the backlog. A burst of commands starts one child per command; they serialize on the seal lock and the later ones find nothing to do. The loss window of a sealed-at-once CLI event becomes seconds (the child's start plus its seal), like the runner's coalescing, and nothing else changes: append durability, `fsync`, crash repair, the clean-exit row and the runner's in-process coalescing stand. Why: a CLI `move` on ext4 spent about 26 git children and 63 `fsync` calls in its own seal, 944 ms against 225 ms on main (`plans/reports/phase-lead-261023-2250-work-cli-move-overhead.md`).

When no child runs, nothing is lost. A child that cannot be started (the spawn is refused, the host forbids a detached process) or that dies before it seals (killed, machine off) leaves the event durable in the open batch and readable, exactly the state a crash between an append and its seal always left: the next fgOS command's seal trigger, any later `sealOnWrite`, a clean writer exit, or the opportunistic seal once the event is older than `store.seal.intervalSec` certifies it, and doctor `store-incidents` warns about a tail that stays. A dispatched worker (`FGOS_DISPATCH_DEPTH` above 0, the fact the end trigger already uses) never hands off: its CLI commands seal inline as before, so no detached child leaves the attempt's process domain on any platform (proof: `test/store/background-seal.test.mjs` (deleted in c59e306753), dispatched worker). In a bwrap domain the sandbox also leaves the project store read-only, so a Work command there is refused before it appends (proof: `test/store/background-seal-confined.test.mjs`). A seal child that keeps failing (the lock never free, the spawn refused every time) shows up as a doctor `store-incidents` warning, and every failure of the seal child, of the publish child (before its sync could record its own attempt) or of an end trigger also leaves a record in the invocation-fault log (`store-child`, `store-end-trigger`), the one existing trace door for a failure with no caller to read it. The seal child runs no start or end trigger: no second seal sweep and no publish around it. A CLI command outside a dispatched worker runs only the end trigger, not a start trigger: it hands its seals to the child and the end trigger applies the same seal-if-due policy, so a start trigger would repeat that on the print path (a stale batch a crashed predecessor left is sealed by this end trigger or the child; proof: `test/store/triggers.test.mjs`). The runner process keeps its in-process coalescing and never hands off; the children it spawns (settle, finalize) are CLI commands and hand off like any other.

Doctor (`store-incidents`, a pointer to `fgos events status`): passes when nothing unsealed is older than twice the interval; warns above that and never fails. There is no event-count cap, because lifecycle events already seal at once. These thresholds are agent defaults that the owner accepted as spec v2 on 2026-10-17 15:13.

## 17. Node to Rust route and latency budget

**Route** (owner decision 2026-10-17 15:13; packaging amended by Git G0 owner decision Q1, 2026-10-17): the route is an N-API addon, loaded by the Node payload. It is the one combined N-API addon that links both `fgos-store` and `fgos-git` and exports both facades (`docs/platform/git/spec.md` section 4), so a Node process holds one in-process instance of each crate; a second, separate addon load of either crate in the same process fails closed. Seal and sync reach the Git Publication port through this same load. The combination changes packaging only, not the route rule below. The owner granted no exception to the exec guard of plan 4.3 P01, under which any `child_process` call inside a hot critical section throws `exec-under-hot-lock` (`plans/261016-1306-main-checkout-single-door-hot-lock/phase-01-hot-lock-core.md:19`). So `read` and `append` run inside the Work gate with no spawn. Session Identity follows the same rule (`docs/platform/identity/spec.md` section 5).

- The per-call host facade (`fgos internal store ...` per call, like `lock-fd`) is excluded, because it spawns inside the gate.
- A persistent pipe to a running host is not available, because no host runs on the plain CLI path and no daemon is dedicated to Store.
- Seal, sync, export and status run outside the gate and may still spawn, for example git plumbing as a subprocess.
- Rust consumers link the crate and pay no route.

The route has a cost: the combined native addon for every supported platform and Node ABI, carried in the npm package and the legacy-node payload, plus build, activation and doctor checks (section 21; section 23.2 item 9).

**Baseline.** V-SPAWN-01 measured today's path end to end, from CLI spawn to exit, on 2026-10-17 (experiment-261017-1431-event-store-v-spawn-01.md; Intel i7-13700, `/tmp` on tmpfs, git 2.53.0, Node 24.22.0, 40 samples per row):

| Mutation | p95 at 1 session | p95 at 10 | p95 at 20 |
|---|---:|---:|---:|
| claim (`take`) | 2,174 ms | 19,521 ms | 37,430 ms |
| move (`--expect`) | 125 ms | 290 ms | 480 ms |
| settle (`return`) | 776 ms | 873 ms | 1,556 ms |

V-SPAWN-01 ran on tmpfs, where `fsync` costs nothing, so every number must be remeasured on ext4. Move at one session already takes 125 ms end to end (Node startup and host resolution). No Store route can therefore meet 50 ms on an end-to-end metric, and the budget below is split in two (M1).

One traced `take` made 983 process clones. A later trace attributed them to process fan-out outside the store: `readClaims` called `readClaim` for each open claim, and each call resolved the main checkout again with its own `git rev-parse` spawn, about four times per `take`. Commit a4b1278ae fixed this on main: a `take` at 64 open claims went from 269 processes to 21, and from 1.75 s to 0.26 s. The remaining claim-path cost is the wait on `main-checkout.lock`. The claim path takes that lock only for `checkpointMainFgos`, so the wait belongs to 4.3-S P04 (section 20).

**Budget** (M1). The numbers are proposed defaults, not measurements.

| Part | Measures | Target |
|---|---|---|
| (a) Store increment inside the Work gate | the store's share of the gate: in-gate read (section 11), append with recovery and `fsync`, fold of the new events | p95 at most 50 ms at 20 concurrent sessions on ext4; 0 process spawns inside the gate; no exhaustion at 20 sessions by 200 mutations in 60 s |
| (b) End to end | CLI p95 of claim, move and settle | not worse than the V-SPAWN-01 baseline, rerun on ext4 on a main commit that contains a4b1278ae, before the Store cutover; the tmpfs table above is history, not the baseline of record |

No daemon is dedicated to Store.

**Not Store acceptance.** The claim-path fan-out and the `main-checkout` wait form a separate item, tied to 4.3-S P04 and recorded on the program board. No Store criterion depends on that item, and no report may present the Store cutover as improving claim latency on its own.

## 18. Migration and rollback

Today's tracked truth: `.fgos/events.jsonl` (frozen baseline) and 90 shards `.fgos/events/<writer>-<openTs>.jsonl`; also tracked and stale: `.fgos/state.json` (last changed `55eb7fab6`, 2026-09-18; code reads `.fgos/cache/state.json`) and `.fgos/events.jsonl.backup-tsk-1lv-4-dedup-fix-20260817`, `.fgos/events.jsonl.backup-tsk-n4i-1-20260730T015253Z` (`git ls-files .fgos`).

Stop-everything cutover, one change, on all three machines and every workspace (holder-lock section 12 pattern):

1. Stop every fgOS writer on every machine: a procedure the operator carries out on all three machines, not something one scan can see. `fgos events migrate` runs the quiesce scan only for the workspace it migrates; it finds that workspace's writers (cwd in its root or a listed worktree, or a typed `--dir`/`--worktree`/`--cwd`/`-C` root) and is blind to every other machine and to processes of other workspaces on this one, which do not block it. A launcher that serves the workspace from another directory (`fgos-gateway`, a run supervisor) is not found either: its children run inside the workspace and are found while they run, and one started after the scan meets write admission and the fence, but the operator stops such launchers as part of this step. Each machine commits and pushes its tracked event changes to main (they still merge by `merge=union`).
2. On one machine, pull main. Record the pre-cutover Work view (view and `revision`; the `snapshot` anchor is excluded because the cursor replaces it).
3. Import once: one commit on `refs/fgos/legacy` whose tree holds the tracked files byte for byte under their current names (`events.jsonl`, `events/<name>.jsonl`), and `seal.json {kind: "legacy", fromCommit, treeOfFgosEvents}`. Keeping names keeps the legacy order `(ts, file, seq)` of `src/state/replay.mjs:876-880` (deleted in c59e306753) identical.
4. Rebuild the Work view through the new reader and compare with step 2 byte for byte. Any difference stops the cutover.
5. In the same commit on main: delete the tracked event files, `state.json` and both backups; delete the `merge=union` line (`.gitattributes:15`); delete the code of section 19. Push main and `refs/fgos/legacy`.
6. On the other machines: pull main, run setup (refspec, machine id), fetch, rebuild, compare the view.
7. Doctor green on every workspace; resume writers. Old binaries are fenced by activation (plain `fgos` runs the activated release) and by `store-legacy-layout`, which fails if `.fgos/events/` or a tracked event file reappears.

A legacy event file a machine wrote but never committed (an untracked shard left in `.fgos/events/` at its cutover) is not in `refs/fgos/legacy`. The cutover parks it unchanged, and `fgos events import-legacy --file <shard>` replays it later through the ordinary Work write door, in one transaction. The replay keeps each event's type, payload and original time. A line already in the imported history, and a `work.add` of an item that already exists, is skipped and named. A receipt `<shard>.imported.json` beside the file records the result and refuses a second import of that file. `--check` reports without writing. The verb leaves with the import path at the fence release.

Rollback is not "point the facade back": an old release reads files in `(ts, file, seq)` order and cannot read refs, and v4 events written after the cutover sort differently under that rule. Rollback is `fgos events export --format legacy-layout`: it writes the legacy files byte for byte from `refs/fgos/legacy`, writes v4 events as one file per stream with legacy field names (batch commit markers are dropped), runs a port of the legacy fold (`src/state/replay.mjs:870-889` (deleted in c59e306753)) on the result, and reports every entity whose view differs from the v4 view. A person decides with that report; then writers stop, the files are committed, and the previous release is activated. Before step 5 is pushed, rollback is reverting the commit; a later migrate owns replacement of the resulting unfenced stale import under event-seal, using CAS from the observed OID. For a local-only stale import, no manual ref deletion is required. Before any local ref write, migration checks local and mirror legacy refs under the same event-seal guard. A disagreeing mirror, or a local import also observed on a mirror, refuses with `StoreLegacyMismatch`: pull the fenced main. If main has no fence because cutover was reverted after the ref was pushed, the remote legacy ref needs an owner decision. `--check` reports the same disagreement. For rollback files, copy Work `events.jsonl` and `events/` into `.fgos/`, remove the tracked `.fgos/events` fence first, and map `porting/<original tracked path>` back to `<original tracked path>`. When one historical porting log exists, new porting lines append to that exact exported log; with none, restore `porting/events.jsonl` directly. Review the parity report before committing the restored layout and activating the previous release.

## 19. What this removes

Each item is deleted in the cutover change (section 18), with every consumer moved (One Door, L10):

| Mechanism | Code | Why it goes |
|---|---|---|
| Tracked event files and per-writer shard naming | `src/state/store.mjs:157-176` (deleted in c59e306753) (`resolveWriterLogPath`) | Events live in open logs and refs |
| `merge=union` for events | `.gitattributes:15` | No event file is merged |
| Truncation guard, its sidecar and its fallback `git commit` (a second git caller beside the main door) | `src/state/events-jsonl-truncation-guard.mjs` (deleted in 9f23f7438) (520 lines, commit at `:502`); doctor `events-jsonl-not-truncated` (`src/setup/registrations.mjs:2034-2102`) | Nothing tracked is appended; the seal verifies hashes and contiguity |
| File compaction and its verifier | `src/state/events-compaction.mjs` (deleted in 9f23f7438) (263 lines, no production caller); doctor `events-compaction-verified` (`registrations.mjs:2104-2197`) | It moves tracked files; ref-chain compaction is a later item |
| Event-shard handling in `fgos-write-rejected` restore and self-heal | `src/runner/merge.mjs:683-1077` (deleted in 4b667b497c) (event parts only), sweep at `:1362` | Branches never carry event files |
| `events.lock` as a file lock | Already replaced on main by the `state` hot mutex (`lockOfLog`, `src/state/events.mjs:102` (deleted in 53523a917); wave S of plan 4.3) | Its read-check-append role is the `state` gate (section 13); what goes at cutover is its byte role on event files, which moves to `event-append` |
| File discovery, `(ts, file, seq)` ordering for new events and the T4 fast path | `src/state/replay.mjs:838-912` (deleted in c59e306753) (`discoverEventFilePaths`, `readAllEventsFromDir`) and the fast path `:913-998` | The store reader and cursor replace them; the legacy order survives only as the legacy rule |
| Direct readers of `.fgos/events` | `src/setup/registrations.mjs:2064` (deleted after bebe5a70f5), `:2121`, `:6275`; `scripts/regenerate-observe-fixtures.mjs:100`; `packages/work-state/rust/src/work_source.rs:470-491` | They read through the crate or the facade |
| Tracked stale view and backups | `.fgos/state.json`, two `events.jsonl.backup-*` | Views are never tracked; backups are not truth |
| Event duty of the `.fgos` checkpoint adapter | plan 4.3 P03 `checkpointMainFgos` | No event file needs a checkpoint; the adapter stays null for events |

Not removed here: stripping `.fgos` from worktrees and the general `fgos-write-rejected` guard. Other tracked `.fgos` files (config, distribution, docs index) still exist, and `.fgos/project.json` (the Identity component's project id, tracked on purpose so every clone reads the same id; it passes the strip rules unchanged and is never an event file); an inventory of their consumers decides as a separate item (council: P1, synthesizer, critic). `getMainFgosDir` (`src/state/runtime-coordination.mjs:14` (deleted in c59e306753)) stays for cache, claims and locks; it is no longer on the event path.

## 20. Relations to other work

**Plan 4.3-S.** The draft's re-cut "around claims only" is withdrawn (C1). The 4.3 lane re-cut its state part on 2026-10-17 18:50 as wave S from main ([plan 4.3](../../../plans/261016-1306-main-checkout-single-door-hot-lock/plan.md), block "CẮT LẠI 18:50"): P01 (`hot-lock.mjs`, `withStateTx`, `state` hot-mutex) stays as written and is the Work gate; P02 (claims into `state`, callers onto `withStateTx`) stays, and inside the transaction appends go to the Store facade at the cutover, through a route that respects the P01 exec guard (section 17); P04 lands whole in one commit, the capacity check inside `state` together with narrowing `main-checkout` to the checkpoint. The Store cutover later only removes the checkpoint call from the claim path, since no event file needs a checkpoint. `withStateTx` does not depend on where events are stored, so wave S lands before the Store cutover and unblocks 6.2 P09.

**Git component** (`docs/platform/git/spec.md`). It owns git operations. Its Publication port (Git spec section 4: write objects, compare-and-swap a ref, read and walk a chain, fetch, push) is the port of section 3; Store is the only production writer of event refs and calls it, with no protocol change. Node reaches both crates through the one combined addon of section 17. Order (Git spec section 12): Publication ships before replacement Land, and the legacy cutover of section 18 lands before, or in the same release as, the release that exposes replacement Land. "Seal before land" and `store.promote` plug into land as consumer policy. The catalogue entries this spec retires are whole mechanism families, not a percentage (the 43/182 figure was rejected by the first packet): tracked event files dirtying checkouts (G-092, G-093, G-120, part of G-029), merges of append-only logs (G-089, G-121, G-170), truncation detection (G-210, G-211, half of G-184), event checkpoints and their cadence (G-118, G-212, G-213), and file compaction (G-090, G-214). Experiment 1 classified the first three families with the files still in the tree; the last two die only because sealed events leave the tree. The exact list is checked in the acceptance review against catalogue freeze 234. Lessons tied to other tracked `.fgos` files (G-054, G-069, G-086, G-088, the rest of G-166) remain.

**Observe and `fgos-work-state`.** They read events through the crate (`work_source.rs:470-480` today reads files). Observe's own stores become `local` streams in a later change.

**Porting store.** Retired (e12649b6f1): porting state left the platform for the distill skill ([distillery spec](../distillery/spec.md)), so no porting consumer or gate remains; the one-time takeover of events in the `project:porting` stream ended on 2026-12-25 with that script (decision history).

## 21. Setup, doctor and configuration

Migration selects its attempt id inside `import_legacy` under event-seal and returns it with the pin as execution metadata; the tracked fence keeps only `legacyRefOid`, `sealDigest` and `fromCommit`. The quiesce gate excludes another running `fgos events migrate` process; the seal is released before ScopedCommit, and Git's known-id refusal remains the final arbiter. A settled committed attempt whose HEAD was subsequently reset by hand retains its id and fails closed into Git recovery; it is not silently retried. This checkout predates Git 05's `Outcome::CommitRejected` variant, so attempt selection decodes the existing serialized outcome tag until integration permits a direct enum match.

Routine consumers use the fixed root `.fgos/`. A porting log is no longer a legacy root (2026-12-25): the legacy import carries only the Work files and no read returns porting events. A legacy commit sealed while porting was live still holds `porting/<dir>/events.jsonl`; the seal is immutable, so its verification accepts those files and still recomputes the seal over them. Any other top directory is refused as an unsafe entry.

The section is `store`. It was `eventStore`, which releases still in use read, so each config file is folded on its own before the layers merge (a key the file sets under `store` wins), the config write door changes both while a file holds the old key, and `fgos doctor --fix` copies what only the old key holds and keeps it (row `config-old-store-section`). `packages/config/rust/src/old_section.rs` is the one place that knows the old key.

Config defaults merged by `fgos setup` (retired in 12f8a187a) (added only when missing, global then project):

| Key | Default |
|---|---|
| `store.seal.intervalSec` | 300 |
| `store.seal.coalesceSec` | 30 (runner only: longest a `sealOnWrite` seal may stay pending; at least 1) |
| `store.sync.intervalSec` | 300 (0 = explicit sync only) |
| `store.remote` | `origin` |

`store.remote` has the setup config-merge registration `store`, defaulting to `origin`; explicit project/global selection keeps precedence. With another configured remote, doctor/setup also migrate any obsolete exact legacy mapping on `origin` through RepositoryConfig's existing journaled `ensure_fetch_mapping` door.

Repository-local git config, never tracked: the fetch refspecs of section 14 (`+refs/fgos/events/*:refs/fgos/remotes/<remote>/events/*` and the legacy one), and the optional `fgos.machineId`.

Setup fix: `store-lock-dirs` (create `<eventOpenRoot>/locks` with mode 0700, on Windows with a protected access list that names only the owner, SYSTEM and Administrators). The machine id is minted by the Identity component (setup fix `identity-machine-id`, N-API `sessionIdentity.mintMachineId`) and the fetch refspecs are installed by the Git component (setup fix `git-publication-refspecs`, through RepositoryConfig; never a push refspec); Store has no fix for either. `events migrate` calls the same two doors when the id or the mappings are missing.

Doctor checks, registered in `src/setup/registrations.mjs` (deleted after bebe5a70f5) (four rows; the Git mappings and the addon exports are judged by two Git rows, listed under the table):

| Check | Fails when |
|---|---|
| `store-open-root` | root does not resolve, not a git repository, or guarantee `none`; prints the guarantee level |
| `store-machine-id` | missing or malformed; warns `store-machine-ref-shared` (section 14) |
| `store-incidents` | read-only pointer with counts of what `fgos events status` reports from the same snapshot (unsealed events older than twice the section 16 interval; orphan branch streams, a branch stream whose worktree is gone; integrity errors, mirrors the reader skipped and the warnings the last sync kept; unpublished events when the last push failed or is older than 24 h with a remote configured) and names that verb. Integrity errors, skipped mirrors and their sync warnings fail the row (a broken store does not heal on the normal path, and `events status` always exits 0, so doctor is the failing signal); the other counts, including the former failing age of 3600 s, only warn |
| `store-legacy-layout` | after cutover: tracked event files, `.fgos/events/`, tracked `state.json` or backups, or a `merge=union` line for events exist; `refs/fgos/legacy` missing or its tree differs from `seal.json.treeOfFgosEvents` |

Two Git rows carry what the retired `store-refspec` and `store-native-addon` rows judged, from the same Store facts the rows above read in one doctor run: `git-repository-config` fails when the remote has no fetch mapping, a positive push refspec whose source can match `refs/fgos/`, a positive fetch refspec matching `refs/fgos/local-events` or `refs/fgos/branch-events` (negative exclusions are safe), no Git mapping provenance (`store-refspec-missing`), or a remote URL that differs from the pinned one (`store-remote-changed`); `git-component-compatible` fails when the combined N-API addon of section 17 lacks the Store facade exports, next to its contract versions and Git floor (the one ABI row of Git spec section 4).

Clarification, 2026-10-22: only the automatic triggers are gated by the dispatched-worker rule. A dispatched worker may run `fgos events sync` explicitly, because that is a request; the end-of-command push and the Land candidate release never run in one. A shared config file that exists but does not parse never lends its defaults to a publish decision: the `events` verbs and doctor refuse with `store-config`, and the write path and the triggers use a config that never pushes (`sync.intervalSec` 0), so a trigger still seals.

`CHANGELOG.md` gets an `[Unreleased]` entry for the verbs, the config keys, the refspec setup and the removal of tracked event files.

## 22. Support matrix and known limits

- Linux, macOS and Windows. Writes and triggers run on all three; on macOS durability is `File::sync_all` (`F_FULLFSYNC`), the file identity is `<volume-uuid>:<st_ino>`, and the seal crash matrix runs there in `store-macos.yml`. On Windows the file identity is `<volume-serial>:<file-id>`, a stream directory name writes the scope separator `:` as `+` (a file name cannot hold a colon), and durability is `FlushFileBuffers` on the file (`File::sync_all`) plus an atomic replace-rename for `hwm.json` and `sealed.json`; the directory flush of the ordering rules (sections 9 and 10) is `FlushFileBuffers` on a directory handle, because NTFS has no directory `fsync` (see "The Store runs on Windows" in the decision record). The APFS and NTFS power-loss proofs (section 22 item 10) are unmeasured: a CI runner cannot cut power. Other platforms refuse with `store-unsupported-platform` (backlog `p-zsy3fmbcpd`). Network filesystems are refused (`store-unsupported-filesystem`).
- One user; lock directories are mode 0700 (on Windows: an access list with no write entry for Everyone, Users, Authenticated Users or the other broad accounts, set protected by `prepare_directories`); multi-user permissions are out of scope.
- Unsealed events are lost with the disk or the clone; the window is the seal cadence while fgOS runs, unbounded while nothing runs.
- Cross-machine success is provisional against concurrent events of other stores (section 12); the owner accepted this, and there is no online coordinator.
- An event whose causal predecessor has not been fetched yet is deferred, not folded, and no cursor advances past it (section 12).
- Store promises no global prefix across different event sets: a late concurrent event can sort before folded events, and the consumer then replays the affected suffix or rebuilds (sections 12, 15).
- A fresh clone receives no `refs/fgos/*` until setup installs the fetch refspec (section 14).
- SIGKILL tests do not prove power-loss safety; the guarantee rests on `fsync` semantics of the filesystem, reported by doctor.
- A branch rename is not followed by the branch stream key.
- Deleting a machine ref on the remote removes it from other clones at their next pruning fetch; the history then lives only on that machine.
- A secret that reached a pushed event cannot be erased. There is no tombstone protocol, and the store refuses a rewritten history: a rewound peer mirror keeps its earlier tip and is named `store-mirror-rewound` (section 14), and a rewound own ref refuses. The remedy is to treat the secret as leaked: revoke or rotate it at its issuer, and stop writing it into Work text. Events are not masked at append today (decision of 2026-10-25; backlog `p-nykfevjxqf`): worker secrets reach workers only through the environment, and `executor.dispatch` records the configured command unexpanded, so the exposure is text a person types into an item, note or reason.
- The chain grows with history, and a range walk does not make that free. In V-REF-01, on a DAG of 100,011 commits, a full `rev-list` took 224 ms and a range `A..B` took 190 ms for 90,011 commits (section 15). Ref-chain snapshot and compaction are a later item, opened when a full rebuild exceeds the budget V-SPAWN-01 fixes for reads. Owner threshold (2026-10-17): open that item when a full rebuild exceeds 2 s on the slowest of the owner's machines.

## 23. Proof gates

These gates, not the text of this spec, confirm or reopen the design. The owner engages no outside experts (decision of 2026-10-17 15:13). Two expertise gaps are handled as agent tasks in 23.1, and the other four stay as gates in 23.2: filesystem crash consistency (item 10), multi-clone reconciliation (item 4), IPC and lock-convoy profiling (item 8), and native addon distribution (item 9).

### 23.1 Before the owner signs section 26 (agent tasks): done

Both tasks ran on 2026-10-17 in run `wf-run-1792224866445-9a03a834`. Their findings are folded into this text (see "Changes after the pre-signature proofs"). Neither one proves the corrections that this fold made. Those corrections are covered by section 23.2.

1. **Model check of reader versus seal (V-C3-MODEL): done.** Report: experiment-261017-1527-event-store-model-check-reader-seal.md.

   Planned scope: a model of `active`, `closed` and the ref, with at least two readers, two seal attempts and one appender, including a `merge` commit of a shared machine id, a promote commit, the coverage walk of section 11 with an origin the reader has never seen, and the in-gate bound of section 11. It had to show that no acked event is lost, that none is counted twice, that every walk terminates, and that coverage never covers an event that was not read.

   Results:
   - The protocol model had 23,990 states and 73,781 edges, and the crash micro-model had 29 states covering 22 phase and crash-kind pairs. Neither lost an acked event, and the reader counted no `h` twice.
   - The Kahn sort of section 12 gave one result in all 36,864 runs: 64 DAGs, times 24 timestamp permutations, times 24 insertion orders.
   - A full walk with a visited set terminated and visited exactly the ancestors on 960 walks, never above V + E pops.
   - The sharing model of two clones on one machine id converged (23 states, one terminal state).

   Against the pre-amendment text it found six counterexamples, each folded in here:
   - C1: `seq` reuse after a rotation crash (section 9 step 4).
   - C2: partial batch exposure (section 9).
   - C3: a cyclic comparator, already replaced by M2 and confirmed (section 12).
   - C4: the coverage stop missing an unknown origin under a merge (section 11).
   - C5: a missing causal predecessor (section 12).
   - C6: an unstable global prefix (sections 12, 15).

   Not proven:
   - The model is finite: two writers with one single-event batch each, one sealer, one reader rather than two, DAGs of four nodes, and distinct timestamps. "Not found" is no proof for larger instances.
   - It is an abstraction in Python BFS, not the planned TLA+ or Alloy model, and not the Rust crate. It reads `active` as a snapshot of complete lines.
   - It assumes `fsync`, durable directory `fsync` of both rename directories, and an atomic, durable CAS.
   - It does not model byte-level corruption, a malicious rewind, git gc bugs, or unbounded network behavior. It does not model the in-gate bound or the placement of promoted events.
   - It checked spec v2 before M1-M4. Neither the amended text nor this fold's corrections were model checked: batch framing, high-water-mark recovery, certified pruning, deferral that holds the cursor, and the incremental condition.
2. **Local git experiment on `refs/fgos/*` (V-REF-01): done.** Report: experiment-261017-1527-event-store-git-ref-mechanics.md.

   Planned scope: a local bare repository as the remote, with no external push and no owner authorization. It covered CAS `update-ref` including a stale old value; CAS and reads after `git pack-refs`; `git gc --prune=now` in the clone and in the bare repository; fetch through the refspec of section 14 into the mirror namespace; a fresh clone; divergence of a shared machine id and its `merge` commit; and the coverage walk over the resulting DAG with its commit count.

   Results:
   - A plumbing seal (`hash-object`, `mktree`, `commit-tree`, `update-ref`) took 9 ms with `.git/index.lock` present. It left `HEAD` and the index unchanged and the work tree dirty, and it ran no hook.
   - Of eight concurrent CAS calls, one won. The seven losers exited non-zero and succeeded after rereading the tip.
   - Refs and objects that only `refs/fgos/*` reached survived `gc`, `gc --prune=now`, `repack -ad` and `pack-refs --all`.
   - A fresh clone had no custom ref, and the default refspec covers only `refs/heads/*`. The explicit refspec fetched into `refs/fgos/remotes/origin/events/*` and created no own ref.
   - A non-fast-forward push was rejected with exit 1. A two-parent merge commit then pushed without force.
   - `rev-list` over 100,011 commits took 27 ms for 10k, 224 ms in full and 190 ms for the range of 90,011.
   - `worktree add`, `stash`, `clean -fdx` and `checkout` left the refs unchanged.

   Not proven:
   - Only a local bare remote was used. Forge acceptance stays section 23.2 item 5 on the owner's real remote.
   - The timings are one wall-clock run on one machine, not a performance threshold.
   - The DAG was built with `fast-import` and timed with `git rev-list`. The section 11 walk with certified pruning did not run, and the number of commits it visits was not counted.
   - The merge commit reused a seal tree, not the `merge` tree that holds only `seal.json`, so the crate's reading of merges and the event contiguity across two divergent sides are unverified.
   - CAS ran only before `pack-refs`, not on a packed ref.
   - `gc` did not run in the bare repository, and no check showed that the objects of an interrupted seal are pruned.

### 23.2 Before acceptance of the implementation

1. **Kill matrix** on the real crate with real holder-lock locks: SIGKILL during append write, after `fsync`, during rotation, between the rotation rename and `hwm.json`, after object write, after `update-ref`, after receipt, after delete. No acked event lost, none doubled, no `seq` assigned twice, recovery automatic on the next trigger.
2. **Reader versus seal stress test:** at least 10,000 real interleavings on the real crate, including `merge` and promote commits, conforming to the model of 23.1 item 1. It must include the regression vectors of the model check:
   - a crash between the rotation rename and `hwm.json` followed by a new append (C1);
   - every byte prefix of a multi-event batch, with no prefix ever folded (C2);
   - an unknown origin under a merge below a covered seal, with a cursor whose coverage came from open logs or a rebuilt receipt (C4).
3. **C1 (V-AUTH-01):** two processes in two worktrees race `moveWork` with the same `expectedStatus`, and two items race the last worker slot: exactly one success each; `settleClaim` behaves as today.
4. **C2 and multi-clone reconciliation (V-SEQ-01).** The test covers:
   - clock rollback, equal timestamps, `seq` across seal and restart, and delayed foreign events;
   - the sort of section 12 gives one sequence for every permutation of its input;
   - a deferred event, whose predecessor sits on a ref not yet fetched, is not folded, no cursor advances past it, and it is emitted once its predecessor arrives (C5);
   - a late concurrent event that sorts before folded events triggers a suffix replay or rebuild, and the result equals a full rebuild (C6);
   - full rebuild and incremental fold give the same view;
   - a rebuild racing gated appends is installed only when current, and stops with `store-rebuild-busy` after the bounded attempts (N1);
   - a cross-machine concurrent CAS yields the same recorded conflict on all three machines.
5. **Three machines:** three clones push, fetch, go through an offline period, diverge and merge on a shared machine id, and distribute the legacy ref, first against a local bare repository. The last step runs against the owner's real remote and confirms that it accepts and serves `refs/fgos/*`. Pushing there needs the owner's authorization at that time.
6. **Legacy parity:** the import reproduces the pre-cutover Work view byte for byte; fixtures with equal `ts`, missing `src` or `h`, mixed v3 and v4.
7. **Rollback:** legacy-layout export plus legacy-fold parity report on a fixture with v4 events.
8. **Latency and IPC (V-SPAWN-01 on ext4):** the N-API route meets parts (a) and (b) of the section 17 budget. `strace` over the gate window confirms 0 spawns inside the gate. Lock-convoy behavior is profiled at 15 and 20 sessions.
9. **Native addon distribution:** the addon loads on every supported platform and for every Node ABI the payload supports, in both the npm package and the legacy-node payload. Activation refuses a payload without it, and `git-component-compatible` checks the addon's Store facade exports.
10. **Filesystem crash consistency:** a power-loss simulation on ext4 (for example `dm-flakey` or a hard VM reset) loses no acked event. Doctor reports the guarantee level per filesystem. APFS, NTFS and WSL2 stay unsupported claims until they are measured.
11. **V-DOOR-01:** `rg` finds no git invocation for `refs/fgos/*` outside the publication driver and no `git commit` of event files anywhere. The architecture scanner follows ref arguments through assignments, aliases and forwarding calls; generic `update-ref`/`push`/`fetch` sites must prove their refs cannot name `refs/fgos/*`, or fail. Git-basename binaries, shells and launchers are sinks; unresolved Git argv fails closed. A glob operand is accepted only with a proven non-event source namespace. The named exemption class **E3 legacy baseline on fixture repos** applies only where the census proves each repository path belongs to a fresh temporary fixture created by that benchmark, and enumerates each exempt site. The general one-door gate for branch refs belongs to Git phase 07 (V-GATE), after cutover; it is not a prerequisite of V-DOOR-01.
12. **Topologies:** plain repository, linked worktree on another filesystem, `--separate-git-dir`, bare with worktree, submodule; non-git refusal; git version floor.
13. **Setup and doctor** vectors for every check and fix; full `npm test` and cargo tests green.

**Status on main (2026-12-03).** Each item's owning evidence, and what is still open:

| # | Evidence on main | Open |
|---|---|---|
| 1 | `packages/store/rust/sqlite/tests/kill.rs`, `packages/store/rust/open/tests/transfer.rs`; store gate report (2026-10-20) | no |
| 2 | `packages/store/rust/sqlite/tests/eight_writers.rs`, the torn-batch cases of `packages/store/rust/git/src/open_log.rs` | no |
| 3 | `test/store/v-auth-01.test.mjs` (deleted in c59e306753) | no |
| 4 | the order cases of `packages/store/rust/core/tests/all.rs`; `test/store/work-gate.test.mjs` (deleted in c59e306753), `test/store/work-conflicts.test.mjs` | no |
| 5 | `packages/store/rust/git/tests/place.rs`, `packages/store/rust/open/tests/transfer.rs`; local bare remote only | open, waiting on p-ban7xykmtf: the owner's real forge probe (a probe script, since removed) has not been run |
| 6 | none | open: p-bjxsvxtrhk, the legacy importer and its parity check were removed in b6927cce91, so this item cannot run as written |
| 7 | none | open: p-bjxsvxtrhk, the rollback export was removed in b6927cce91, so this item cannot run as written |
| 8 | `scripts/store/v-spawn-bench.mjs` host run 2026-10-20 (p95 43.5 ms at 20 sessions, 0 spawns), `test/store/no-spawn-in-gate.test.mjs` for part (a); `node scripts/store/v-spawn-bench.mjs --cli-append` stages a release from the measured tree into a private state root, activates it with `fgctl init`, then appends through the `fgos` CLI at 1, 10 and 20 sessions and compares each p95 with the section 17 baseline | open: p-4cwsrjwf5f; part (b) measured by the `--cli-append` host run of 2026-12-04 (main 17a347fef9, ext4, 40 samples per row, 0 errors; p95 ms at 1/10/20 sessions: claim 365.7/810.6/1479.0, move 339.3/693.1/1187.5, settle 440.7/1374.8/2575.8); move misses the section 17 baseline at 1, 10 and 20 sessions and settle at 10 and 20; report `plans/261203-1922-tiers-0-3-late-rows/reports/phase-07-event-store-gate-measurements.md` |
| 9 | `test/distribution/native-addon.test.mjs`, `packages/distribution/rust/tests/native_addon.rs` (retired; last at `bebe5a70f5`); activation refuses a linux-x64 payload without `components.nativeAddon` | open, waiting on p-ychq22hffn (needs a windows-x64 host): no windows-x64 addon build result exists |
| 10 | `plans/reports/verification-261021-1202-git-e1-and-event-store-power-loss.md`: PASS 20/20 on ext4 (a script of the old store, since removed); doctor prints the filesystem guarantee level (`apps/fgos/src/wiring/doctor/store.rs`) | open, waiting on p-ychq22hffn (needs macOS, Windows and WSL2 hosts): APFS, NTFS and WSL2 stay unmeasured |
| 11 | `test/store/door.test.mjs`, `door-fixtures.test.mjs` | no |
| 12 | `packages/store/rust/open/tests/topologies.rs`; `--separate-git-dir` and absorbed submodules refused by decision (decision 2026-10-20) | no |
| 13 | doctor rows and their registrations: `apps/fgos/src/wiring/doctor/store.rs`, `packages/distribution/contracts/doctor-registry.v1.json`, `test/setup/registrations.test.mjs` (deleted after bebe5a70f5) | open until the tier-3 plan's phase 11 gate runs full `npm test` and `cargo test --workspace` on the merged tree (criterion 12) |

## 24. Evidence and its limits

Experiment 2 proved, on Linux with a Node prototype and an `O_EXCL` pid lock, that sealing immutable content-addressed files into tracked paths merges with zero conflicts (6/6, 7/7), that recovery from 100 SIGKILLs over five boundaries works when the open shard stays the recovery source until after the commit, and that append and seal of one writer must be serialized (20/20 under one lock). It did not test reader versus seal, two sealers, real holder-lock, ENOSPC, power loss, Rust, or refs. The ref-based publication of this spec is new: it inherits the ordering idea (never remove before the next location is durable) and nothing else, and must be proven by section 23.

Experiment 1 showed the common dir resolves on every topology listed in section 8 and that relocating open shards passed 1224 of 1250 focused tests with 4 failures that pin the old layout; it was not a full suite. The ref-chain figures from council panelist 2 (26.5 ms per event spawn-bound, 0.16 s for a 35,000-event replay, plain clones do not carry `refs/fgos/*`) come from a scratch repository with synthetic payloads and are not acceptance evidence.

V-SPAWN-01 measured today's CLI end to end on tmpfs. It measured no Store route, and it says nothing about `fsync` cost on ext4. Its claim tail was later traced to process fan-out in `readClaims` and to the `main-checkout` wait, both outside the store. Commit a4b1278ae removed the fan-out. The 570 ms convoy figure for a per-call host facade is red-team round 2's estimate, not a measurement; the route it applied to is now excluded.

The two pre-signature proofs (section 23.1) are evidence about a finite Python model of the pre-amendment text and about git on a local bare repository, with the limits listed there. They say nothing about the Rust crate or about a forge, and they do not cover the corrections that this text made after them.

## 25. Out of scope

SQLite WAL and multi-process SQLite semantics: the view is a consumer cache, so whichever engine a consumer picks is that consumer's concern. Red-team round 2 proposed adding this expertise, and it does not apply to the store. This stays a dissent (see "Unresolved dissent"). It becomes required when a consumer folds into SQLite inside the Work gate. Also out: a dedicated scheduler or daemon, platforms other than Linux, macOS and Windows, network filesystems, multi-user permissions, hard deletion, ref-chain compaction, removing the `.fgos` strip, and an online cross-machine coordinator.

Outside expertise: the owner engages none (decision of 2026-10-17 15:13). The six gaps the councils named are covered as follows:

| Gap | Covered by |
|---|---|
| Formal model checking of the reader-versus-seal protocol | 23.1 item 1, agent task, before the signature (done) |
| Git internals: ref transactions, packed refs, gc and prune of custom namespaces, commit-DAG traversal | 23.1 item 2, agent task, before the signature (done) |
| Filesystem crash consistency and `fsync` across ext4, APFS, NTFS and WSL2 | 23.2 item 10 |
| Multi-clone reconciliation for event reducers | 23.2 item 4 |
| IPC profiling and lock-convoy dynamics under 15 to 20 sessions | 23.2 item 8 |
| N-API distribution across platforms and Node ABIs | 23.2 item 9 |

## 26. Decision record

### D-ADR0055 — Event truth is sealed changesets as git objects on per-machine refs

[valid_from:: 2026-10-17T10:13:47.517Z] [amends:: L3]

**D-ADR0055 (signed by the owner 2026-10-17, decision log seq 65) — Event truth is sealed changesets as git objects on per-machine refs.** An event is acknowledged when it is `fsync`ed in the store's open log outside the work tree, and becomes git truth when sealed, by compare-and-swap, into a commit on `refs/fgos/events/<machine-id>`; machines share by pushing the own ref and fetching the others; every view is a rebuildable cache. Supersedes L3 clause 1 ("truth = changeset JSONL committed in git, appended in the same transaction as the mutation") and clause 4 ("every write through one CLI door, single writer") of D-ID `ae461c8b`, and the data layout of D-ADR0003 (tracked `events.jsonl`, gitignored `state.json`). L3 clauses 2 and 3 (database is a view, graph store is a second-level view) stand. Review threshold: a recorded cross-machine conflict that a person had to resolve by hand more than once a month, or any acknowledged event lost while fgOS was running.

## Changes from the draft

1. Publication moved from tracked `.fgos/events/<sha256>.jsonl` files committed through the main door to commits on `refs/fgos/events/<machine-id>` by plumbing and compare-and-swap (owner Q1). No `main-checkout` lock, no main door, no index, no work tree.
2. O1-O7 labels removed; owner decisions of 2026-10-17 cited as such; the spec's own decisions listed separately (section 2).
3. C1: the read-check-append serialization is identified in code and kept as the Work gate (`state`, rank 60, `withStateTx`); "per-writer lock, writers never contend" and "re-cut around claims only" withdrawn (sections 13, 20).
4. C2: order by per-stream `seq` and a `seen` vector; `ts` is only the last tie-break for concurrent events; cross-machine success declared provisional with recorded conflicts (section 12).
5. C3: one open log per stream with rotation, seal without truncation, deletion only after a verified receipt, and a reader that reads active, then closed, then the ref (section 11). Torn tails repaired automatically by the next append; crashed seals recovered by the next command, not by `doctor --fix`.
6. Locks: `event-seal` rank 58 (cannot run under `state`), `event-append` rank 70 (may run under `state`); no rank-50 lock anywhere in publication (section 4).
7. Machine id, store id and branch key defined; two clones sharing a machine id converge by a merge commit, never by force-push (sections 5, 14).
8. Sharing across three machines: fetch refspec into a mirror namespace written by setup and checked by doctor; explicit push of the own ref; no push refspec; offline behavior (section 14).
9. Incremental cache keyed by own-stream cursors and mirror tips; verbs `fgos events sync|status|export`; `fgos rebuild` (retired in c59e306753) kept as the one rebuild door (section 15).
10. Storage location: git common dir only; both overrides of the draft removed; non-git directories refused (section 8).
11. IPC route left open pending V-SPAWN-01, with the budget stated, and a new constraint found: plan 4.3 P01's exec guard forbids a spawn inside the Work gate (section 17).
12. Migration imports legacy truth once into `refs/fgos/legacy` with original file names, then deletes the tracked files in one change; rollback corrected to an export with a legacy-fold parity report (section 18).
13. Deletion list extended with file compaction, direct readers and the porting store's separate path; `.fgos` strip kept pending inventory (sections 19, 20).
14. Experiment 2 described as what it was (section 24); SQLite WAL listed as out of scope with the reason (section 25).
15. Decision placeholder rewritten to supersede L3 clauses 1 and 4 and D-ADR0003 (bố cục dữ liệu events.jsonl tracked) explicitly (section 26).

## Changes in the amendment after the reopen council (2026-10-17)

1. **M1, latency budget split (section 17).** Part (a) is the Store increment inside the Work gate: p95 at most 50 ms at 20 sessions on ext4, with 0 spawns. Part (b) is end-to-end CLI p95, not worse than a V-SPAWN-01 baseline rerun on ext4 on a commit that contains a4b1278ae. Claim fan-out and the `main-checkout` wait are a separate item, not Store acceptance. The section records the a4b1278ae fix (64 open claims: 269 to 21 processes, 1.75 s to 0.26 s) and that V-SPAWN-01 ran on tmpfs.
2. **M2, order algorithm (section 12).** The pairwise comparator is replaced by a deterministic topological sort of the causal graph that emits, among ready events, the smallest (`ts`, `origin`, `stream`, `seq`). Placement rules for legacy events, promoted blocks and dedupe come before the sort. Causal closure with deferred events and a proof that incremental fold equals the sort were added. `ts` gets a fixed-width UTC form (section 6).
3. **M3, authority of the seal cadence (sections 2, 16).** The cadence and the doctor thresholds moved from owner decisions to agent defaults that the owner accepted.
4. **M4, ref as a commit DAG (sections 8, 10, 11, 13, 14).** This adds the commit kinds, including a `merge` tree of `seal.json` only, and the chain invariant per (`origin`, `stream`). It adds a coverage walk with a visited set, a stop at covered seals and an explicit termination argument; unknown origins are discovered, not skipped. `sealed.json` now carries `cover`. No DAG walk, git call or spawn runs inside the Work gate; `catch-up-required` sends the consumer back outside the gate.
5. **Owner decisions of 2026-10-17 15:13 recorded (sections 2, 12, 16, 17, 22, 25).** They cover: no outside experts, the N-API route with no exec-guard exception (host facade excluded), provisional cross-machine success, and the loss cap as in v2.
6. **Proof gates split (section 23).** Two agent tasks run before the signature: the model check and V-REF-01 against a local bare repository. The four remaining expertise gaps are mapped to acceptance gates. A native addon gate and a filesystem crash gate were added.
7. **Doctor check `store-native-addon` added (section 21)**, because the N-API addon is a new infrastructure dependency.
8. **Readiness wording (header, section 2).** Once signed, the spec is the contract for starting implementation under the section 23 gates. It does not claim the design is proven.

## Changes after the pre-signature proofs (2026-10-17)

The model check ran against spec v2 before the amendment above. Each counterexample was checked against the amended text and fixed only where that text did not already fix it.

1. **C1, `seq` reuse after a crash between the rotation rename and `hwm.json`: not fixed before, fixed now (sections 8, 9, 10).**
   - Before assigning a `seq`, append recovers the high-water mark under `event-append`, from the durable receipt `sealed.json`, every closed segment, `hwm.json` and the committed part of `active`, with no git call. A conflict refuses the append with `store-seq-recovery-conflict`, and the next seal rebuilds a lost receipt.
   - `sealed.json` is now written durably before any delete.
   - Rotation fsyncs both directories.
   - Two crash-table rows were added.
2. **C2, partial batch exposure: not fixed before, fixed now (sections 6, 8, 9, 10, 11).**
   - A batch is closed by a canonical `batch-commit` marker in the same `write`, made durable by the ack `fsync`.
   - Readers fold only batches that a marker closes, and recovery drops everything after the last valid marker.
   - Framing was chosen over dropping the all-or-nothing promise, because a Work batch is one settlement unit.
3. **C3, cyclic comparator: fixed by M2, confirmed (section 12).** One sentence was added: a cycle is the corruption `store-order-cycle` and is never broken by dropping an edge.
4. **C4, coverage stop with an unknown origin under a merge: partly fixed before, fixed now (sections 10, 11).** The walk prunes only at certified commits, which a complete walk processed with all their ancestors, and otherwise walks to the roots. Coverage selects lines to fold and never prunes. The chain invariant no longer justifies pruning. The walk stays outside the Work gate.
5. **C5, missing causal predecessor: partly fixed before, fixed now (sections 11, 12, 15).** Dependents are held. The missing predecessor is reported. No coverage or cursor advances past a deferred event. A walk that leaves deferred events certifies nothing. A deferred event is incomplete data, not corruption.
6. **C6, late concurrent event sorting earlier: partly fixed before, fixed now (sections 12, 13, 15, 22).**
   - "Incremental fold equals the sort" is restricted to own-stream appends under the gate, folded into the view they were decided on, with no foreign or deferred event added, and the reader checks the condition.
   - The cursor is coverage, not an offset, and no global prefix is promised between different event sets.
   - Consumers replay the affected suffix or rebuild.
7. **V-REF-01 (sections 10, 14, 15, 21, 22).**
   - A failed CAS returns non-zero, and the caller rereads the tip before each retry.
   - A default clone or fetch carries only `refs/heads/*`, and setup installs `+refs/fgos/events/*:refs/fgos/remotes/<remote>/events/*` before readers expect mirrors.
   - Sync pushes only the own ref, and a non-fast-forward push converges by a two-parent merge, never by force.
   - Refs and objects reachable only from `refs/fgos/*` survive `gc`, `gc --prune=now`, `repack -ad` and `pack-refs`.
   - Forge acceptance stays an acceptance gate on the owner's real remote.
   - A range walk still traverses the needed reachable part (224 ms in full, 190 ms for the range), so snapshot and compaction stay the follow-up.
   - The mirror namespace is now `refs/fgos/remotes/<remote>/...`, the one that was tested.
8. **Proof gates (sections 23, 24, 25).** Section 23.1 is marked done, with links, results and what each proof did not prove: a finite model, a Python abstraction of the pre-amendment text, and a local remote only. Section 23.2 items 1, 2 and 4 gained the regression vectors for C1, C2, C4, C5 and C6.
9. **Header, introduction, open item 1 and a factual note on the last dissent** were updated to say that the proofs ran.

## Open for the owner

Nothing in this spec is open for the owner. Signed on 2026-10-17 as D-ADR0055 (nhật ký sự kiện là changeset niêm phong trên ref mỗi máy), with these confirmations: machine id owned by Store until a machine-identity component exists; non-git directories refused (to be reopened when a real non-git project needs fgOS); the porting store writes its own `project`-scope stream, never Work's; `store.sync.intervalSec` 300 with opportunistic push; compaction opened when a full rebuild exceeds 2 s on the slowest machine. Earlier answers (15:13): cross-machine provisional success accepted, Node-to-Rust route N-API with no exec-guard exception, loss budget and seal cadence as written, no outside experts. The re-cut of 4.3-S and the claim-path item belong to the program board.

## Unresolved dissent

These positions came from the reopen council and are still not settled by evidence. They are recorded so that they are not lost.

- **Git component as a precondition.** The critic of council 2 holds that publication should wait for the Git component. This spec puts a crate-internal driver behind a port and moves it later (section 20).
- **Lock grain.** Panelist 3 proposes an entity-level mutex. This spec keeps one project Work gate per clone. V-SPAWN-01 cannot tell the two apart, because its tail is the `main-checkout` wait, not `state`.
- **SQLite expertise.** Both red-team rounds want multi-process SQLite WAL expertise in the core review. This spec keeps it out of scope because Work's view is `state.json` (section 15), and it becomes required when a consumer folds into SQLite inside the Work gate (section 25).
- **Design impact of the commit DAG.** Red-team revisit round 1 sees a shift to a distributed DAG that hides major protocol complexity. This spec treats it as a bounded definition (section 11) on a chain that promote commits had already made a DAG. The model check of 23.1 item 1 settles the question. Note added after the proofs: the model check has run. It found the full walk with a visited set finite and complete, and it found the coverage stop unsafe (C4), which section 11 now replaces with pruning at certified commits. Whether the DAG hides further complexity stays open until section 23.2 item 2 runs on the corrected rules.

## Changes after the corrected model check (2026-10-17)

The model check was run again on the corrected rules (report). All six earlier counterexamples are gone within its bounds. It found one progress gap and one ambiguity, both fixed here:

1. **N1, rebuild-install livelock (section 13, 23.2).** Under sustained writes a rebuild computed outside the gate can be rejected forever. Retries are now bounded by `eventStore.rebuild.maxAttempts` (agent default 5; the key retired with the rebuild verb) and end in `store-rebuild-busy` with the current cache kept valid.
2. **Certification of a new seal (section 10 step 2.4).** The receipt keeps `lastSeq` apart from emitted coverage, and `<new>` is certified only when it and its ancestors are fully emitted with nothing deferred, matching sections 11 and 12.

## Changes with the Git G0 signature (2026-10-18)

Amended 2026-10-18 with the Git G0 signature: publication port moves to Git, combined addon (Git G0 Q1); no protocol change.

1. **Publication port (header, sections 3, 4, 20).** The port for `refs/fgos/*` is the Git component's Publication port (`docs/platform/git/spec.md` section 4), not a driver inside the crate. Store stays the only production writer of event refs and calls that port; it keeps every decision of sections 10 and 14.
2. **Combined addon (header, sections 17, 21).** The Node route is the one combined N-API addon that links `fgos-store` and `fgos-git` (Git G0 owner decision Q1, 2026-10-17). There is still no exception to the exec guard and no per-call host facade; `store-native-addon` checks the combined addon.
3. **Unchanged.** No protocol step, lock row, lock rank or decision of D-ADR0055 (nhật ký sự kiện là changeset niêm phong trên ref mỗi máy) changes. The dissent "Git component as a precondition" is answered in placement only: publication runs through the Git port, and the Store cutover follows the order of Git spec section 12.

## Changes with the phase 05 review (2026-10-18)

Amended 2026-10-18 with the phase 05 sharing and sync review; no lock row, rank or decision of D-ADR0055 (nhật ký sự kiện là changeset niêm phong trên ref mỗi máy) changes.

1. **Section 14.** Authenticated reconciliation (exact prior and candidate authorized before the CAS), per-mirror verification (foreign failure is a typed warning, own-id failure refuses), certified sync positions, and the clone-wide tracked-fence authority resolved through the trusted main checkout.
2. **Git.** The no-op fetch-mapping setup records the effect-free `configApproved` outcome (Git spec section 10 rule 4c).


## Phase 06 facade review corrections (phase 07 handoff)

Prepared stores are opened only from opaque `resolveStore` authority. Append
uses the bound machine identity; no raw-directory constructor or caller machine
parameter remains. `prepareStore(cwd, { trustedMain, stateRoot, loaderOptions })`
requires an explicit trusted main checkout. Git phase 02 now authenticates main-checkout discovery from a linked worktree
or a checkout subdirectory. Phase 07 verb/setup adapters pass the discovered
trusted main into preparation; direct callers still supply it explicitly.
Separate-git-dir remains unsupported. Missing trust
is `store-trusted-main-required`; Git operation failures retain their JSON
`code` in the Node error. Error codes in ordinary native messages are recognized
only at the start of `code: detail`.

Preparation caches for the process lifetime by cwd, trusted main, state root and
loader options. The loader validates the descriptor before cache reuse. Entries
are not invalidated when a repository is removed; callers must end the process
before replacing a repository at the same path. Consumer cache paths, contract
paths and ids must each be unique.

The shared exec rule lives in the holder-lock crate (`hot_record.rs`, `holderLock.hotExecRefusal`);
the Node adapter that counted `hotLockDepth` and patched `child_process` (`src/holder-lock/hot-guard.mjs`, last at `b9912669c`)
was retired with the Node holder-lock facade, as was `src/state/hot-lock.mjs` (deleted in c59e306753). The strace gate proof covers ordinary append/readInGate and recovery of a lost
high-water mark plus a torn active tail. Holder reclaim additionally relies on
the Rust structural no-port boundary and existing crate regression tests.


## Phase 07 dormant implementation contracts

Phase 07 provided callable use cases and setup/doctor
bodies in `src/setup/store-{checks,fixes}.mjs`. The `fgos events sync|status|seal|export`
use cases moved to the host (`apps/fgos/src/wiring/events.rs`, last dated entry of this spec); `src/verbs/events/` (deleted in c59e306753) keeps only the
`rebuild` use case and its context. CLI rows, routes, checks,
fixes and the rebuild verb switch remain phase 09's cutover. Its one existing
`store` config registration must use `STORE_DEFAULTS` from
`src/store/config.mjs` (at d0b341ec86; now `fgos-config`) as the whole shape, rather than registering another
row for the same key. The facade validates integers (seal ≥ 1, sync/rebuild ≥ 0)
and Git's publication remote-name alphabet; project config overrides global.

Export is implemented by `fgos_store::export::{export_jsonl,
export_legacy_layout}`; `export_jsonl` is called by the host's `events export` (`apps/fgos/src/wiring/events.rs`), `export_legacy_layout` is marshaled by the combined addon. Both use the verified
reader. The latter authenticates the publication-reader contract pin, validates every tree entry before
creating output, preserves original bytes, and emits v4 records with legacy
fields and without their incompatible v4 hashes. A nonempty pre-cutover legacy
history requires a pin for rollback export. Destinations are exclusively created;
existing files/directories/symlinks and symlink parents are refused. Files use the
shared durable-file no-overwrite installer. `--since` is a serialized store cursor;
it filters v4 records by coverage. Historical bytes remain intact (the porting
log remains an unchanged prefix), including with `--stream` or `--since`.

Rollback accepts only project scope; local and branch streams are refused even
when explicitly selected, and the default excludes them. Work v4 records go to
`events/v4-project.jsonl`; porting v4 records append to the sole historical porting log (or `porting/events.jsonl` when none exists)
after its unchanged historical prefix (inserting a separator LF when needed).
Tree entries emitted by `ls-tree -t` are accepted only as mode 040000 directories
on allowed paths; symlinks, gitlinks and unrelated trees remain forbidden.
Converted records carry `eventStoreId` (origin, stream, sequence), an ignored
legacy extension that preserves distinct identities without incompatible `h`.

Rust returns the frozen legacy Work order (baseline tag empty, shard tag basename)
and v4 Work order. Porting keeps its separate log discovery directory and reducer:
the adapter uses the production `listPorting` reader on the exported log and a
scratch log containing the v4 porting order. When exactly one historical porting log exists, new porting records append
to that log, including nested paths; with none they target `porting/events.jsonl`.
Multiple historical porting logs refuse rollback pending an owner decision.
The verb adapter applies Work's existing `foldEvents` and porting's existing
reducer separately, then writes `parity-report.json` with differences for each
changed keyed entity or array position. A partial rollback export is compared with the selected
stream's full v4 view, so intentional omissions can appear in that report.
Deferred events and missing predecessors are reported and never exported as
ready events. A write or reducer failure can leave a partial output directory:
never use an export without a successfully returned result and completed
`parity-report.json`; remove the failed destination and retry at a fresh path.
Import and readLegacyFromHead stay phase 08 work.

Status reports commit counts ahead/behind the own mirror, typed missing
predecessors `{origin, stream, seq}`, receipt/unsealed/closed-stream facts,
orphan branch streams, persisted integrity diagnostics and holder-lock's
filesystem guarantee. Mirror classification reuses the reader's exact namespace
parser. Sync records the actual fetch and push attempts separately in optional
`lastFetch`/`lastPush` fields of `sync.json`; old records remain readable, and a
`--no-push` sync never advances lastPush. Doctor reads these observations and
Git's existing floor, RepositoryConfig mapping, machine-id and pinned URL facts;
it does not repair the store. The host's doctor (`apps/fgos/src/wiring/doctor/store.rs`)
builds one setup context per doctor invocation and judges all Store rows from it;
its lazy status snapshot is shared only within that run, and a failed context is
remembered, not retried per row. Ahead/behind counts
share two paginated reachability walks (one per distinct tip) across both counts.
Git Inspect stops include the stop commits and do not exclude their ancestry,
so treating that port as `rev-list A ^B` would miscount shared history.
Export stream discovery uses the configured remote and skips status entirely
when `--stream` is explicit. Only warning-capable checks emit
`warning:`; sync passes when no unpublished events and no push error exist.

The machine id is minted by Identity's mint, which uses the atomic durable-file install-once door;
concurrent mints expose exactly one complete identity. The state root is
canonicalized so symlinked ancestors are supported; the machine-id leaf remains
protected by the atomic installer. Git's `git-publication-refspecs` doctor fix (`apps/fgos/src/wiring/doctor/git.rs`) owns the fetch
mappings, through Git's journaled `ensure_fetch_mapping`, and never writes push
mappings. The fix records a missing or incomplete approval again and never approves a remote URL that differs from
the recorded one; a person decides that, because the fix runs unattended and an approval there would send event
history to whatever address the Git config names. Doctor additionally refuses fetch wildcards that
could include local/branch event namespaces. Lock-directory setup refuses symlink
ancestors and ensures mode 0700.

The rebuild verb and its callable store part were deleted in harden 5m with the Node Work store, the only
consumer that kept a view. A component's stream contract only registers
its streams, and the program that opens a store hands the contracts in.

Evidence and reproduction commands:
`plans/reports/phase-lead-261019-0929-es-p07-verbs-setup-doctor.md`.


## Phase 08 dormant migration contracts

`legacy_import::{inventory, read_legacy_from_head, import_legacy}` in the Rust
crate use Git Inspect and Publication. The combined addon exposes
`readLegacyFromHead({check}, heldRanks)`, `importLegacy({expectedHead}, heldRanks)`
and `legacyLayout(heldRanks)` through the existing facade. Migration remains
unregistered until phase 09. The approved plan's Q5(a) applies: the reviewed
code commit lands first, then migration uses Git 05 ScopedCommit for data.
There is no source-commit materialization route (A2/M9 is not required).

Inventory reads only the main checkout's HEAD tree, discovers one tracked
`**/porting/events.jsonl` and its tracked sibling view, and refuses multiple
porting directories. Work names lose only the `.fgos/` prefix in the import;
porting bytes live at `porting/<original tracked path>`. Work keeps the frozen
`(ts, file, seq)` sort and identity dedupe. The Node facade reparses authenticated raw legacy lines to preserve property
insertion order and the previous release's serialized view/revision. Historical
porting keeps its physical log order, including clock rollback, and is folded by the production porting
reader independently of Work. Rollback appends new porting lines to the sole
historical log, and measures parity from the exported restorable bytes.

`--check` computes the inventory, reader order, parity and commit plan without
writing objects or refs. It reports the computed legacy commit OID and whether
the observed ref will be created, reused or replaced as an unfenced stale import;
its setup repairs (the Identity mint, the lock directories and Git's fetch mappings) can create local identity/lock
state and Git mapping provenance. It refuses `store-migration-fence-ignored`
when the checkout's ignore rules exclude `.fgos/events`, since the cutover commit
could not track the fence. An untracked legacy file that is empty holds no history:
it counts as absent, the plan names it under `emptyLegacy`, and the real run
removes it before the commit. When the cutover commit fails, the error carries
Git's stderr as text. Publication validates the expected HEAD,
regular-file paths, event records and clean inputs again under `event-seal`.
It writes a deterministic parentless legacy commit and CASes an absent ref;
an identical existing commit is reused. Without a tracked fence, a stale direct
legacy ref is replaced by CAS from its observed OID under event-seal. Symbolic
refs refuse. Reuse invokes Git publication recovery to release retained WAL pins. The canonical
legacy seal retains the existing header contract; `treeOfFgosEvents` identifies
the complete imported data tree **without** `seal.json`. Doctor compares every
path, mode and object id of that tree with the legacy commit sans seal.

The dormant `migrateUseCase` requires the real holder-lock quiesce result to be
clean, runs the three existing setup-fix bodies, and compares production Work
and porting folds in a temporary directory. An explicit baseline is checked;
a previous cache is checked only when its snapshot equals the tracked input
anchor. Parity failures carry entity differences. Before deleting anything,
non-check migration authenticates the published import data tree against the
tree computed from HEAD, requires every listed local/mirror legacy ref to equal
the computed commit, and compares Publication identity with the dry-run plan.
Unfenced consumer reads always use HEAD bytes. Inventory pages use the Git
maximum of 100,000 entries; routine admission/read lists only `.fgos/` and the
existing consumer porting roots (plus paths discovered in a prior import),
without whole-project listings. Migration and layout diagnosis retain broad
porting discovery. Git 05 is called via `createGitScopedCommit`, `preflight`,
and `commit` with the documented exact deletion grant and seal digest; no Git
subprocess or replacement writer exists in the adapter.

Preparation records write admission before any hot gate: tracked legacy data
without a fence refuses `store-migration-required`; a pinned clone without
the matching legacy ref or configured publication-remote mapping refuses
`store-refspec-missing`. Prepared admission is valid for that process
lifetime: stop-everything migration requires ending old writer processes of the workspace, on every machine; the scan proves only this workspace on this machine.

A normal cutover failure restores tracked input bytes only for explicit Git
pre-attempt refusal codes or `commit-rejected` after Git's snapshot restoration,
and only while HEAD is unchanged. Every recovery-class or unknown code leaves
the worktree untouched and surfaces the operation id. Success requires
`committed` and a moved HEAD; `unchanged` is not a successful cutover.

Attempts use `store-cutover-<first 32 hex of fromCommit>-<attempt>` after
inspecting retained Git WAL outcomes. Only settled rejection/abandonment permits
the next attempt; unresolved attempts retain their id for Git recovery.
The trusted main root is checked before quiesce and setup repairs. Only exact
historical event attribute patterns lose `merge=union`; an otherwise empty
`.gitattributes` is deleted. Baseline-only cutover uses Git 05's validated fence
selection, just like a shard cutover.

Doctor passes when neither fence nor retired paths exist (including unborn
repositories), warns `store-migration-required: run fgos events migrate`
when retired paths exist without a fence, and fails on fence/ref/seal disagreement
or retired-layout coexistence with a fence. Missing legacy objects become a
layout problem; the shared fence validator checks sealDigest and fromCommit.
The check uses the configured Store remote.

The real-hook cutover and rejected-then-retried baseline-only proof self-enable
when Git 05 exports ScopedCommit. Unexpected quiesce refusal fails with the host
requirement; only the exact documented PID-namespace-unprovable refusal skips.
The coordinator's host gate requires zero skips. No migrated workspace may
resume writers before that gate passes. Export paths refuse Windows reserved
names, colon, trailing dot/space, and other Windows-invalid characters.


## Store-layer completion (2026-10-20, dormant)

The consumer registry remains empty. These store/facade operations do not wire
Work, porting or command lifecycle triggers.

- Append keeps the active-file, stream-directory and store-root durability barriers.
  The store root is synced on every append: an existing stream directory may
  have been created by a predecessor killed before its parent was synced. Recovery
  cleanup syncs the identity directory only after removing a temporary file.
  Repeated decoding reuses one thread-local verified frame only for exact bytes,
  origin, stream and strictness (at most 4 MiB of input); changed bytes always
  pass the full verifier. Reads still load the actual bytes.
- Inspect reuses Git's existing config cache and validates source stamps on each
  use. Authority and HEAD reuse is limited to the current read; ref/HEAD facts
  are never carried across commands.
- `store.maintenance(heldRanks)` returns local open-stream names and
  `oldestUnsealedAgeSec`, plus `lastPush` from the sync receipt. It uses no Git
  ref walk, worktree listing or legacy read, and runs outside hot gates. Full
  `status` remains the integrity/diagnostic operation. Future trigger consumers
  must use maintenance facts rather than full status. Age reads hold the append
  lock against recovery/truncation and rotation, open each file once and read only
  its first line, treating an incomplete first line as no age observation. The
  open handle retains the header snapshot across a concurrent sealing unlink;
  a file already removed by sealing is skipped. Later batch bytes are not parsed.
- `branchKey(branch, loaderOptions)` exposes the crate's single branch-key rule.
  `ownOrigin` is `null` when this clone has no local store identity yet (before
  its first append); otherwise it is the local origin string. Opportunistic seal
  and promotion are available on the facade;
  policy and lifecycle wiring remain consumer-owned.
- `read({cursor, folded, ...}, heldRanks)` forwards the supplied coverage and
  retained envelopes into the certified walk. A cursor without retained history
  cannot substitute for a lost view and still forces rebuild. Consumer cache reuse checks must
  compare only `cover`, `streams` and `deferred`, while refreshing certification
  and tip metadata from the returned cursor; these checks never replace the
  reader's fold/rebuild decision for changed foreign history.
- The pre-commit hook refuses staged added, renamed, copied and type-changed
  retired event paths using `--no-renames --diff-filter=ACRT`, **only when** the
  exact `.fgos/events` regular-file fence is in the index or HEAD. Without that
  fence, legacy shard/checkpoint commits keep their existing behavior. Enforced
  families are `.fgos/events.jsonl*` and `.fgos/events/`; unrelated prefixes are
  admitted, as is the exact fence path. Existing Work guards remain installed.

The store-increment benchmark uses the facade directly and its existing kernel
state gate, independently of a Work consumer. `--seed-items 1000` (the default)
seeds roughly 8 MB of payloads and seals them before measurement;
`--seed-history <jsonl>` instead copies explicit history records into benchmark
payloads without modifying the input. Every result records seed count, bytes and
source. Store-only numbers are not Work end-to-end acceptance. Ext4 latency,
power-loss qualification and the parked Work cutover remain separate gates.

2026-10-21: item 5's real-forge step (owner authorization Q3, given 2026-10-21) passed: `scripts/store/forge-probe.sh https://github.com/vantt/forgent` appended one event in a fresh repository, synced `refs/fgos/events/<probe-id>` to GitHub, and a second fresh repository fetched it without pushing and read the event (`verdict: PASS`, no push or fetch warnings); the probe ref was deleted afterwards. The probe uses fresh repositories with the forge as origin instead of clones, because a clone that still tracks legacy `.fgos/events` files is refused until the Work cutover's migration.

2026-10-21: item 10 (filesystem crash consistency) held on ext4: `scripts/store/power-loss.sh --runs 20` on the second machine, 20 dm-flakey power cuts with periodic seals, 1675 acknowledged events, none lost, doubled or out of sequence, every run `PASS`. The first runs failed (19/20, `seal.json missing`) because Git's `mktree` left seal trees unsynced; fixed in the Git Publication port before this result (verification report).

The dormant branch's repository door test is a regression census, not evidence
that cutover V-DOOR-01 is complete: it asserts the exact pre-cutover invocation
and retired-reader findings as a shrink-only declared list keyed by file, call
kind and target family, with counts for distinct sites. It pins neither hashes
nor line numbers. Reader debt includes exact sites in legacy owner files rather
than exempting those files. New findings fail; removed findings must be removed
from the list. The generic scanner still returns those findings; E3 remains its
only fixture exemption class. WORK/Git caller cutover must remove these findings
before claiming the whole-repository zero-legacy gate.


### Store read latency refinement (2026-10-20, dormant)

The retained cursor records `verifiedTips`, exact ref-name/OID bindings from a
complete, undeferred read. Every new read observes the actual refs through Git
Inspect. Only a matching binding at a certified tip, with the same query and
retained history, can avoid reloading that tip's header. New names, moved refs,
lost history and deferred reads still verify the DAG; mirror rewind checks remain.
Old cursors without bindings take the verification path. Legacy reads reuse only
the current command's authority, HEAD and legacy-ref observation when discovering
and reading the old consumer roots. No driver-side HEAD/ref snapshot is reused across commands; cursor bindings are
cache keys checked against freshly observed refs.

The Node facade attaches an opaque native envelope-validation proof to each
returned sequence using a weak association owned by that consumer view. It is
neither a hidden current-state cache nor durable truth. Each supplied envelope is
compared in full with this proof; an edited or unrecognized envelope undergoes
normal hash validation. A copied, serialized or lost view works through ordinary
verification. Every call still reads local bytes and observes current Git refs
and HEAD. The native boundary takes retained JSON in one transfer and returns only
the sequence suffix after an exactly equal retained prefix; the facade returns
the same complete public sequence and fold decision as before.

The existing verified active-frame cache compares actual marker-closed prefix
bytes and decoding authority on every read, verifies the entire new/speculative
tail and checks sequence continuity across the boundary. Rewritten prefixes use
the full verifier. Its existing 4 MiB bound remains. Append retains all three
steady-state fsyncs and every initialization/recovery durability barrier.

The store benchmark advances its own cursor with `readInGate`'s tail before
append and records `outsideReadMs` for every mutation and outside-read p50/p95
per session count. Its 60-second limit and 50 ms p95 budget are unchanged. Host
acceptance still requires all 1/10/15/20-session rows; sandbox diagnostics do not
establish that acceptance. Work remains unwired.

## Store proof gate clarifications (2026-10-20, dormant)

Dated clarifications with no protocol change, made with the store part of the section 23.2 gate (report):

- Section 5 names `project:<name>` consumer streams (in the plan, porting uses `project:porting`, Work keeps `project`). The crate already accepted them and seals them onto the machine's `events` ref with their own `seq` (`seal_publication.rs`, `project_consumer_streams_share_one_ref_without_false_move_or_sequence_reuse`).
- Section 10 step 2.3 now names Git's Publication port instead of `gix` or `git -c core.fsync=...`: Git fsyncs directories itself and treats `core.fsync` only as a backend input (Git spec section 10). The store's own barriers (step 1, step 2.4 and 2.5) are unchanged.
- Section 21: the Git floor is judged by Git's own row `git-component-compatible` (the old `store-git-version` row is gone; Git guarantees a supported verdict only when every required probe passed), and it points to Git's floor (`git-floor.v1.json` through `gitFloorVerdict`, 2.53.0 with four required probes today) instead of 2.31 and 2.36; section 8's "git 2.31 or newer" likewise. The check body already read Git's verdict.
- Section 8 records the measured topology result: `--separate-git-dir` and absorbed submodules are refused by Git's resolver (`trusted-main-gitfile-unsupported`), not resolved as experiment 1 suggested.
- Sections 15 and 19 cite current source lines; the `events.lock` row says its read-check-append role already moved to the `state` hot mutex.

## Work cutover clarifications (2026-10-22)

Dated clarifications with no protocol change, made with the Work triggers and the Land policy:

- Section 21 (the lifecycle triggers of sections 14 and 16): the opportunistic sync runs at the end of a command that opens the store, after its result is written, and only when the process is not a dispatched worker (`FGOS_DISPATCH_DEPTH` is 0). Plan decision D13 said "sessions of the main checkout's own user"; it is narrowed to "not a dispatched worker", because on the two writer machines only the owner's user runs fgOS sessions, so an owner-user check would add code with no case. Reverse this if another user ever runs sessions on a writer machine. Sealing is not gated: any process seals what is due. A push attempt, failed ones included, counts against `store.sync.intervalSec`, so an offline machine tries once per interval, not once per command.
- Section 16: every trigger (command start and end, each runner poll, session end, gateway and runner stop) reads `store.maintenance` facts and never `status`. A poll seals only streams whose oldest unsealed event is older than `store.seal.intervalSec`; a session end, a gateway stop and a runner stop seal every open stream; the runner loop never publishes. The main checkout is resolved only by a verb that opens the store.
- Land policy (Work's, per section 5 and the Git spec's "seal before land"): Work seals `project` before the Git Land, and a store that cannot seal refuses the land before anything is published. After publication Work promotes the landed branch's stream under the crate's branch key (`branch:<branchKey(branch)>`, through the facade). A promote that fails then is a recorded, retryable result on the `merged` outcome (`promotion: { stream, error, retryable: true }`), never a throw that turns a landed merge into an error; promoting again is safe because a stream the project already names is left alone.
- Section 12 (conflicts are not durable records): an event the fold recorded as a conflict never took effect. The Land idempotence lookup and the Land release sweep read only events that applied, so a delivery that became a conflict is not returned as a prior success on a retried approve and releases no candidate. `fgos show <id>` (retired before 468c61e7a6) lists the conflicts recorded against an item and the doctor row `work-recorded-conflicts` warns when the view holds any; resolving one is not part of this change.
- Section 5 and the setup fixes of section 21: `fgos init` mints the machine id through the Identity mint and runs the `store-lock-dirs` fix before it opens the store. `fgctl`'s runtime tail runs `fgos init` before `fgos doctor --fix`, and the store cannot open without a machine id and its locks directory, so a machine that never ran setup would otherwise fail its first `fgctl init`. Both fixes are idempotent and a clone's own `fgos.machineId` still wins; the fetch mappings stay with setup and doctor (`git-publication-refspecs`), since they change the repository's remote configuration.

## Store read batching (2026-10-23)

Dated clarification with no protocol change: the cold read costs a constant number of Git processes per walk page, not two per sealed commit.

- Section 10 (walk): the walk reads the blobs of the commits one page returns through the Git port's `read_paths_at_many`, in groups of 64 (one `cat-file --batch -Z` process per group), and holds one group of segments in memory at a time. Verification of each commit is unchanged and runs in the same order.
- Section 11 (the tracked fence authority and the unfenced consumer read): the fence a HEAD commit carries, and the legacy file inventory it holds, are immutable, so each verified answer is kept for the life of the process under the repository, the HEAD commit and the question asked (the inventory also under its root set). A moved HEAD is another key, and a failed read is never kept, so a later command or a Land that moves HEAD reads the new fence.

## Verified checkpoint and trigger costs (2026-10-23)

Dated clarification; section 15 gains the checkpoint above, and the rest changes no rule:

- Section 11 (coverage walk): `certified` now also lives in the checkpoint across processes; the walk, its pruning rule and the proof that a certified commit stands for its ancestors are unchanged. A ref that does not descend from the commit the checkpoint certified for it voids the checkpoint.
- Section 17 (no spawn in the gate): the legacy-migration admission of writes (`write_readiness`) is asked of Git once per prepared store, by the first write or by the consumer's pre-gate `admitWrites`, and never by a read. A write that reaches the gate (rank 60) before admission was settled is refused with `store-admission-required`; it is never answered with a process spawn. A read-only command therefore no longer pays the admission (HEAD, refs and the legacy inventory).
- Section 14 and 16 (triggers): a sync that ran counts as the attempt of its interval whether it failed before its push (an offline fetch, a remote that is not configured) or after it, so the end-of-command trigger tries once per `store.sync.intervalSec` and a failing fetch never delays every command. The start and end triggers take the `event-seal` lock with `try` (section 4) for sealing and for sync alike, and skip when another process holds it; a skipped sync is not an attempt and the interval does not restart. `store.maintenance` therefore returns `lastAttempt` (`{time, remote}`) beside `lastPush`.
- Section 10 (seal): a tip the receipt certified is not walked again before the segment is published, because a walk from a certified commit finds nothing; the read-back of the published bytes is one Git process; the walk after publication is unchanged.
- Sections 11 and 18 (legacy reads): the legacy files of one commit, whether the pinned legacy ref's or the consumer inventory at HEAD, are read through one Git process however many files it holds, not one process per file.


## Repeat reads in one process (2026-10-23)

Dated clarification with no protocol change: a process that reads the same store again pays for what changed, not for the history it already holds.

- Section 11 (repeat read): each prepared store keeps the answer of its last complete read (one that deferred nothing) together with the inputs it came from: the ordered tips of every event ref and mirror, the legacy refs, the own local files and the legacy files of the current HEAD. A later read observes all of those again from the real store, on every call, and returns the remembered answer only when each of them is identical and the caller holds exactly the history that answer covers (same cursor, same events). Any difference, a moved or replaced ref, a changed local file, another HEAD commit with other legacy files, or a caller holding another history, reads normally and replaces the memo. There is no time or call-count rule and nothing is skipped that could differ: the cost of a repeat read is the real observations (one ref listing and the HEAD reads) and no walk, certification, ordering or fold.
- Section 11 (legacy history): the legacy events one HEAD commit, one set of legacy refs and one query give are parsed, ordered and digested once per process (the answer is content-addressed, like the fence and the inventory above). A caller that names the digest of the legacy history it already holds is not sent it again; the Node facade keeps the raw records of its last read and still returns each caller events parsed for that read alone.
- The read answer no longer carries `fullOrder` across the Node boundary: nothing in Node used it, and it grew with the legacy history.

## Work cutover proof gate (2026-10-23)

Dated clarification with no protocol change, made with the Work part of the section 23.2 gate (report):

- Section 23.2 item 9 asks for the addon "in both the npm package and the legacy-node payload". The npm install channel is retired (owner decision, plan refresh Q-W1 superseded 2026-10-22) and ships no addon: on it Work verbs and `fgos events` refuse with `git-addon-unavailable`, naming the missing addon. Item 9 is therefore met by the legacy-node payload alone: the addon loads from the staged release, activation refuses a linux-x64 payload without `components.nativeAddon`, and `store-native-addon` has setup and doctor vectors. Work verbs refuse on every platform other than Linux and macOS (`store-unsupported-platform`).
- Section 19 describes the code the cutover deletes. On the Work cutover branch every row is gone from the tree; the cited lines belong to the pre-cutover tree. The standing proof is the reader census in `test/store/door.test.mjs`: no product file reads the retired event files or imports a reader of them. The tracked event files and the `.gitattributes` `merge=union` line of a repository leave in that repository's own `fgos events migrate` commit.

## Doctor rows folded into the Git rows (2026-11-06)

The doctor reports readiness only, so one condition has one row. `store-refspec` is gone: its fetch-mapping condition was already `git-repository-config`'s, and its unsafe-refspec, provenance and pinned-URL conditions moved into that row, keeping the result codes `store-refspec-missing` and `store-remote-changed`. `store-native-addon` is gone: section 21 kept it as its own row only so the facade-export check would not be lost, and that check now runs inside `git-component-compatible`, so the reason for the separate row no longer holds. The signed text above is history for those two rows.

## One lifecycle wrapper around a command (2026-11-12)

Dated clarification with no protocol change. The order of the lifecycle effects of section 16 is now one function, `runWithStoreLifecycle` (`src/store/maintenance.mjs` at d0b341ec86), and the CLI entry makes one call around a verb, its printed answer and its exit code: the start trigger (only a dispatched worker, and never the verb that creates the store), the verb, the seal hand-off to the detached child, the end trigger, then the Land release. Every step after the verb runs whether the verb returned or threw.

- A start trigger that fails is recorded in the invocation fault log (`store-start-trigger`), as the end trigger already was (`store-end-trigger`); before, the start trigger dropped its error.
- The wrapper reads facts, not verb names: the registry entry says whether a verb opens the store (`store`) or is itself a seal or publish child (`storeChild`). It imports neither Work nor the merge code. (The `landsWork` declaration and its Land release callback went with the Node Work merge verbs, harden-next-round phase 5f; `fgos land` is the land door.)
- The main checkout root comes from the invocation-root door (policy `main-checkout`), passed as a function so that this layer, which may not import the runner (Node `src/runner`, retired, last at `b9912669c`), still never falls back to the working directory when Git cannot be read: the error is the trigger's, recorded, and nothing is released. Session end, gateway stop and the runner loop take it the same way.
- The detached child keeps `bin/fgos.mjs` as its entry (a child that called the host would meet the host's recursion guard); only its spawn door moved down to `src/native/spawn-detached-fgos.mjs` (at d0b341ec86). Superseded 2026-11-15: both children start the host binary (last dated entry).

## Trigger policy and store construction in Rust (2026-11-15)

Dated clarification with no protocol change, settled by the Rust verb migration program (foundations step). The maintain policy of section 16 has one owner, `lifecycle.rs` of the store crate of that time (now `apps/fgos/src/wiring/store_triggers.rs`; `maintain`, `sync_due`, `platform_supported`): which open streams a trigger seals, whether a publish is due, and the one answer to "does the Store run here" (Linux and macOS). The one constructor of the driver, the repository and the machine id, including the detached `state-root-gone` rule, is `resolve.rs` of the same crate. Node `maintainStore` keeps its signature and error semantics as an adapter over the native `maintainStore` entry and starts the detached publish child when `syncDue` says so; `syncDue` and the seal loop are gone from Node. The `store` config section is read by `fgos-config` (module `store`), owned by Config.

- **Two callers, one policy.** The Node wrapper `runWithStoreLifecycle` (`src/store/maintenance.mjs` at d0b341ec86) and the host, for native verbs, around the invocation (`apps/fgos/src/invocation_doors.rs`, behind the `Lifecycle` port), run the same `maintain`. The host starts the publish child with the recursion guard removed from its environment (Unix only); the host's start trigger runs only for a dispatched worker on a verb that opens the store and is not `init` or a publish child, and the end trigger runs after the answer is presented. A host call a Node verb makes for one of its doors (it carries the payload's recursion guard, `FGOS_RUST_HOST_RECURSION_GUARD`; e.g. the human gate door a `list` or an `approve` asks) runs no trigger (2026-12-15): the Node verb's own triggers run the command's lifecycle once, and a second end trigger started a publish child that held `event-seal` while `approve`/`sync-root` waited to seal before its land (`event-seal-failed` under load). Proof: `apps/fgos/src/invocation_doors.rs` (`a_dispatched_invocation_that_opens_the_store_runs_both_triggers_where_the_store_runs_and_a_nested_one_runs_none`).
- **Behaviour changes, accepted.** A store whose open stream has a corrupt first line no longer makes the trigger return early: the seals run and fail (`store-integrity` is the outcome error) and the publish decision still runs, so a publish can start. The trigger no longer opens the remote or the registry, so a bad remote reaches the publish child; the child opens its own store through `eventsContext`, where those checks apply, claims the attempt in `sync.json` before network work and records its failure there (`events status` and `store-incidents` read it). A process with no home directory fails by name (`config-io`, `HomeUnset`) instead of using the passwd home.
- **Not shared, on purpose.** The host mailbox's sync-due stamp (`apps/fgos/src/wiring/mailbox_hook.rs`, stamp file `.fgos/mailbox/mail-taken`) and `sync.json` here are different jobs with different preconditions; they share only the interval and remote read from `StoreConfig`. Platform support is decided twice, Rust `platform_supported()` and Node `storePlatformSupported()`, because `test/store/platform-refusal.test.mjs` (at d0b341ec86) pins a refusal before the addon loads; the Node copy goes with the Node arm.
- **Proof.** the tests of `apps/fgos/src/wiring/store_triggers.rs` own the policy (seal intervals, shutdown seals all, an unopenable store is a code and never a publish, the remote is never read); `packages/config/rust/tests/store_section.rs` owns the section rules; `test/store/triggers.test.mjs` and `verbs.test.mjs` keep one adapter case each as wiring. The `doors` rows "Store maintain policy" and "read the Store config section" fail any other path (each `retiredBy` the Node adapter).

## A trigger's error keeps its detail (2026-11-25)

Dated clarification with no protocol change. A lifecycle trigger's error, and so the `store-start-trigger` and `store-end-trigger` fault message in `.fgos/logs/invocation-faults.jsonl`, is the failed step's code followed by `": "` and its detail (for an io error: the kind, the operation and the path, for example `store-io: NotFound: No such file or directory (os error 2) (during open of /…/active.jsonl)`); the bare code only when the failure has no detail. The code stays the leading token, so grepping the log by code still works. One rule in `lifecycle::maintain` serves both callers (the host and the Node wrapper). Proof: the tests of `apps/fgos/src/wiring/store_triggers.rs`.

## The events verbs and their children run in the host (2026-11-15)

Dated clarification with no protocol change, settled by the Rust verb migration program (S3). `fgos events sync|status|seal|export` are native verbs served by `apps/fgos/src/wiring/events.rs`, which builds the store through `fgos_store::resolve` and shapes the answers as the addon facade did; no Node process runs for them. The Node use cases (`src/verbs/events/{sync,status,seal,export}.mjs`), the `events` arm of `bin/fgos.mjs` (deleted after 352bc104c0) and Node's detached-child branch (`storeChild` detection, the `store-child` fault branch) are deleted.

- **Both lifecycle wrappers start the host binary for the children.** The Node wrapper (`runWithStoreLifecycle`, `src/store/maintenance.mjs` at d0b341ec86, through `spawnDetachedCli` with an `executable`) resolves the host binary (`resolveHostBin`) and starts `events sync --opportunistic --dir <root>` or `events seal ...` with the recursion guard removed from the child's environment; the host lifecycle (`apps/fgos/src/invocation_doors.rs`) already did. A Node child would be refused by the native verb. The door row "start a detached Store child" allows only those two files.
- **No host, no child.** The publish child with no resolvable host is the trigger's error `store-sync-child: host-unavailable`; a seal child that cannot be started is recorded as `store-seal-child: <error>` and never fails the command (section 16: the next trigger seals).
- **A gone state root stays gone.** A child whose state root was removed answers `{ skipped: "state root gone" }` and never recreates it (the root door of the host does not create a state root for a detached call).
- **Accepted text changes.** `events status|sync --remote`, `sync --no-push`, `export --stream` given with no value and `export --since` that is not JSON are refused with a validation message (exit 4) where Node leaked a runtime conversion error (exit 1); a missing or unknown sub-command gets the host's one text.
- **Facade surface.** The addon facade's `sync` and `exportJsonl` entries had no caller left once the verbs moved and are deleted with their addon methods; `status` and `seal` stay (`seal-coalescing.mjs`, `consumer-event-gate.mjs`, `merge.mjs` call them; the doctor rows read the crate's `diagnostics::status` in the host). The crate's `sync` and `export` modules stay the owners of those behaviours.
- **Proof.** `apps/fgos/src/wiring/events.rs` unit tests (outcome shapes, validation, gone root, history rule), `apps/fgos/tests/cli_tests.rs` (`events_status_runs_in_the_host_and_starts_no_node`), `test/store/{triggers,background-seal}.test.mjs` (children start the host, a refused child is recorded, a Node-run `events` call is refused), and the crate's own tests for store behaviour.

## One opportunistic publisher at a time (2026-12-13)

Dated clarification with no protocol change (plan `261213-0816-stop-self-congestion`, phase 1). Cause: the speed audit of 2026-12-13 (`plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md`, F1) measured 14 to 18 `fgos events sync --opportunistic` children running at once, each reading the whole Git ledger (126 522 files, 506 MB) for the diagnostic facts before it tried the seal lock and found it busy. The start-up race that the 2026-10-25 update called bounded by one process start lasted minutes, and every foreground command took 4 to 47 s cold.

- **The trigger sees the running publisher.** `lifecycle::maintain` answers `sync_due: false` while another process holds the store's `event-seal` lock: one holder-lock `probe` (`locks::seal_held`, a description opened and closed in the call, which never obstructs the holder), after the trigger's own seals released the lock. The Rust host's end trigger and the Node `maintenance.mjs` both read it from the same `maintain`.
- **The child takes the lock before it reads.** An opportunistic child resolves the repository and the store layout, then tries the seal lock; held answers `{ busy: true }` with nothing else read. It reads no diagnostic facts at all: only `events status` and an explicit `events sync` (which reports status) read them.
- **One acquire path.** `sync::sync_guarded` runs the sync under a seal guard its caller holds; the explicit verb waits for the lock, the opportunistic child tries it, and both hand the guard in. `sync`/`sync_with_fs` keep their signature for the other callers and acquire once, by the request's `opportunistic` flag, before delegating. The window claim (`sync.json` time) stays the first write under the lock.
- **Unchanged.** `store.sync.intervalSec` stays 60 (owner decision of 2026-11-06). `sync.json` keeps its fields and no lock row is added.
- **Reverse path.** Revert the phase commit; no state format changed.
- **Proof.** the tests of `apps/fgos/src/wiring/store_triggers.rs`, the `events.rs` unit test `an_opportunistic_sync_whose_seal_lock_is_held_answers_busy_without_reading_the_facts` (a corrupt retained Git chain that fails the facts), and `test/store/triggers.test.mjs` (a burst of 20 end triggers leaves one child past the lock and at most one alive 3 s later).

## The Store runs on Windows (2026-12-20)

Dated clarification; no protocol or wire format changes (plan `261220-1626-windows-ci-green`, phase 2). `lifecycle::platform_supported` answers true on Windows and the `store-unsupported-platform` refusal no longer applies there. What the store needs from the platform, and what Windows gives it:

- **Store identity.** `commonDirDevIno` is `<volume-serial 16 hex>:<file id 32 hex>` (`GetFileInformationByHandleEx(FileIdInfo)` on a directory handle opened with backup semantics). A copy or a move to another volume has another id and is refused, as on Linux and macOS; a file system that reports no 128-bit id answers `store-unsupported-filesystem`.
- **Private lock directory.** Windows has no mode 0700. A lock directory counts as private when its access list names no entry that lets Everyone, Users, Authenticated Users, Anonymous Logon, Guests or INTERACTIVE write (the same rule the Git WAL applies to its directories, `docs/platform/git/spec.md`), and it is a real directory, not a symbolic link, junction or other reparse point. `prepare_directories` (the `store-lock-dirs` fix) replaces the access list of the open root, its parent and `locks` with a protected one (`D:P(A;OICI;FA;;;OW)(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)`).
- **Stream directory names.** A file name cannot hold `:`, so a stream directory is `project+porting` or `branch+<slug>` on Windows; the stream id, every ref and every wire form keep the colon. The directory is local to a machine.
- **Locks.** The exclusion is `fgos-holder-lock`'s (`LockFileEx` with the job-keeper borrow), unchanged.
- **Durability, stated exactly.** The ack point (section 9 step 6) holds on Windows as: the batch bytes are flushed with `FlushFileBuffers` on the active file (`File::sync_all`), which flushes the file's data and its metadata. `hwm.json`, `sealed.json` and `store.json` are written through the durable-file door: a temporary, `FlushFileBuffers`, then an atomic rename that replaces (a link for `store.json`, installed without replacing, written through with `MOVEFILE_WRITE_THROUGH`). **What is weaker than on Linux:** the spec's rule "`fsync` the directory after a create or a rename" has no NTFS primitive. The store issues `FlushFileBuffers` on a directory handle at every place section 9 and 10 order a directory `fsync`; Windows documents that call for files and volumes only, so whether it makes the directory entry durable across an operating-system crash is **not** established. The weaker claim is therefore: a process crash loses no acknowledged event (proved by the kill tests on Windows), and an operating-system crash on NTFS loses none provided NTFS flushes the directory entry of a file whose own flush completed (its journal commits records in order, so the create precedes the file's data in the log); that last link is reasoned, not measured, like the APFS one. The NTFS power-loss proof stays open under item 10 of section 23.2 (backlog `p-ychq22hffn`). Owner question recorded in the phase report: accept this reading of durability on NTFS, as macOS was accepted for APFS, or keep writes refused on Windows until the power-loss measurement exists. The store has been left running on Windows meanwhile because the weakness concerns only an operating-system crash in a window of milliseconds after an acknowledged create, never a process crash.
- **Named gap.** The three test files that count Git child processes with a `git` wrapper script on `PATH` stay on Linux and macOS (backlog `p-emr6bbfm2i`, the three files `p-nej3s66fjl`).
- **Reverse path.** Revert the phase commits; no stored format changed, and a Windows store written meanwhile stays readable by the same code on Linux (stream directories are the only platform spelling and are local).

## Store identity survives a renumbered disk (2026-12-23)

Dated clarification; no wire format changes (plan `261223-0017-reboot-keeps-repository-identity`, phase 3). Cause: a reboot gave the root disk another device number, and every store that recorded `<st_dev>:<st_ino>` was refused.

- **One identity module.** On Linux the store uses `fgos_git::common_dir_identity`, the same form, record and acceptance rule as the Git journal (`docs/platform/git/spec.md`, "Repository identity"). A new store records the `fsid:` form on ext4 and btrfs. macOS and Windows are unchanged.
- **No rewrite.** `store.json` is never rewritten. A store created earlier keeps its `<st_dev>:<st_ino>` text.
- **Who writes the record.** Every append, once it has accepted the store, also calls `common_dir_identity::ensure`, so a repository that only appends events is protected before the next reboot. Readers write nothing. An append writes no record, and still succeeds, while the journal's name cannot be confirmed or `<common dir>/fgos` is not private to its owner (for example mode 0775); such a repository is not protected until that is corrected. An `identity.json` with a wrong owner, mode or type refuses the store until the person corrects or removes that file; the doctor fix does not replace it.
- **A renumbering before the record exists** is refused; nothing is adopted silently. The repair is `fgos doctor --fix --only git-common-dir-identity`, which reads the recorded machine id and identity through `StoreIdentity::recorded`.
- **Older releases.** They refuse a store that records the `fsid:` form.
- **Proof.** `apps/fgos/tests/renumbered_device.rs`.

- **2026-12-25 — Legacy porting reads are retired (owner, chat).** `project:porting` is no longer read from legacy history, `porting/*/events.jsonl` is no longer an allowed export or import path, and diagnostics no longer lists the stream. Why: the one reason to keep them was the one-time takeover of porting events by the distill skill's `migrate-porting-events.mjs`, and the distill skill has left the repository for skillstation, where its 0.3 layout keeps a lesson's decision on the lesson and Git as its history. The owner confirmed no other workspace holds a porting log or a `refs/fgos/legacy` tree with one. The stream name remains a valid project consumer stream name, so tests and hash vectors that use `project:porting` as a sample second stream are unchanged.
