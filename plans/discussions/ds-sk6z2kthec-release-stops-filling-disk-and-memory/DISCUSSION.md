---
id: ds-sk6z2kthec
title: "Release check and release run stop filling disk and memory"
status: open
source:
  - p-4bz6upn27k
  - p-ibbgkehpsx
  - p-444wtbb46w
  - p-vyzy7isj3z
  - p-7ww4jlg745
merged:
  - ds-e6j4mqobei
created: 2026-11-29
---

discussion: open

## Why open

Owner order (2026-11-29 18:10, relayed by lead:SUPERVISOR), priority P1. Today there were about 7 OOM kills and 4
disk-near-full events from parallel full gates, and lead:SUPERVISOR built releases by hand. Rows: release-check leaves
its 14 to 50 GB checkout behind (p-4bz6upn27k); a shared build cache (p-ibbgkehpsx); release run ends runner-gone
(p-444wtbb46w).

Shape it to a settled hand-off (outcome, constraints, non-goals, acceptance criteria marked core or debt-ok), then
raise it settled. Facts are in the source backlog rows.

## 1. Trạng thái hiện tại

Round 3 (2026-12-01, shaper). The owner answered G1 (Q2, q-tsonah3u7m): A, one gate per machine, ceiling
configurable; recorded as D1. By owner order relayed by the secretary, discussion ds-e6j4mqobei (land and release:
build once; sources p-vyzy7isj3z, p-7ww4jlg745) is merged here: its settled metric and order are carried as D2 and D3,
its open points as rows L1-L8. Re-observed main: its options C (one Cargo target shared by every land candidate) and
part of G (a retry reuses the gates it passed) landed on 2026-11-27 in `b5b2e09e29` (L2). So the gate's shared build
cache (G3) should reuse that land target door, not add a second one. Still provisional: G2-G8 and the land/release
track's A, B, D, E, F.

Round 2 (2026-11-30, shaper). New evidence widens the cause: a gate dies with the head that asked for it for any
reason, not only an OOM. Eight dead `release run` checkouts now sit on disk (about 67G); their runners died overnight
with no OOM in the journal, and their tickets still read `running` (F4, F9). Tests inside a gate start their own
systemd scopes outside the gate's cgroup, so a per-gate memory cap alone does not bound them (F11). The supervisor's
failed release (q-gnb3nojqce) is a different cause, not disk or memory (F10). G1 is parked as q-tsonah3u7m (default
A, ceiling 1). G2 is widened from "own memory scope" to "own lifetime and memory, detached from the head". §6 is
still provisional.

Round 1 (2026-11-29): the three rows are one chain. A gate's checks run as children of the requesting head's run
supervisor, inside its 12G `OOMPolicy=stop` scope; a memory kill there kills the head, the cleanup line never runs,
and the 8-50 GB checkout stays.

## 2. Mục tiêu & đề bài

A release gate (`fgos release run` from the supervisor or secretary, `fgos release check --worktree` from a lead) must
be safe to start on a busy machine: it must never fill the root disk, never push the machine into a kernel OOM that
kills other sessions or the watcher, and never kill the head that asked for it. When a gate ends in any way (green,
red, timeout, memory kill, crashed runner), it leaves no check checkout behind, and its ticket names the real cause.
A checkout left by a gate that crashed before this change, or by one whose host died, is reaped later through an
existing door. The gate should also stop building the whole workspace cold every time, because that build is both
most of the disk use (the cargo `target/` of each checkout) and most of the time (1435 s of a 30-minute step on
2026-11-27). Success is measured on fg-server2: two leads asking for a gate at the same time no longer produce
ENOSPC, EDQUOT or an OOM kill outside the gate itself, and the supervisor can cut a release through its door
without lead:SUPERVISOR building by hand.

