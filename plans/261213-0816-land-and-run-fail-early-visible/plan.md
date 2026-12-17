---
contract: plan-v1
title: "Land and run fail early, cheaply and visibly; a head is woken when its ticket settles"
status: done
priority: P0
blockedBy: []
base: 1ab5d85e5abd9b15c1d8043497507714ce87e384
created: 2026-12-13
source:
  - plans/reports/audit-261213-0036-coding-domain-speed-audit.md
  - plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-1-request-transport.md
  - plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-2-land-gate.md
  - p-e5mc27lmev
footprint:
  - plans/261213-0816-land-and-run-fail-early-visible/**
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/run-supervisor/rust/src/ticket_progress.rs
  - packages/run-supervisor/rust/src/head_request_names.rs
  - packages/run-supervisor/rust/src/lib.rs
  - packages/run-supervisor/rust/src/supervise.rs
  - packages/run-supervisor/rust/src/supervise/unix.rs
  - packages/run-supervisor/rust/tests/supervise_crash.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/unit_run_host/host.rs
  - src/session-host/head-request.mjs
  - bin/fgos.mjs
  - test/session-host/head-request.test.mjs
  - core/skills/fgos-lead/SKILL.md
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - .fgos/config.yaml
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/git/spec.md
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
  - changelog.d/261213-0816-land-and-run-fail-early-visible.md
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/unit_run_host/verify.rs
  - packages/execution/engine/src/unit_run/verify.rs
  - packages/supervision/rust/observe-kinds.json
  - packages/execution/engine/src/unit_run/host.rs
lead: head:lead-forgent-261213-0816-land-a-24bb6
host: fg-server2-jdp2bv
---

# Land and run fail early, cheaply and visibly; a head is woken when its ticket settles

Answers root cause G1 of the speed audit (land and run fail late, start cold and throw finished work away) and the
"silent waiter" finding: audit items A3, A6, A7 (land step timing), B1, B2, B3 (wake half, owner decision 3A) and B5.
Backlog row p-e5mc27lmev (the shared-target-under-a-lock option was never timed) is answered by the warm target pool
and its measure (criteria 14 and 15). The owner approved this direction on 2026-12-13, including the first half of decision 3A (the runner wakes the owning
head when its ticket settles); the question default half of 3A belongs to the sibling plan
`261213-0816-fast-lane-and-unblocking`.

Corrections from the synthesis that shape this plan (synthesis section 1.3): main traffic is down to about 20 to 46
commits a day, so per-gate reuse saves less today than audit 2 estimated, and the cold cost of each attempt plus the
environment refusals are the larger part; the per-candidate empty Cargo target was introduced on 2026-12-09 and is the
cold-compile cause; the disk is ext4, so no reflink or copy-on-write clone exists.

## Outcome

- `fgos request result <id> --wait <s>` waits up to 110 s per call and prints one status line on stderr at least every
  10 s (`ticket t1 running 3m12s: land gate "cargo test" (attempt 2)`). A run ticket names its `unitRunId` as soon as
  the unit run takes control; a land ticket names its phase (target wait, candidate, regenerate, gate, slot wait with
  the number of ticketed lands ahead, slot held, pushing, tail). A runner that dies during the wait is reported within
  one 10 s frame. A failed run ticket with exit 11, 13 or 14 carries a code and a message that say why.
- When a ticket settles, its runner sends one wake message to the owning head through the existing mailbox door
  (`fgos mailbox send --wake`). The lead skill's "never end your turn, repeat `--wait 50`, park after 18 waits" rule is
  retired in the same change (L10).
- A passed worker's work is no longer thrown away by its commit step: a transient git error is retried inside the run,
  and a refusing hook keeps the writes in the worktree and names its first error lines. A worker process that dies
  without a report settles its attempt within 60 s of its death, not at the attempt ceiling.
- A branch land fails early and cheaply: a lost race reruns only the gates whose `when` names a moved path (seconds when
  main moved by plans or backlog), the attempt after three lost races holds the slot only for the gates that really
  changed, a land stops retrying after a 15-minute budget, each attempt builds one candidate checkout and regenerates
  once, the candidate compiles into a warm Cargo target from a small locked pool instead of an empty one, and a dirty
  main-checkout overlap or a low disk refuses before any candidate is built. Every land outcome, delivered or refused,
  carries per-step timing of the work outside the merge slot, so the 220 s of a backlog-only branch land becomes
  measurable.

## Acceptance criteria

1. [core] Per-call wait and progress line. A confined `request result <id> --wait 110` on a ticket that stays running
   returns after 110 s (plus at most 2 s) with `state: running`, having sent frames of at most 10 s and printed one
   stderr status line per frame; `--wait 0` and the list form send exactly one frame as today. Owning proof: a test in
   the `mod tests` of `apps/fgos/src/wiring/supervision.rs` with a fake request socket
   (`cargo test -p fgos --bin fgos wiring::supervision::tests::a_confined_request_result`). The unconfined path (`requestResult`) caps at 110 s and calls its status callback every 10 s:
   `node scripts/run-tests.mjs test/session-host/head-request.test.mjs` (phases 2, 3).
2. [core] A running run ticket shows its `unitRunId`, and a running land ticket shows `progress.phase` (one of
   `target-wait`, `candidate`, `regenerate`, `gate`, `slot-wait`, `slot-held`, `pushing`, `tail`), the gate name in
   phase `gate`, and `ahead: N` in phase `slot-wait`. Proofs: the progress door's own tests in
   `packages/run-supervisor/rust/src/ticket_progress.rs` (`cargo test -p fgos-run-supervisor --lib ticket_progress`);
   the view test in `test/session-host/head-request.test.mjs`; the land wiring test named in phase 7 (phases 2, 3, 7).
3. [core] A failed run ticket whose host exit is 11, 13 or 14 has `code` `<outcome>:<reason>` (for example
   `execution-failure:commit-failed:hook-refused`) and a non-empty `message`; no run ticket settles with a bare
   `exit-11`. Proof: `test/session-host/head-request.test.mjs` (phase 3).
4. [core] Wake on settle. When a ticket settles `done` or `failed`, its runner runs exactly one
   `<host> mailbox send --wake --to head:<role> -- <one line naming ticket, verb, state and code>`; a refused or failed
   send is recorded on the ticket as `wake: "refused:<code>"` and never changes `state`. Proof:
   `test/session-host/head-request.test.mjs` with a fake exec port (phase 6).
5. [core] The lead skill no longer tells a lead to hold its turn or park after a wait count:
   `rg -n "Never end your turn|18 waits" core/skills/fgos-lead/SKILL.md` prints nothing, and the step names the wake
   and `--wait 110` instead (phase 6).
6. [core] Keep finished work. A passed producer attempt whose commit fails with a transient git error is committed by
   an in-run retry and the unit passes; a commit refused by a hook leaves the agent's in-scope writes in the worktree,
   ends with reason `commit-failed:hook-refused`, and its result `message` carries the hook's first error lines and the
   commit-only resume argv. Proofs in `packages/execution/engine/tests/unit_run.rs`
   (`cargo test -p fgos-execution-engine --test unit_run commit`) (phase 4).
7. [debt-ok] A hook refusal after a passed producer round gets one bounded feedback attempt of the same seat, carrying
   the hook text as untrusted data, before the unit fails (phase 4; named debt when the seat's next-attempt path cannot
   carry it inside the phase).
8. [core] A worker process that dies mid-attempt without a claim or report settles the attempt as infrastructure
   (`infra-exec-failed` or `infra-no-report`) within 60 s of its death. Proof: a test in
   `packages/run-supervisor/rust/tests/supervise_crash.rs`
   (`cargo test -p fgos-run-supervisor --test supervise_crash`); the cause of the 10 local infrastructure runs is
   classified in `reports/infra-failure-measure.md` (phase 5).
9. [core] Per-gate reuse. A target move that touches only paths outside a gate's `when` (and outside the regeneration's
   `when` and files) reruns only the gates whose `when` matches; a move of only `plans/` or `plans/backlog/` paths
   reruns the plan-contract and citation gates and never the `run-tests` or `cargo test` gate (fixture counts each gate
   run). `moved_tip_in_gated_path_regates_on_new_tip` and `moved_tip_outside_gates_lands_without_regating` are extended
   to own this (`cargo test -p fgos-supervision --test land moved_tip`) (phase 7).
10. [core] The slot-first attempt after three lost races reruns under the slot only the gates invalidated since their
    last pass: `fourth_attempt_gates_under_the_slot_and_lands` is extended with a case where the move touched no gate
    path and no gate runs under the slot (phase 7).
11. [core] Retry budget. A land that keeps losing races refuses `land-retries-exhausted` at the first retry decision
    after 15 minutes from its first attempt (injected clock), and the refusal names the attempt count and each
    attempt's milliseconds. Proof in `packages/supervision/rust/tests/land.rs` (phase 7).
12. [core] Outside-slot timing. Every land outcome carries `outsideSteps: [{name, ms}]` covering at least `sync`,
    `target-wait`, `candidate`, `door-files`, `regenerate`, each gate and `slot-wait`, in run order, summing to at
    most the land's duration; a refused land's answer carries the steps it reached; the Observe `fgos.land.attempt`
    record carries one measure per step. Proofs: `packages/supervision/rust/tests/land.rs` and the wiring test of
    `record_land_attempt` in `apps/fgos/src/wiring/supervision.rs` (phase 7).
13. [core] One candidate checkout per attempt. Door files and regenerated files are written into the attempt's one gate
    candidate (Git port `GateCandidate::apply_files`); the regeneration runs once per attempt; the "regeneration is not
    stable" second run is gone. Proofs: `packages/git/rust/tests/land.rs` (`cargo test -p fgos-git --test land
    gate_candidate`) and a supervision test counting candidate builds and regeneration runs per attempt (phases 1, 8).
14. [core] Warm target pool. A candidate builds into one slot of a fixed pool of Cargo targets under the land target;
    two lands gating at once never hold the same slot; a candidate's checkout is created only after its slot is
    held, so no slot ever holds build output newer than the sources it builds (the 2026-12-09 staleness cause). The
    per-candidate target code (`CANDIDATE_TARGETS`, `CANDIDATE_TARGET_OWNER`, `free_orphaned_candidate_targets`) is
    deleted: `rg -n "CANDIDATE_TARGET_OWNER|free_orphaned_candidate_targets" packages apps` prints nothing.
    `two_land_candidates_gating_at_once_compile_against_different_cargo_targets` is retired; its behaviour (two
    concurrent candidates never share build output) is owned by the pool test that replaces it (phase 8).
15. [debt-ok] Measured: compiling `cargo test -p fgos-supervision -p fgos --no-run` in a fresh candidate checkout into
    a warm pool slot takes at most 60% of the wall time it takes into an empty target, on this machine, written to
    `reports/target-pool-measure.md` (phase 8).
16. [core] Early refusal. A branch land whose landed paths overlap a dirty main-checkout path refuses
    `main-checkout-dirty-overlap` before building any candidate (the fixture asserts no candidate built and no gate
    ran); the free-disk check runs before each attempt's candidate, not only at call start. Proofs in
    `packages/supervision/rust/tests/land.rs` (phase 8).
17. [debt-ok] Measured one week after the release that carries this plan, from Observe `fgos.land.attempt` records on
    this machine: branch-land refusals of the work-wasting classes (`land-regenerate-failed`,
    `main-checkout-dirty-overlap` and `capacity-held` reached after more than 60 s, `land-retries-exhausted`) are under
    10% of branch-land attempts; p50 of a delivered branch land is at most 150 s; the outside-slot steps of a
    backlog-only branch land account for at least 90% of its duration. Written to `reports/land-week-measure.md` by
    whoever closes the debt.
18. [core] The specs state the settled behaviour (supervision "Lead to land", session-host 8.9 `request result` row,
    run-supervisor ticket progress, git gate candidate, runner RUL86 commit keep), one changelog fragment exists, and
    the closing gate shows no new red against the branch point:
    `fgos release check --worktree <integration worktree>` (phase 9).

## Non-goals

- The question-default half of decision 3A, the fast lane, worker sandbox regeneration and widening, and watcher idle
  limits: sibling plan `261213-0816-fast-lane-and-unblocking`. When branches arrive already regenerated (that plan's
  regeneration grant), this plan's single land regeneration finds nothing to change and builds no extra candidate; the
  "regenerate in the branch" half of synthesis item B2 is delivered there, not here.
- Event-store sync, the git ledger, release verify and the full-suite queue: sibling `261213-0816-stop-self-congestion`.
- The test-affected selector, release check selection and concurrency, CI and flaky tests (including
  `packages/run-supervisor/rust/tests/head_request.rs`): sibling `261213-0816-narrow-test-evidence`.
- A gate-result cache keyed by tree hash, copy-on-write targets (ext4 has no reflink), a merge queue, a daemon, and any
  change to `MAX_RETRIES`' meaning or to `--paths` lands' slot-first order.
- Writing progress to main or the event store (tickets are runtime files and stay so).
- A new transport for wake: the mailbox door is reused as is; no new mailbox kind, no new channel.
- Raising the route child bound (`VERB_TIMEOUT`, 60 s) or the client reply timeout (70 s): the client waits longer by
  sending short frames instead (decision below), so no other verb's bound changes.

## Prior art

- **Reused.** The ticket runner `runTicket` and the single-writer ticket rule (`src/session-host/head-request.mjs`); the
  per-request dead-runner settle `settle_dead_tickets` (`packages/run-supervisor/rust/src/head_request.rs`), which
  short frames now run every 10 s instead of once per call; `FGOS_HEAD_TICKET` (`head_request_names.rs`), already read
  by the land refusal record (`apps/fgos/src/wiring/supervision/land_refusal.rs`). The runner-to-mailbox call shape
  `mailbox send --wake --to <role>` already used by `mail_refused_question` (`head_request.rs`) and the watcher's
  `MailboxNotifier` (`packages/supervision/rust/src/notify.rs`). The commit-only resume RUL86 and
  `finish_pending_commit` (`packages/execution/engine/src/unit_run/run.rs`). `run-result`'s infrastructure reasons
  (`packages/run-result/rust/src/lib.rs`). The gate-reuse rule `reusable`, `Gated`, `GatesPassed`, `MAX_RETRIES`, the
  optimistic order of plan 261207-1357, `SlotClock::step` and `tail_steps` (plan 261211 land tail measures), the
  `gate_candidate` builder (plan 261207-1357 phase 1), the dirty-overlap check `dirty_overlap` inside `prepare_land`,
  and the free-disk check `worker_start_hold` already called at the start of `run_land`.
- **What existed before and why it changed.** Plan `261127-1345-land-reuses-gates-across-retries` (done) introduced
  the gate reuse across retries and a shared land Cargo target, after measuring 40 to 60 s of cold build per fresh
  candidate (208 external plus 61 workspace crates). That shared target (`.fgos/runtime/land/cargo-target`) was
  replaced on 2026-12-09 by a private empty target per candidate
  (`plans/261209-0854-land-and-disk-reliability/reports/target-isolation-measure.md`) because two candidates gating
  at once in one target reused each other's newer outputs (cargo freshness is by mtime against the build record). That
  measure timed only `fgos-supervision` (25 s cold against 7 s warm); for the `fgos` app crate the cold cost is
  1 min 43 s to 4 min 29 s per attempt (audit 2). The removal was intended; its cost was not measured for the app crate.
  The pool keeps the isolation (one holder per slot) and removes the cold start. The "regeneration is not stable"
  second run was added with the regeneration; the 2026-12-11 instability it caught was fixed by running `cargo fmt`
  first, and the check gates (`cargo fmt --all --check`, `export-command-selectors --check`) still prove the
  regenerated outputs that matter. The 50 s wait cap exists only to stay under the 60 s route child bound.
- **Missing.** Any progress on a running ticket; any wake when a ticket settles; per-gate reuse; any timing of the work
  outside the slot; an in-run retry of a transient commit error; liveness of the worker process during an attempt (to be
  confirmed by phase 5's measure).

## Decisions taken in planning (inside the approved frame, reported)

- **Longer waits by short frames, not longer bounds.** The confined client (`send_confined`) turns one
  `request result --wait W` into frames of at most 10 s until W (capped at 110 s) runs out or the ticket leaves
  `running`, printing one status line between frames. Each frame reruns `settle_dead_tickets`, which gives the
  mid-wait dead-runner check for free. `VERB_TIMEOUT` (60 s), `REPLY_TIMEOUT` (70 s) and the route's own 50 s cap stay,
  so no other verb's bound moves. 110 s keeps one call under the agent shell tool's 120 s default.
- **Progress is a sidecar written by the host verb, the ticket keeps one writer.** The runner exports
  `FGOS_HEAD_TICKET_PROGRESS=<ticket dir>/<id>.progress`; the host verb under the ticket replaces that file atomically
  through one door, `fgos_run_supervisor::ticket_progress` (new module, run-supervisor crate). Shape, fixed here so
  phases 2, 3 and 7 run in parallel: one JSON object
  `{"at": iso, "since": iso, "phase"?: string, "gate"?: string, "attempt"?: number, "unitRunId"?: string}`, keys
  merged by the single writing process. The file has no `.json` extension, so the ticket list and the dead-ticket scan
  never read it as a ticket. The Node view merges it as `progress`, computes `ahead` for `slot-wait` (other progress
  files under the same `head-tickets/*/` in `slot-wait` with an earlier `since`) and one `status` string that both
  clients print, so the line format has one source.
- **`unitRunId` at run start** is written by the unit-run host port `acquire_unit_control`
  (`apps/fgos/src/wiring/unit_run_host/host.rs`), the first point the id is known and the run is controlled.
- **Wake from the runner, after the final ticket write.** The head reads `done`/`failed` when it wakes. The wake runs
  the host's own `mailbox send --wake` (bounded to 10 s) as one discrete argv; the line carries only the ticket id,
  verb, state and code, never the host's message text (untrusted-input rule). A head that is busy reads the mail at
  its next checkpoint (mailbox spec, `wake`).
- **Pool, not seeding.** Seeding a candidate target by hardlink shares inodes that cargo and rustc may rewrite in
  place, and `cp` of a full target costs about as much as the compile. The pool is two fixed slots
  `.fgos/runtime/land/cargo-target/pool/<k>` (a constant, no config key), each a kernel mutex with one row in
  `packages/holder-lock/contracts/lock-registry.v1.json`, held from before the candidate checkout is created until its
  last gate ends; a fresh checkout's sources are then always newer than every output in the slot, so cargo rebuilds
  the workspace crates whose sources it sees as newer and reuses the dependencies. With both slots held the land waits
  up to `BUSY_CEILING_MS` (15 min), shows `target-wait`, then refuses `land-target-busy` naming the holders. A paths
  land keeps the land target root (it gates in the main checkout, as today).
- **One candidate.** The Git port gains `GateCandidate::apply_files(files)`: write the files into the same checkout and
  make the candidate commit and tree again through the existing builder, with no new worktree.
- **Regenerate once.** The land runs the regeneration once per attempt and applies what it changed in place; the
  second "is it stable" run and its refusal text are deleted.
- **Early refusal by the same checks.** The dirty-overlap check of `prepare_land` becomes one read-only Git function
  that `prepare_land` and the attempt's start both call (one rule, two call sites); the free-disk check is passed into
  the land as a port and called before each attempt's candidate.
- **Per-gate reuse keeps the regeneration rule whole.** A move that matches the regeneration's `when` or a regenerated
  file still drops every passed gate (code moved, so the code gates rerun anyway); otherwise only gates whose `when`
  matches a moved path rerun. Because a gate's `when` now promises what its result depends on, phase 7 audits the
  current gates for reads outside their `when` and widens a `when` in `.fgos/config.yaml` where one is found.
- **Retry budget** is a constant (15 minutes from the first attempt, checked at each retry decision), not a config
  key; `MAX_RETRIES` and `MAX_REREADS` keep their meaning inside it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| request result waits in frames of at most 10 s and prints a status line | run-supervisor/head-request.v1 | client behaviour over the unchanged frame; the `wait` arg keeps its 50 s per-frame cap |
| ticket progress door (`ticket_progress`, `FGOS_HEAD_TICKET_PROGRESS`) | run-supervisor | grows the head-request ticket model; one writer door. at: packages/run-supervisor/rust/src/ticket_progress.rs |
| ticket view `progress`, `ahead`, `status`; run failure code and message; wake on settle | session-host | `runTicket` and `viewOf` of the ticket runner. at: src/session-host/head-request.mjs |
| wake message to the owning head | agent-mailbox | reuses `fgos mailbox send --wake`; no new kind or channel |
| in-run retry of a transient commit error; hook refusal keeps the writes | execution-core | survivor: RUL86 commit-only resume; extends `commit_round`. at: packages/execution/engine/src/unit_run/run.rs |
| worker liveness during an attempt | run-supervisor | uses the process door's liveness judgement (`process` row); no new judge. at: packages/run-supervisor/rust/src/supervise.rs |
| `GateCandidate::apply_files`, read-only dirty-overlap check | git | grows the Land port; one builder. at: packages/git/rust/src/land.rs |
| per-gate reuse, retry budget, outside-slot step timing, land progress port | supervision | survivor: `reusable`, `SlotClock::step`. at: packages/supervision/rust/src/land.rs |
| warm Cargo target pool for land candidates | supervision | survivor: pool slots; retired: `CANDIDATE_TARGETS`, `CANDIDATE_TARGET_OWNER`, `free_orphaned_candidate_targets` in packages/supervision/rust/src/land.rs. at: packages/supervision/rust/src/land.rs |
| pool slot lock row | holder-lock | one row in the lock registry contract |
| lead step: end the turn and be woken, `--wait 110` | supervision | survivor: the request-result step of `core/skills/fgos-lead/SKILL.md`; retired: the hold-the-turn and 18-wait park rule |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Git: one gate candidate updated in place; read-only dirty-overlap check](phase-01-git-candidate-in-place.md) | - | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs | 1 | done |
| 2 | [Ticket progress door, short-frame confined wait, unit run id at start](phase-02-ticket-progress-door.md) | - | packages/run-supervisor/rust/src/ticket_progress.rs, packages/run-supervisor/rust/src/head_request_names.rs, packages/run-supervisor/rust/src/lib.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/unit_run_host/host.rs | 1 | done |
| 3 | [Ticket view: 110 s wait, status line, progress, run failure message](phase-03-ticket-view.md) | - | src/session-host/head-request.mjs, bin/fgos.mjs, test/session-host/head-request.test.mjs | 1 | done |
| 4 | [Keep a passed worker's work when its commit fails](phase-04-keep-passed-work.md) | - | packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/tests/unit_run.rs, `packages/execution/engine/src/unit_run/host.rs` | 1 | done |
| 5 | [A dead worker settles its attempt early](phase-05-dead-worker-early.md) | - | packages/run-supervisor/rust/src/supervise.rs, packages/run-supervisor/rust/src/supervise/unix.rs, packages/run-supervisor/rust/tests/supervise_crash.rs, plans/261213-0816-land-and-run-fail-early-visible/reports/infra-failure-measure.md | 1 | done |
| 6 | [Wake the owning head on settle; retire the lead's polling rule](phase-06-wake-on-settle.md) | 3 | src/session-host/head-request.mjs, test/session-host/head-request.test.mjs, core/skills/fgos-lead/SKILL.md | 2 | done |
| 7 | [Land: step timing, progress, per-gate reuse, retry budget](phase-07-land-reuse-and-timing.md) | 2 | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/supervision.rs, .fgos/config.yaml, `apps/fgos/src/wiring/unit_run_host/verify.rs`, `packages/execution/engine/src/unit_run/verify.rs`, `packages/execution/engine/tests/unit_run.rs`, `packages/supervision/rust/observe-kinds.json` | 2 | done |
| 8 | [Land: one candidate, regenerate once, warm target pool, early refusal](phase-08-land-cheap-attempt.md) | 1, 7 | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/supervision.rs, packages/holder-lock/contracts/lock-registry.v1.json, plans/261213-0816-land-and-run-fail-early-visible/reports/target-pool-measure.md, `packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`, `apps/fgos/src/wiring/worktree.rs` | 3 | done |
| 9 | [Integration: specs, changelog, closing gate](phase-09-integration.md) | 4, 5, 6, 8 | docs/platform/supervision/spec.md, docs/platform/session-host/spec.md, docs/platform/run-supervisor/spec.md, docs/platform/git/spec.md, docs/platform/runner/subcomponents/h-6979005beaf7/spec.md, changelog.d/261213-0816-land-and-run-fail-early-visible.md, plans/261213-0816-land-and-run-fail-early-visible/reports/closing.md | 4 | done |

Phase 6 was `draft` until the owner answered q-trjgk3ikyk (A) on 2026-12-13; every phase may start once its dependencies are done.

Layering and hot files: the Git port (1) lands before the land use case that calls it (8); the progress door (2) lands
before the land wiring that writes through it (7). `packages/supervision/rust/src/land.rs`, its test and
`apps/fgos/src/wiring/supervision.rs` have one writer per wave (2 in wave 1, 7 in wave 2, 8 in wave 3).
`src/session-host/head-request.mjs` has one writer per wave (3, then 6). Specs and the changelog have one writer, the
integration phase, which writes them from the landed code. The generated skill copies (`plugins/fgOS/skills/**`,
`.claude/skills/**`, `.agents/skills/**`) are rebuilt at land by `land.regenerate`, so phase 6 edits only the source.

Plan-contract reading: required keys and sections are present; each phase sits in a later wave than its dependencies;
phases sharing a wave have disjoint footprints (`fgos resource-check --plan` and
`node scripts/plan-contract-check.mjs --plan`, results in the planner's report).

**Capabilities.** Phases 1 to 8 are `code:implement`; phase 9 is `code:test`. No executor, provider or model is named.

**Impact analysis.** Each code phase asks `fgos dispatch decide --for impact-analysis --json` first and, when the
posture is full, runs GitNexus `impact` upstream on the symbols it changes (named in each phase file), with an `rg`
cross-check of callers: `land.rs` (both crates), `head_request.rs` and `run.rs` are large files where indexing has
gaps.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| footprint referee against the other active plans, before each wave starts | fgos resource-check --portfolio --plan plans/261213-0816-land-and-run-fail-early-visible | lead |
| closing gate on the integrated tree (phase 9) | fgos release check --worktree <integration worktree> | lead |
| ask for one quiet window for the pool compile measure (phase 8, criterion 15) | fgos supervisor raise --kind coordination-help --ref plan:261213-0816-land-and-run-fail-early-visible --reason "quiet window: cold vs warm-pool candidate compile measure, about 15 minutes" | lead |

### Cleanup
Standing rule. The per-candidate target directories left under `.fgos/runtime/land/cargo-target/candidates/` after
phase 8 lands are removed by the existing disk trim of the land target (`trim_land_target`), never by hand
(destructive-cleanup rule).

### Beyond the rule
| item | question |
|---|---|
| The ticket runner wakes the owning head through the mailbox when its ticket settles, and the lead skill drops the hold-the-turn rule (owner decision 3A, wake half; phase 6) | q-trjgk3ikyk (question input at `reports/question-1.json`; the owner chose A in chat on 2026-12-13, to be recorded in the store) |

### Split
Parallel by layer and by hot file: five independent wave-1 phases (Git port, progress door, ticket view, run commit,
worker liveness), then the land use case in two serial phases because they share `land.rs`, then one integration
phase. No staged compatibility release: every change is internal to the land door, the ticket runner or the unit run;
the reverse path is `git revert` of the phase commits in reverse wave order, and nothing outside the repository holds
new state (tickets and progress files are runtime files; pool slots are rebuildable build output).

## Owner questions


Answered by the owner on 2026-12-13: q-trjgk3ikyk A (runner mails the owning head on settle; phase 6 goes ahead).
- q-trjgk3ikyk: "Wake a lead by mailbox when its ticket settles, and drop the hold-the-turn rule?" Input:
  `reports/question-1.json` (five parts, recommended A, default A). Recorded by the lead or secretary with
  `fgos questions ask --input plans/261213-0816-land-and-run-fail-early-visible/reports/question-1.json`; the owner
  already chose A in chat on 2026-12-13, so the answer is expected at once. Only phase 6 waits on it.

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| A reused gate's result depended on a path outside its `when` (for example a test that reads `docs/` or `plans/`), so per-gate reuse lands a tree that gate never saw | high | phase 7 step 2 audits every `land.gates` command for reads outside its `when` and widens the `when`; the regeneration rule still drops every gate on a code move; criterion 9's fixture |
| A wake mail is lost or the head is not woken (busy, unknown state, untested CLI version), so a lead that ended its turn sleeps | medium | the mailbox delivery report is recorded on the ticket (`wake`); the watcher's idle-head wake stays the net (its limits are the sibling fast-lane plan's); the skill still allows `--wait 110` inside a turn |
| A ticket runner that dies is no longer noticed while its head sleeps (no `request result` call runs the settle) | medium | the head is woken by the watcher's idle check and its first `request result` settles the ticket `runner-gone`; recorded in phase 9's closing report as a watch item, not a new mechanism |
| A pool slot holds outputs newer than a candidate's sources (staleness of 2026-12-09) | high | phase 8's ordering proof: the checkout is created only after the slot is held, and a slot is held by one candidate at a time |
| Two pool slots make concurrent lands wait for each other | low | 77% of the time one code land is open, 16% two (audit 2 §3); `target-wait` shows in the ticket; the wait is bounded and named |
| Dropping the second regeneration run lands a non-fixed-point regeneration | low | the check gates (`cargo fmt --all --check`, `export-command-selectors --check`) still run on the candidate; a later land regenerates again |
| The in-run commit retry masks a real git fault | low | only transient causes retry (lock contention, timeout), at most twice; every other cause fails as today with its reason |
| Sibling overlap: `core/skills/fgos-lead/SKILL.md` is also edited by `261213-0816-fast-lane-and-unblocking` | medium | this plan owns only the request-result and polling paragraph (step 3 of the run loop and the `--wait 50` mentions in the refusal table); the other plan owns the rest; conflicts are met at land and merged, never rebased |
| Sibling overlap: `.fgos/config.yaml` is edited by all three siblings (event-store interval, release check concurrency, watcher idle limits) | medium | this plan edits only `land.gates[*].when` (phase 7); the referee reports the overlap as advice; merge at land |
| Sibling overlap: `src/session-host/head-request.mjs` may be touched by the fast lane through the lead door; `apps/fgos/src/wiring/supervision.rs` may be touched by stop-self-congestion | medium | named here so each lead checks `fgos resource-check --portfolio` before its wave and merges the trunk into its branch before land |
| Sibling overlap: flaky `head_request` tests belong to `261213-0816-narrow-test-evidence` | low | this plan does not edit `packages/run-supervisor/rust/tests/head_request.rs`; its proofs live in the files named above |

Rollback: `git revert` the phase commits in reverse wave order (9, 8, 7 and 6, then 5 to 1). Reverting phase 8 brings
back the per-candidate empty target and the double regeneration; reverting phase 6 restores the polling rule and
stops the wake. Nothing outside the repository changes; leftover `*.progress` files and pool slots are runtime output
that the disk trim and ticket pruning remove.

## Outstanding questions

None. q-w5f2isp5lu (which paths rerun the two land test gates) was answered A on 2026-12-16; the owner applied
`reports/land-gates-when.patch`, landed as 4c6aadfd1c.
