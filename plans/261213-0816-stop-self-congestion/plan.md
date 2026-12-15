---
contract: plan-v1
title: "Stop fgOS congesting its own machine: one opportunistic sync at a time, no whole-ledger scan on the sync path, short retention for remote-transfer receipts, no eager release re-hash on read verbs, and heavy test jobs queued one at a time instead of failing after 30 minutes"
status: done
priority: P0
blockedBy: []
lead: head:lead-forgent-261213-0816-stop-s-ba776
host: fg-server2-jdp2bv
base: 10c8f8b106c855ab613cee94a3d81bbe17b391c6
keepOpen:
  - p-pe3zvyr3sk
  - p-7svdtjfsij
source:
  - plans/reports/audit-261213-0036-coding-domain-speed-audit.md
  - plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md
  - plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-3-tests.md
  - p-pe3zvyr3sk
  - p-7svdtjfsij
created: 2026-12-13
footprint:
  - plans/261213-0816-stop-self-congestion/**
  - packages/event-store/rust/src/lifecycle.rs
  - packages/event-store/rust/src/sync.rs
  - packages/event-store/rust/src/locks.rs
  - packages/event-store/rust/tests/lifecycle.rs
  - apps/fgos/src/wiring/events.rs
  - test/event-store/triggers.test.mjs
  - docs/platform/event-store/spec.md
  - packages/git/rust/src/driver.rs
  - packages/git/rust/src/repository_config.rs
  - packages/git/rust/tests/publication.rs
  - packages/git/rust/tests/repository_config.rs
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/tests/incidents.rs
  - docs/platform/git/spec.md
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/src/legacy_exec.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/distribution/rust/src/verify.rs
  - packages/distribution/rust/src/lib.rs
  - packages/distribution/rust/tests/native_addon.rs
  - docs/platform/host-invocation-routing/spec.md
  - docs/platform/packaging-distribution/spec.md
  - scripts/lib/full-suite-queue.mjs
  - scripts/run-tests.mjs
  - scripts/test-affected.mjs
  - test/scripts/full-suite-queue.test.mjs
  - test/scripts/run-tests.test.mjs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - core/config-standard/release.yaml
  - core/config-schema/release.schema.yaml
  - docs/platform/run-supervisor/spec.md
  - packages/execution/engine/src/confinement/driver/bwrap.rs
  - packages/execution/engine/src/confinement/cleanup/marker.rs
  - packages/execution/engine/src/confinement/cleanup/orphans.rs
  - packages/execution/engine/src/confinement/request/launch.rs
  - packages/execution/engine/src/confinement/cleanup/mod.rs
  - packages/execution/contracts/confinement-driver/bwrap.v1.json
  - packages/execution/engine/tests/confinement_driver.rs
  - packages/execution/engine/tests/confinement_cleanup.rs
  - src/session-host/head-start.mjs
  - docs/platform/agent-confinement/spec.md
  - changelog.d/261213-0816-stop-self-congestion.md
  - packages/distribution/rust/src/init.rs
  - packages/execution/engine/src/confinement/cleanup/probes/peer.rs
  - packages/execution/engine/src/confinement/cleanup/probes/machine_private.rs
  - packages/execution/engine/src/confinement/cleanup/probes/mod.rs
  - packages/execution/engine/src/confinement/cleanup/probes/sandbox.rs
  - packages/execution/engine/src/confinement/cleanup/probes/all.rs
---

# Stop fgOS congesting its own machine

## Outcome

On 2026-12-13 a speed audit measured that fgOS slows down its own machine
(`plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md`, findings F1 to F3, F7). Every fgOS command
whose sync window has passed starts a detached `fgos events sync --opportunistic` child. Each child first reads the whole git
ledger (`.git/fgos/git/compacted`, 126 522 files, 506 MB), and only then finds the seal lock busy. 14 to 18 such
children ran at once, all stuck waiting on the disk. Every foreground command then took 4 to 47 s cold, against
36 ms to 2 s warm. Two more costs sit on top. Every host call re-hashes 117 MB of release files, including read-only
verbs that never run the payload. Full test suites, `cargo test --workspace` and release checks run side by side on a
24-core, 30 GB machine whose swap is full. The second release check waits 30 minutes and then fails `gate-lane-busy`.

When this plan is done:

1. **One publisher at a time.** A command whose sync window has passed starts a publish child only if no process holds
   the store's `event-seal` lock. This one check lives in the Event Store's own `maintain`, so the Rust host and the
   legacy Node trigger both get it. An opportunistic child takes the seal lock first and reads nothing before it.
   It claims the window and reads no diagnostic facts. Under a burst of commands, at most one child does any work;
   any extra child exits in milliseconds. `eventStore.sync.intervalSec` stays at 60 (owner decision of 2026-11-06).
2. **No whole-ledger scan on the sync path.** Fetch-mapping provenance and hooks provenance read only the retained
   operation directories (`Wal::retained`). The git spec already guarantees that ConfigChange chains stay retained
   there. Every sync, `events status` and the doctor's event-store row stop opening one ledger entry per past fetch or push.
3. **Remote-transfer receipts leave the scanned ledger after hours, not 30 days.** `fgos git compact`, and the supervision
   sweep that already runs it, archive `remote-*` ledger entries after 6 hours. They are moved to the archive, never
   deleted, and `--restore-archive` brings them back. Every other entry kind keeps its 30 days. The machine's backlog of
   124 000 receipts drains through the existing bounded sweep after the next release. No manual step is needed.
4. **Read verbs do not resolve the payload.** `backlog` read sub-commands look up the shipped domain registry only
   when the project has none of its own, so `fgos backlog query` no longer pays the release re-hash. Phase 5 needs the
   owner to reopen the 2026-11-12 decision, which said "no fingerprint cache". If the owner does, the release is verified
   once at activation, and each later call checks its files by stat only.
5. **Heavy jobs run one at a time and wait in line.** The existing machine-wide `full-suite` lock
   (`scripts/lib/full-suite-queue.mjs`) becomes the one queue for every heavy test run. That covers a full `npm test`
   (as today), a chosen-file run above a size threshold, and a heavy `test-affected run`, including its whole-workspace
   `cargo test`. Release checks inherit the queue through those commands. The existing release gate seat
   (`release.gate`) waits in line by default instead of failing after 1800 s. A configured `waitSec` keeps the old bound
   for projects that want it.

Mission fit: these mechanisms ship to every project that runs fgOS (the end trigger, the git journal, the host, the
release gate). The fixes serve missions #1 and #2, not only fgOS's own development.

## Acceptance criteria

1. [core] **No second publisher while one runs.** Two tests must pass. In
   `cargo test -p fgos-event-store --test lifecycle`, a due end trigger whose store has the `event-seal` lock held by
   another process answers `sync_due: false`. In `node scripts/run-tests.mjs test/event-store/triggers.test.mjs`,
   20 end triggers started at once against one store leave at most 1 `events sync --opportunistic` child that got past
   the seal lock, and at most 1 child alive 3 s after the burst. The existing test "end triggers that run while a publish
   child is in flight start no second child" still passes.
2. [core] **An opportunistic child does no work before it holds the lock.** In `cargo test -p fgos -- wiring::events`,
   an opportunistic sync whose seal lock is held returns `{busy: true}` and never calls the diagnostic facts. The test
   proves this with a ledger entry made unreadable, which the old order would have hit first. The child writes its
   `sync.json` attempt only after it holds the lock.
3. [core] **The provenance reads no ledger entries.** Tests in `cargo test -p fgos-git --test publication` and
   `cargo test -p fgos-git --test repository_config` add 20 000 synthetic `remote-*` ledger entries and one corrupt
   ledger entry. `fetch_mapping_provenance` and `hooks_provenance` still give the same answer as before. A corrupt
   retained chain still fails closed with `git-wal-unreadable`.
4. [core] **Short retention for remote receipts only.** In `cargo test -p fgos-git --test incidents`, after
   `compact_git_journal`, a `remote-*` ledger entry older than 6 h is in `compacted-archive/entries`, and a non-remote
   ledger entry 10 days old is still in the scanned ledger. `--restore-archive` returns both kinds. The existing proof
   `the_sweeps_pass_compacts_finished_chains_only_when_crowded_within_its_bound_and_keeps_unfinished_ones` still passes.
5. [core] **Read-only backlog verbs do not resolve the payload.** In `cargo test -p fgos --test backlog_door`,
   `backlog query ready` answers in a project with its own domain registry even when the release payload fails
   verification. A project without its own registry still gets the shipped one.
6. [debt-ok] **The release is verified at activation (waits on question 3).** In
   `cargo test -p fgos --test cli_tests` and `cargo test -p fgos-distribution --test native_addon`, an intact
   activated release serves a payload verb with a stat-only check against the activation stamp. A declared file whose
   bytes change (its ctime, size or inode no longer matches) is still refused, as today.
7. [core] **Heavy test runs queue on the one `full-suite` lock.** In
   `node scripts/run-tests.mjs test/scripts/full-suite-queue.test.mjs test/scripts/run-tests.test.mjs`, three runs wait
   on the `full-suite` lock: a chosen-file run above the heavy threshold, and a `test-affected run` whose node selection
   or rust scope is heavy (the whole workspace, or `HEAVY_CRATES` = 6 crates or more). A small chosen run does not wait.
   The child of a queued run inherits `FGOS_FULL_SUITE_QUEUE_HELD=1` and never waits on its parent's lock.
8. [core] **The release gate seat queues instead of failing.** In `cargo test -p fgos-run-supervisor --test head_request`,
   with `release.gate.waitSec` unset, a release check that waits longer than any fixed limit in the test takes the seat
   when the holder frees it, and its waiting ticket names the holder. With `waitSec` set, the existing `gate-lane-busy`
   tests still pass. A waiting marker stays fresh while its waiter refreshes it, and a crashed waiter's marker stops
   counting within 60 s.
9. [core][live-proof: supervisor] **The machine is measured after activation.** On the activated release that carries
   this plan:
   - after a burst of 20 cold read verbs, `pgrep -fc 'events sync --opportunistic'` reads at most 1, 3 s after the burst;
   - with no heavy job running, a cold `fgos backlog query ready` (first call after 60 s idle) finishes under 1 s, and
     a cold `fgos questions list` under 2 s;
   - 24 h after activation, `find .git/fgos/git/compacted -name 'remote-*' -mmin +1440 | wc -l` reads 0.

   The results are recorded in `reports/live-measure.md`.
10. [core] **The specs carry the new facts.** `docs/platform/event-store/spec.md`, `docs/platform/git/spec.md`,
    `docs/platform/run-supervisor/spec.md` and `docs/platform/host-invocation-routing/spec.md` each get one decision
    history entry dated 2026-12-13. `rg -n "2026-12-13" <those four files>` lists them, and `fgos authority render --check`
    passes.
11. [core] **The closing gate shows no new red.** `fgos release check --worktree <integrated worktree>` shows no new red
    compared with trunk at `base`, recorded in `reports/closing-report.md`.
12. [core] **A confined launch's /tmp is on disk.** In `cargo test -p fgos-execution-engine --test confinement_driver`,
    the prepared bwrap argv binds an owner-only per-dispatch directory at `/tmp`, and the argv has no `--tmpfs /tmp`. In
    `--test confinement_cleanup`, settling the dispatch removes that directory and the orphan sweep finds one left by
    a crash. The live check (a head's `/tmp` is on the disk filesystem and `Shmem` stays flat) is part of criterion 9.

## Non-goals

- **The sync interval stays as it is.** `eventStore.sync.intervalSec` stays at 60 in `.fgos/config.yaml`, by the owner's
  decision of 2026-11-06. The audit synthesis suggested moving it back to 300; the owner has not chosen that.
- **No change to the WAL format, and no deletion of any ledger entry.** Archive only.
- **The other whole-ledger scans are not changed.** These are release activation (`packages/distribution/rust/src/git_gate.rs:25`),
  recovery (`recovery.rs`), the worktree prune and doctor inspection (`inspect.rs`). They need the full integrity scan.
  The shorter retention moves about 98% of the ledger out of their way without touching them.
- **No new queue, daemon, scheduler or second gate seat.** The plan reuses the `full-suite` lock, the `release.gate`
  pool and the supervision sweep's journal pass.
- **Land gates (`land.gates`, `cargo test {crates}`) do not join the queue.** That is the land door, owned by the
  sibling plan `261213-0816-land-and-run-fail-early-visible`.
- **The test selector's precision and the release check's `--test-concurrency` are not changed.** They belong to the
  sibling plan `261213-0816-narrow-test-evidence`.
- **The git preamble, the bwrap cost per git call, and moving `questions list` off the Node bridge are not in this plan.**
  These are audit 4's F4 and F5, and they need their own plan.
- **Hardware is not a code phase.** Raising RAM to 64 GB or more, or adding a separate gate machine, is an owner action
  (2A). It is listed under Owner questions as a non-code follow-up.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `maintain` answers no sync due while `event-seal` is held (probe before spawn) | event-store | extends `lifecycle::maintain` and `locks`; survivor: event-store lifecycle trigger; retired: none (the start-up race that commit 026bf4ef62 called bounded becomes closed) |
| an opportunistic sync takes the seal lock before resolving facts and skips the facts | host-surface | `apps/fgos/src/wiring/events.rs` `open()` / `sync_verb`; the facts stay for `events status` and an explicit sync |
| sync takes an already-held seal guard | event-store | `sync_with_fs` takes the guard from its caller; one acquire path, no second one |
| provenance from retained ConfigChange chains | git | survivor: `Wal::retained`; retired: the `wal.scan` plus per-entry `compacted()` loop in `fetch_mapping_provenance` and `hooks_provenance` |
| per-kind ledger archive age (`remote-*` after 6 h) | git | extends `archive_old_ledger` and `compact_git_journal`; survivor: the single `LEDGER_ARCHIVE_AFTER_DAYS` rule, which becomes a two-row rule in one place |
| lazy shipped domain registry for backlog verbs | host-surface | `with_door` in `apps/fgos/src/wiring/backlog_host.rs` |
| release verified at activation, stat-only per call (phase 5, waits on question 3) | release-source-payload-selection | survivor: `legacy_exec::resolve_payload`; supersedes the 2026-11-12 "verifies a release without a cache" entry of host-invocation-routing; stamp written by activation in `packaging-distribution` |
| heavy-run rule on the `full-suite` lock | holder-lock | `scripts/lib/full-suite-queue.mjs` is a client of the `full-suite` row of `lock-registry.v1.json`; adds no lock row |
| release gate seat waits with no limit by default | run-supervisor | `take_gate` in `head_request.rs`; `release.gate.waitSec` default becomes unset; config key unchanged in name |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [one opportunistic sync at a time](phase-01-single-flight-sync.md) | - | packages/event-store/rust/src/lifecycle.rs, packages/event-store/rust/src/sync.rs, packages/event-store/rust/src/locks.rs, packages/event-store/rust/tests/lifecycle.rs, apps/fgos/src/wiring/events.rs, test/event-store/triggers.test.mjs, docs/platform/event-store/spec.md | 1 | done |
| 2 | [provenance from retained chains only](phase-02-provenance-retained.md) | - | packages/git/rust/src/driver.rs, packages/git/rust/src/repository_config.rs, packages/git/rust/tests/publication.rs, packages/git/rust/tests/repository_config.rs | 1 | done |
| 3 | [short retention for remote-transfer receipts](phase-03-remote-receipt-retention.md) | - | packages/git/rust/src/wal.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, docs/platform/git/spec.md | 1 | done |
| 4 | [read verbs do not resolve the payload](phase-04-lazy-shipped-registry.md) | - | apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_door.rs | 1 | done |
| 5 | [verify the release once at activation](phase-05-verify-at-activation.md) | - | apps/fgos/src/legacy_exec.rs, apps/fgos/tests/cli_tests.rs, packages/distribution/rust/src/verify.rs, packages/distribution/rust/src/lib.rs, packages/distribution/rust/tests/native_addon.rs, docs/platform/host-invocation-routing/spec.md, docs/platform/packaging-distribution/spec.md, `packages/distribution/rust/src/init.rs` | 1 | done |
| 6 | [heavy test runs queue on the full-suite lock](phase-06-heavy-runs-queue.md) | - | scripts/lib/full-suite-queue.mjs, scripts/run-tests.mjs, scripts/test-affected.mjs, test/scripts/full-suite-queue.test.mjs, test/scripts/run-tests.test.mjs | 1 | done |
| 7 | [the release gate seat queues instead of failing](phase-07-gate-seat-queues.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, core/config-standard/release.yaml, core/config-schema/release.schema.yaml, docs/platform/run-supervisor/spec.md | 1 | done |
| 9 | [a confined launch's private /tmp lives on disk](phase-09-sandbox-tmp-on-disk.md) | - | packages/execution/engine/src/confinement/driver/bwrap.rs, packages/execution/engine/src/confinement/cleanup/marker.rs, packages/execution/engine/src/confinement/cleanup/orphans.rs, packages/execution/engine/src/confinement/request/launch.rs, packages/execution/engine/src/confinement/cleanup/mod.rs, packages/execution/contracts/confinement-driver/bwrap.v1.json, packages/execution/engine/tests/confinement_driver.rs, packages/execution/engine/tests/confinement_cleanup.rs, src/session-host/head-start.mjs, docs/platform/agent-confinement/spec.md | 1 | done |
| 8 | [integrate, closing gate, close](phase-08-integrate-and-close.md) | 1, 2, 3, 4, 5, 6, 7, 9 | plans/261213-0816-stop-self-congestion/**, changelog.d/261213-0816-stop-self-congestion.md, `packages/execution/engine/src/confinement/cleanup/probes/peer.rs`, `packages/execution/engine/src/confinement/cleanup/probes/machine_private.rs`, `packages/execution/engine/src/confinement/cleanup/probes/mod.rs`, `packages/execution/engine/src/confinement/cleanup/probes/sandbox.rs`, `packages/execution/engine/src/confinement/cleanup/probes/all.rs` | 2 | done |

Phases 2 and 3 were run by the owner's session on 2026-12-13 (owner choice A after the leads stalled on host memory), on branch `stop-self-congestion/p02`: commits 133cb9e681 (phase 2), afdd9d1081 (phase 3) and f244cf05ee, which also updates the `fgos git compact` help (src/cli/command-registry.mjs and its generated manifest) and the three doctor git warnings in apps/fgos/src/wiring/doctor/git.rs to the two-row rule, plus the one-line `pub(crate)` TRANSFER_ID_PREFIX in packages/git/rust/src/publication.rs. Phase 1 was run the same way on branch `stop-self-congestion/p01` (commit b338027f22, rebased). Phases 4 to 7 are ready: every owner answer is recorded.

Phases 2 and 3 both change the git crate, in different files. Phase 3 owns `docs/platform/git/spec.md`, and its entry
also states phase 2's fact (provenance reads retained chains), so no two phases in wave 1 write the same file.
Phase 5 waits on question 3. If that answer is "keep verifying every call", phase 5 is `withdrawn` and criterion 6
becomes named debt. The other phases do not wait for it. The footprint check results are in
`reports/resource-check.txt`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the integrated tree | fgos release check --worktree <integrated worktree> | lead |
| land the integrated branch | fgos land <integrated branch> | lead |

The permission table (`packages/session-host/contracts/head-permissions.v1.json`) allows `release check` and `land` for
`lead`. `fgos can-i` could not be asked from the planning session: the installed release answers
`operation 'can-i.decide' not found in catalog`. So the table was read directly, and the validator re-asks
`fgos can-i` before `ready`. No `fgos git compact` step is needed. After activation, the supervision sweep's bounded
journal pass (`tend_disk`, step `journal`) archives the old `remote-*` receipts with the new rule.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| 5A: shorten the retention of `remote-*` ledger receipts from 30 days to 6 hours (archived, reversible), make the opportunistic sync single-flight, and stop the whole-ledger scan; this changes an owner-set retention constant | q-4zr5injz7v (reports/question-1.json) |
| 2A: put every heavy test job through the existing machine-wide `full-suite` queue, make the release gate seat wait in line instead of failing after 1800 s, and add hardware as an owner action | q-haglahpyg3 (reports/question-2.json) |
| reopen the 2026-11-12 owner decision "the host verifies a release without a cache": verify once at activation and check by stat per call, which adds a trust surface | q-pn42rofiwd (reports/question-3.json) |

### Split

The plan uses parallel phases, one per file boundary, all in wave 1, plus one integration phase. It does not stage
releases. Every change sits behind an existing door and can be reversed by a git revert. The only state outside the
tree is the archived receipts, which `fgos git compact --restore-archive` brings back.

## Owner questions


Answered by the owner on 2026-12-13: q-4zr5injz7v A (single-flight sync, no scan, 6 h receipt archive), q-haglahpyg3 A (one heavy-job queue, gate waits, plus hardware), q-pn42rofiwd A (stamp at activation, stat-only per call; phase 5 goes ahead).
The owner decided 5A and 2A in chat with the main session on 2026-12-13. Questions 1 and 2 record those decisions in
the question store, with the owner's chosen option as the recommended one. Question 3 is new: phase 5 reverses an owner
decision. The main session asks all three with `fgos questions ask --input reports/question-<n>.json` and writes the
returned ids here.

| q- id | headline | blocks |
|---|---|---|
| q-4zr5injz7v (reports/question-1.json) | Stop the opportunistic sync pile-up and shorten remote receipt retention to 6 h? (5A, decided in chat) | phases 1, 2, 3 |
| q-haglahpyg3 (reports/question-2.json) | Queue every heavy test job on the one full-suite queue; gate seat waits instead of failing? (2A, decided in chat) | phases 6, 7 |
| q-pn42rofiwd (reports/question-3.json) | Verify the release once at activation and check it by stat per call? | phase 5 |

**Non-code follow-up (owner action from 2A, not a phase):** raise this machine's RAM to 64 GB or more, or add a
separate machine for release gates. The queue in phases 6 and 7 makes heavy jobs run one at a time, so throughput is
capped by one machine until the hardware changes. The lead asks the secretary to open one backlog row for it at close.

## Risks and rollback

- **Sync starvation.** A foreground seal holding `event-seal` when the probe runs means no publish child that time.
  The next command after the window retries, so publication lags by at most one more command. Events are durable
  locally, so nothing is lost. Proof: criterion 1.
- **The provenance relies on ConfigChange chains staying retained.** The git spec says they stay retained because
  `hooks_provenance` reads them. Phase 2 first checks that no compaction path drains a ConfigChange chain. If one does,
  phase 2 keeps the old scan for that kind only and reports it.
- **Archived remote receipts no longer answer a same-id replay after 6 h.** Transfer ids are `remote-<pid>-<nanos>-<n>`
  (`publication.rs:1445`) and are never reused. Recovering an unfinished transfer reads the operation directory, which
  is never archived. A replay after 6 hours has no known caller.
- **An unlimited gate wait hides a stuck holder.** The waiting ticket names the holder and refreshes. A dead holder's
  seat is freed by the kernel lock, and a stale waiting marker stops counting within 60 s. A project that wants
  fail-fast sets `release.gate.waitSec`. While a release run keeps yielding to queued checks it waits holding
  `.fgos/runtime/release/lock`, so a rollback is refused `release-in-progress` meanwhile; setting `release.gate.waitSec`
  restores the bound.
- **Overlap with sibling plans** (conflicts are met at land; nothing is blocked):
  - `261213-0816-narrow-test-evidence` owns `scripts/test-affected.mjs`, the release-check selection, and the flaky
    `packages/run-supervisor/rust/tests/head_request.rs` tests. Its plan.md was not written yet when this check ran.
    Phase 6 changes only the queue acquisition around the node and cargo spawns in `run`. Phase 7 only adds two tests to
    `tests/head_request.rs`. Whichever lands second rebases.
  - `261213-0816-land-and-run-fail-early-visible` shares two spec files: `docs/platform/git/spec.md` (phase 3) and
    `docs/platform/run-supervisor/spec.md` (phase 7). It does not edit `head_request.rs`; its ticket work is in
    `head_request_names.rs` and `ticket_progress.rs`. Each plan adds its own dated decision entry, so a rebase is
    mechanical. The two aims fit together: a gate that waits in line stays visible, because its ticket names the holder.
  - `261213-0816-fast-lane-and-unblocking` had no plan.md yet when this check ran. Its stated scope (skills, question
    defaults, worker sandbox, watcher limits) has no file overlap with this plan.
- **Rollback.** Revert the integrated land commit. The Rust host and the scripts go back to the previous behaviour on
  the next release. If receipts were archived under the new rule, `fgos git compact --restore-archive` returns them.
  Phase 5's stamp is ignored by an older host, which verifies everything as before.