Merged from ds-e6j4mqobei (owner, 2026-11-24): build is the slowest and heaviest part of shipping. A land on any
machine must be cheap and must not fail midway, and a machine moves to a new main by downloading a release already
built, never by building it. "Cheap" is the metric of D2. Limits carried over: do not change other people's tools
(ak, ck, rtk) or shared machine config without consent; fgOS serves other projects (mission 1/2), so the fix must not
only suit this repo.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|---|---|---|
| F1 | Normal-path cleanup already exists | clear | `run_checks` and `run_checks_in` call `remove_check_checkout` after the checks, pass or fail (`packages/session-host/rust/src/release.rs` lines 349-386 and 557-603). Leftovers come from paths that never reach that line, or from a refused `fgos worktree remove`. |
| F2 | Checks run inside the requesting head's scope | likely, facts phase must confirm | The request is served by the head's own run supervisor (`HostRelease::run`, `packages/run-supervisor/rust/src/head_request.rs`), and every run supervisor lives in `fgos-run-<attemptId>.scope` with `OOMPolicy=stop` and `MemoryMax` = `runner.supervisorScope.memoryMax` (12G, `.fgos/config.yaml` line 272; `docs/platform/run-supervisor/spec.md` line 114). |
| F3 | Today the heads themselves were OOM-killed | clear | `journalctl --user` 2026-11-29: `fgos-run-cmd_1795940838069_42d42439.scope` (head-supervisor-forgent-968) and `fgos-run-cmd_1795928146985_a7457b3b.scope` (lead of plan 261129-0800) `Failed with result 'oom-kill'`; two more run scopes too; `fgos-watcher-e9756c48.service` OOM-killed at 11:45; `app.slice` and `-.slice` OOM kills at 11:51, 12:31, 13:58, 15:50. |
| F4 | Leftovers right now | clear | Round 1: 2 checkouts, root disk 143G free. Round 2 (2026-11-30 08:40 +07): 8 `forgent-worktrees/release-check-c-*` checkouts, 8.4G each (about 67G), no process in any (`fuser`), root disk 92G free. All 8 belong to `release run` tickets of head-supervisor-forgent (`.fgos/runtime/head-tickets/supervisor-forgent/`). |
| F9 | A gate dies with its head even without an OOM, and its ticket is never settled | clear (cause of each death not seen) | The 8 tickets of F4 still read `state: running` with no `endedAt`; their runner pids (e.g. 1457976, 1623023, 3969588, 2814626) are gone on the same boot. `journalctl --user` has no OOM line after 2026-11-29 18:30, yet 4 of them died after that (e.g. c-2904426, started 2026-11-30 00:08Z: its log ends with the green suite summary, then nothing). So the head's own run ending (rotation, stop, wake end) also kills the gate, and nothing turns a dead runner's ticket into `runner-gone` until someone reads it. |
| F10 | The supervisor's failed release of 2026-11-29 16:04Z is a different cause | clear, out of scope | Ticket c-420473-1795968267669 log: checks green, then "no local release given; downloading latest release ... fgos-v0.1.0 ... from GitHub", then `git-addon-missing: ... linux-x64 requires components.nativeAddon with git-wal-v1` (apply) and `git-wal-unreadable: incomplete or corrupt operation scan` (rollback). That is a packaging/rollback defect, not disk or memory; it needs its own backlog row (handed to the supervisor, §5). |
| F11 | Tests inside a gate start scopes outside the gate's cgroup | clear | `journalctl --user` 2026-11-29 23:08 +07: during gate c-420473 the suite started many `fgos-run-cmd_*.scope` units via `systemd-run` from the check checkout's own `fgos internal supervise`. Those scopes are siblings in the user manager, not children of the gate, so a gate-scope `MemoryMax` does not count them. |
| F5 | The recipe still writes test temp files to RAM | clear | `release.checks` in `.fgos/config.yaml` lines 404-419 still wrap both checks in `env -u FGOS_STATE_ROOT TMPDIR=/tmp/r`. `/tmp` is tmpfs (16G, RAM). That overrides the disk-backed `TMPDIR=<checkout>/.fgos/runtime/tmp` the run sets since plan 261127-1224, so the wrapper is now a memory cost with no benefit. |
| F6 | No machine-wide limit on concurrent gates | clear | `release.rs` only looks at the merge slot before `apply`; `release check` is documented as able to run beside a release (`docs/platform/run-supervisor/spec.md` line 394). Nothing limits how many gates run at once. |
| F7 | Each checkout builds cold | clear | p-ibbgkehpsx: `npm test` alone 1435 s in a cold checkout; each checkout carries its own cargo `target/`. |
| F8 | A machine-lane primitive already exists | clear | Worker seats take `<lockRoot>/lane/<k>.lock` (holder-lock `lane`, rank 80, freed by the kernel on process death) up to `lanes.ceiling` (`docs/platform/run-supervisor/spec.md` line 190). Reuse candidate for gate admission (design principle 1, one door). |
| G1 {#Q2} | Should gates queue, one (or N) at a time per machine? | settled round 3: D1 | Owner chose A on q-tsonah3u7m (2026-12-01): one gate per machine, ceiling configurable, a waiting gate gets a bounded wait then a named refusal. |
| G2 | Where the gate runs, and who owns its lifetime | provisional, widened round 2 | Round 1 proposal (own memory scope) does not cover F9 or F11. Round 2 proposal: the gate (controller plus checks) runs in its own transient unit under one `fgos-gate.slice` with its own `MemoryMax`, started by the request door and not a child of the head's run, so the head ending does not end the gate and a gate OOM does not kill the head. Scopes the tests start are placed in the same slice (the gate passes the slice to them), so the cap covers them. An OOM settles `checks-failed` with code `check-oom-killed`. |
| G8 | A dead gate's ticket must settle | provisional, new round 2 | Proposal: the reaper of G4 also settles a `running` ticket whose runner is gone (same boot, pid dead) as `runner-gone`, so a reader never sees a stale `running`. Reuses the ticket's recorded runner identity (`host`, `bootId`, `pid`, `startTime`). |
| G3 | Shared build cache in this scope | provisional, narrowed round 3 | Proposal: yes, because it is the disk fix, not polish. Round 3: the land door already builds every candidate into one target, `LAND_CARGO_TARGET` = `.fgos/runtime/land/cargo-target` under the main checkout (`packages/supervision/rust/src/land.rs` lines 30 and 1230-1236; L2). Gate checkouts should build into that same target through the same door (design principle 1), not a second machine target; safe with D1 because cargo locks a target dir. npm cache likewise. Facts phase: confirm the gate's checks do not already pick it up. |
| G4 | Reaping leftovers | provisional | Proposal: each gate, before it makes its checkout, removes `release-check-*` checkouts whose ticket is settled and no live process is in them, through `fgos worktree remove --discard-ignored`; `fgos git recover` does the same. Never hand-rolled `rm` (destructive-cleanup rule). |
| G5 | Debug keep flag | provisional | p-4bz6upn27k asks for "unless a named debug flag keeps it". Proposal: `--keep-checkout` on both verbs; a kept checkout is reaped by G4 after 24 h. |
| G6 | Recipe `TMPDIR=/tmp/r` wrapper | provisional | Remove it (F5). This edits `release.checks`; check whether that path is in `protectedConfigPaths` (if yes, it is a beyond-the-rule item for the planner). |
| L1 | Land/release metric | settled (carried): D2 | ds-e6j4mqobei row T, owner "ok" 2026-11-24 09:33, held three rounds there. |
| L2 | Land target and retry reuse | clear, landed | `b5b2e09e29` (2026-11-27): land commands share one Cargo target; a retry after the remote moved reruns regeneration and gates only when trunk moved a path they name. This is ds-e6j4mqobei option C and the core of option G. Whether the D2 numbers are now met is not measured. |
| L3 | A. Per-step timing of a land | open | ds-e6j4mqobei V1/N6: the land log has no time per regeneration step and per gate. Needed to tell whether D2 is met. Facts phase: check whether `b5b2e09e29`'s phase 3 ("one census scan and measure") already added it. |
| L4 | B. A land that does not change Rust builds nothing | open | Gates and regeneration would use the active release's addon and host when the candidate's Rust input hash equals that release's. Needs a trustworthy input hash; a wrong hash runs old tools on new code. Shares the hash with G. |
| L5 | D. Land gates without sccache | open | ds-e6j4mqobei V2: the machine-wide `rustc-wrapper` (sccache, 8 GiB) hung two builds at once on 2026-11-24; cause never proven. Proposal there: set `RUSTC_WRAPPER=` in the gate's own environment only (no shared config change). Applies to release gates too. |
| L6 | E. CI builds the release, machines download it | open | ds-e6j4mqobei V3/V4: a release is built on each machine after a land; `release.yml` already builds and publishes with `SHA256SUMS` on tag. CI was red for six causes owned by other areas (V4 there). Large, many owners; ordered last by D3. Related: F10 (a downloaded bundle missing the git-wal addon) shows the download path is not yet trustworthy. |
| L7 | F. git-timeout under load (p-7ww4jlg745) | open | ds-e6j4mqobei V5: three lands failed `fast-forward main: git-timeout` at load 10-15 against a fixed 30 s deadline; one `git status` timeout was classed `retryable: false`. The row asks to first say which step waited and how long. |
| L8 | Side tools build the whole workspace | open | ds-e6j4mqobei V6: `plan-contract-check.mjs` in a fresh worktree compiled the whole workspace (4.1 GB) to check one plan file. |
| G7 | Relation to p-qetjbjkmwr (OOM takes down user systemd manager) | provisional: sibling, not in scope | That row covers every heavy run and the watcher's own survival. This discussion fixes the gate's share; p-qetjbjkmwr stays its own row. |

## 4. Quyết định đã chốt

| ID | Decision | Rounds stable | Source |
|---|---|---|---|

| D1 | At most one release gate (`release check` or `release run`) runs per machine at a time; the ceiling is configurable; a gate that cannot get a slot waits a bounded time, then is refused with a named code. | owner answer | q-tsonah3u7m, option A, 2026-12-01 |
| D2 | "Cheap" for land and release (carried from ds-e6j4mqobei D1): a land with no Rust change < 2 min and writes < 0.5 GB; with a Rust change < 5 min and < 1.5 GB; the machine-wide build cache at most about 25 GB, self-pruning, never cleaned by hand; no machine builds a release; no land fails from cache or timeout at load < 8. | 3 (in ds-e6j4mqobei) | owner "ok" 2026-11-24 09:33 |
| D3 | Order of the land track (carried from ds-e6j4mqobei D2): fix the land gate first. A (per-step timing), then B with G (no build when Rust input is unchanged; retry does not redo everything, one shared input hash), then C and D (one target per machine; land gates without sccache). E (CI builds the release) after, CI faults fixed by each area's owner; F follows p-7ww4jlg745. C and part of G have landed (L2). | 2 (in ds-e6j4mqobei) | owner 2026-11-24 14:00 |

Other points get a D-ID only after they hold across more than one round.

## 5. Q&A log

- 2026-11-29 18:25 (shaper, round 1): opened from the owner order stub. Scouted `release.rs`, `head_request.rs`,
  `.fgos/config.yaml`, the run-supervisor spec, `journalctl --user` for today, and the leftover checkouts on disk.
  Recorded F1-F8 and provisional proposals G2-G7. Asked the owner live about G1 (queue gates per machine).
- 2026-11-30 08:45 (shaper, round 2): no owner answer to G1; parked it as q-tsonah3u7m (ref #Q2; #Q1 is the
  supervisor's q-gnb3nojqce). Re-observed disk and tickets: F4 updated, F9-F11 added, G2 widened, G8 added. Read the
  log of the supervisor's failed release (q-gnb3nojqce): the cause is apply/rollback of a downloaded v0.1.0 bundle
  without the git-wal native addon (F10), outside this topic; told the supervisor so it can file a row and answer
  its own question.
- 2026-12-01 (shaper, round 3): owner answered Q2 (q-tsonah3u7m): "A. One gate per machine, configurable" -> D1.
  Secretary relayed an owner order: merge ds-e6j4mqobei into this discussion, no new plan. Folded its goal (§2), its
  settled metric and order (D2, D3), and its open points (L1-L8); added p-vyzy7isj3z and p-7ww4jlg745 to the sources.
  Its own Q&A log stays in its file, which the secretary parks as paused with a pointer here. Found on main that C and
  part of G landed in `b5b2e09e29`; G3 now reuses that land target.

## 6. Thiết kế đã chốt {#design}

Provisional, not settled, except the gate ceiling (D1). A gate runs in three layers, each with one job:

1. **Admission (one door), settled by D1.** Before it makes a checkout, a gate takes a machine-scope gate lane through
   the same holder-lock lane mechanism worker seats use (F8), up to a configured ceiling (default 1). A gate that cannot
   get a lane within its bounded wait is refused with a named code (`gate-lane-busy`) and does not start; the caller's
   ticket says so. The kernel frees the lane if the gate's process dies.
2. **Isolation.** The gate runs in its own transient unit under one `fgos-gate.slice` with its own memory cap, not
   in the requesting head's scope and not ended when that head ends; scopes the tests start join the same slice. A memory kill stops only the checks; the gate's controller survives it, removes the
   checkout, and settles the ticket `checks-failed` with code `check-oom-killed` (this closes p-444wtbb46w's "a code
   naming the real cause"). Temp files go to the checkout's disk-backed `TMPDIR`; the recipe drops its `/tmp/r`
   wrapper.
3. **Footprint.** Checkouts build into the land door's existing shared Cargo target (L2, G3) and share the npm cache, so each checkout is only the source
   tree. Removal happens on every exit path, plus a reaper at the next gate start and in `fgos git recover` for what a
   crashed host left; that reaper also settles a dead runner's `running` ticket as `runner-gone` (G8).
   `--keep-checkout` keeps one for debugging, reaped after 24 h.

A second track comes from the merge with ds-e6j4mqobei and follows D3: land gates and release builds stop rebuilding
the same code (L3-L8), measured by D2. The two tracks meet in one place: the shared Cargo target and the
`RUSTC_WRAPPER=` rule serve both land gates and release gates.

```mermaid
flowchart TD
  A[lead: release check / supervisor: release run] --> L{gate lane free?}
  L -- no, wait ends --> R[ticket refused gate-lane-busy]
  L -- yes --> P[reap settled leftover checkouts]
  P --> C[make check checkout at tip]
  C --> S[run checks in own scope, MemoryMax, shared CARGO_TARGET_DIR]
  S -- exit 0 --> G[green / apply]
  S -- non-zero --> F[checks-failed]
  S -- OOM in check scope --> O[checks-failed: check-oom-killed]
  G --> X[remove checkout]
  F --> X
  O --> X
  X --> T[ticket settled with cause, lane freed]
```

## 7. Danh mục hạng mục / task {#tasks}

Draft, filled once §6 settles.

### Gate admission lane {#task-gate-lane}
Goal: at most `ceiling` gates per machine. §6 layer 1. Sibling of task-check-scope. Draft verify: a test that starts
two gates against a ceiling of 1 and sees the second wait, then refuse `gate-lane-busy`.

### Checks in their own scope {#task-check-scope}
Goal: an OOM in the checks never kills the head. §6 layer 2. Draft verify: a check that allocates past a small cap
settles `check-oom-killed`, the head is alive, and the checkout is gone.

### Shared build cache and reaping {#task-footprint}
Goal: bounded disk. §6 layer 3; absorbs p-ibbgkehpsx and p-4bz6upn27k. Draft verify: after a killed gate, the next
gate start removes the leftover; two sequential gates reuse one target dir (second build measured faster).

### Land and release track (merged from ds-e6j4mqobei, order D3)

1. **A. Per-step timing of a land** {#task-land-step-timing}: the land log records the time of each regeneration
   command and each gate (L3). Small, first, gives real numbers against D2.
2. **B + G. Build nothing when not needed** {#task-land-skip-rebuild}: one trustworthy Rust input hash; a land with
   no Rust change uses the active release's addon and host (L4). The retry half of G landed (L2).
3. **C + D. One target per machine, gates without sccache** {#task-land-shared-target}: C landed (L2); D remains
   (L5), and its target pruning must hold the 25 GB budget of D2.
4. **E. CI builds the release** {#task-ci-builds-release}: after 1-3; each area's owner fixes its CI faults (L6).
5. **F. git-timeout under load** {#task-git-timeout-under-load}: per p-7ww4jlg745, diagnose which step waits before
   any retry or longer deadline (L7).
