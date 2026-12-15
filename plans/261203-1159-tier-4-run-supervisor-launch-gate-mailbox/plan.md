---
contract: plan-v1
title: "Tier 4 closes: trust edits take their lock, the gate's limits measure what they say, a dead runner's ticket settles when read, the mailbox takes head facts from Identity, one assignment-layout door sits at T4, the run-supervisor Node twins retire, and the tier-4 model rows say what the code is"
description: "Step 5, tier 4, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of the T4-agent-runtime components (run-supervisor, launch-gate, agent-mailbox) that no other plan owns, re-checked on main 2026-12-03 at cc491b3018. Phases 1-4 share no file with running tiers 2 and 3; phases 5-9 hold on them."
status: done
priority: P2
blockedBy: []
base: 01e4084f92c740b0b027db20ed9ecc53ec129042
keepOpen:
  - p-gu5u2zrj35
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-4.md
  - plans/standing-orders.md
  - p-dlnzf4fqru
  - p-sksopwqyto
  - p-3jtwwzchjl
  - p-gao5iqcu7j
  - p-5igcekysul
  - p-2pbdhviq6w
  - p-l46j4fsbcd
  - p-gu5u2zrj35
  - p-uojivokdqy
  - p-ldgg5up76w
  - p-o6iyixwaeo
created: 2026-12-03
footprint:
  - plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox/**
  - packages/run-supervisor/rust/src/controller/trust_store.rs
  - packages/run-supervisor/rust/tests/controller_trust_store.rs
  - packages/run-supervisor/rust/src/controller/launch.rs
  - packages/run-supervisor/rust/src/supervise.rs
  - packages/run-supervisor/rust/src/lanes.rs
  - packages/run-supervisor/rust/src/gate.rs
  - packages/run-supervisor/contracts/controller/launch.v1.json
  - packages/run-supervisor/rust/tests/lanes.rs
  - packages/run-supervisor/rust/tests/controller_launch.rs
  - packages/run-supervisor/rust/tests/gate_ceiling.rs
  - packages/run-supervisor/rust/tests/supervise_lifecycle.rs
  - packages/run-supervisor/rust/tests/fixtures/**
  - packages/mailbox/rust/core/src/ack.rs
  - packages/mailbox/rust/core/src/notices.rs
  - packages/mailbox/rust/core/src/policy.rs
  - packages/mailbox/rust/core/src/sweep.rs
  - packages/mailbox/rust/core/src/frame.rs
  - packages/mailbox/rust/core/tests/remote.rs
  - packages/mailbox/rust/core/tests/snapshot.rs
  - packages/mailbox/rust/store/src/adapters/claude_head.rs
  - packages/mailbox/rust/store/src/adapters/version.rs
  - packages/mailbox/rust/store/src/head.rs
  - packages/mailbox/rust/store/src/hook/resolve.rs
  - packages/mailbox/rust/store/tests/head_finder.rs
  - packages/mailbox/rust/store/tests/head.rs
  - packages/mailbox/rust/store/tests/verbs.rs
  - packages/mailbox/rust/store/tests/nudge_typed.rs
  - packages/mailbox/contracts/adapters.v1.json
  - apps/fgos/src/wiring/mailbox_identity.rs
  - packages/identity/rust/src/cli_dirs.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - src/session-host/head-request.mjs
  - packages/run-supervisor/rust/src/assignment_layout.rs
  - packages/run-supervisor/rust/src/lib.rs
  - packages/run-supervisor/rust/src/controller/adopt_scan.rs
  - packages/run-supervisor/rust/tests/controller_sweep.rs
  - packages/execution/rust/src/lib.rs
  - packages/execution/rust/src/assignment_layout.rs
  - packages/execution/engine/src/assignment/mod.rs
  - packages/execution/engine/tests/assignment.rs
  - apps/fgos/src/wiring/run_dirs.rs
  - apps/fgos/src/wiring/dispatch_subs/observe.rs
  - packages/execution/node-addon/src/execution.rs
  - packages/run-result/rust/Cargo.toml
  - packages/run-result/rust/src/lib.rs
  - packages/run-result/rust/tests/layout_fixture.rs
  - packages/component-authority/model/doors/list-run-directories.yaml
  - Cargo.lock
  - src/run-supervisor/cancel-registry.mjs
  - src/run-supervisor/runtime-dir.mjs
  - src/session-host/head-start.mjs
  - src/session-host/head-stop.mjs
  - src/runner/dispatch/confinement/drivers/bwrap.mjs
  - src/runner/dispatch/confinement/resources.mjs
  - src/native/execution-door.mjs
  - test/run-supervisor/cancel-registry.test.mjs
  - test/run-supervisor/runtime-dir.test.mjs
  - test/suite-baseline.json
  - test/node-files-baseline.txt
  - test/golden-recorders/run-supervisor-controller.recorder.mjs
  - packages/run-supervisor/contracts/controller/runtime-dir.v1.json
  - packages/component-authority/model/doors/process-facts-proc.yaml
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - docs/platform/run-supervisor/spec.md
  - docs/platform/agent-mailbox/spec.md
  - plans/backlog/p-dlnzf4fqru-*.md
  - plans/backlog/p-sksopwqyto-*.md
  - plans/backlog/p-3jtwwzchjl-*.md
  - plans/backlog/p-gao5iqcu7j-*.md
  - plans/backlog/p-5igcekysul-*.md
  - plans/backlog/p-2pbdhviq6w-*.md
  - plans/backlog/p-l46j4fsbcd-*.md
  - plans/backlog/p-gu5u2zrj35-*.md
  - plans/backlog/p-uojivokdqy-*.md
  - plans/backlog/p-ldgg5up76w-*.md
  - plans/backlog/p-o6iyixwaeo-*.md
  - packages/execution/engine/tests/settlement.rs
  - packages/mailbox/rust/core/src/delivery.rs
  - packages/mailbox/rust/store/src/nudge.rs
  - test/session-host/head-request.test.mjs
  - packages/mailbox/rust/store/src/adapters/mod.rs
  - docs/platform/component-boundary.md
  - packages/mailbox/rust/store/tests/nudge.rs
  - test/architecture.test.mjs
  - packages/run-supervisor/rust/src/controller/mod.rs
  - packages/run-supervisor/rust/src/controller/cancel.rs
  - packages/component-authority/model/doors/execution-s-node-seam.yaml
  - packages/component-authority/model/doors/node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml
  - docs/platform/README.md
  - docs/platform/agent-confinement/spec.md
  - docs/platform/runner/spec.md
  - docs/platform/architecture-map.md
  - docs/platform/system-overview/spec.md
lead: head:lead-forgent-261203-1159-tier-4-b567c
host: fg-server2-jdp2bv
---

# Tier 4 closes: locked trust edits, honest gate limits, settled tickets, Identity head facts, one layout door, no Node twins

This is step 5, tier 4, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-03,
with tier 2 (`261203-0800`) nearly done and tier 3 (`261203-0930`) running. Tier 4 is the stack value
`T4-agent-runtime`: `run-supervisor`, `launch-gate` and `agent-mailbox` (`components.yaml`, `layers.yaml:54-55`).

**Scope.** Every open backlog row whose code change sits in those components, crossed with `scan-tier-4.md` and
re-checked on main at `cc491b3018` (2026-12-03). Eleven of the scan's rows are done or dropped since. Two rows filed on 2026-12-03 join at the supervisor's request (option A): p-ldgg5up76w (same cause as p-3jtwwzchjl, seen with deepseek behind pi) and p-o6iyixwaeo (area packaging-distribution, but the orphan comes from the run-supervisor release ticket runner in `head_request.rs`). Option A of the
standing order (`plans/standing-orders.md`, 2026-12-02 17:45) assigns no row to tier 4: its two rows are git
(`p-rx55njw5fq`, in tier 2) and supervision (`p-x27xexadzk`). Scan defects: D1 and D6 are fixed in the model
(`a6b3605d22`, `1e7860f76e`) but the mailbox spec still says "planned" (`agent-mailbox/spec.md:10,171`); D4 is half
fixed (code paths in, docs directories and 17 stale `contracts.yaml` notes still out); D2, D3, D5 and D7 are open.
Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-hrdctochba, p-v5on3imj3d, p-fb2xkcrnky, p-444wtbb46w, p-vwaujnak4j, p-uqanurjt42, p-j34i2oxhkr, p-lerdf5mjjp, p-nl4upzcvyh, p-fuys25q5fm, p-fazk3xuzie | already `done` or dropped |
| p-gfdhojihyf (session write runs the checks that own the path) | the write door already runs every `land.gates` entry whose `when` matches (`session_write_publish.rs:11`); the fix is one new gate under `land`, a `protectedConfigPaths` key (`head-permissions.v1.json:11`). Beyond the rule, so its own owner question; the closing report hands it to the secretary with the exact gate |
| p-nxr47yacrc, p-s2x6ejt575, p-wwegrs5c6e | owned by draft plan `261117-0831` (frame reword, zombie fix, V7n flake), which works in the frozen frame and the live-confined script |
| p-whvn2fgyep (mailbox latency and loss) | the fix site is unknown until measured; the measurement belongs with `261117-0831`'s re-measure |
| p-6rkfzc5n6i, p-irt4weqipe | live reruns when every head is idle: operations, not code, the supervisor's |
| p-1837c4c7 | execution-core (T5) |
| p-aotskcx4ys (quota quarantine ignores the reset time) | added 2026-12-03; area runner, but the quarantine lives in `packages/execution/engine/src/accounts/` (execution-core, T5) and `src/runner/dispatch/provider-capacity.mjs` (runner, T8). Tier 5 takes it |
| p-qo6dsjzbfu, p-a5m3ezs4v4 (supervision) | added 2026-12-03; supervision is `T8-delivery` in the model (`src/portfolio/`, `packages/supervision/`; fix sites `apps/fgos/src/wiring/supervision.rs` and the widen door), so tier 8 under option A. p-qo6dsjzbfu is worked around by Hold lines meanwhile |
| stale mailbox draft plans (`261023-0013`, `261024-2124`, `261030-0323`, `261109-1147`, `261027-1205`, `261023-0049`, `261023-1411`) and their branches | step-0 cleanup, the supervisor's (`cleanup-list.md`) |

## Outcome

1. **Trust edits take their lock.** Codex and agy trust seeds and removals take the `agent-trust-store` lock and
   refuse `store-busy` the way `seed_trust` does (p-dlnzf4fqru).
2. **The gate's limits measure what they say.** The hard ceiling counts only the lane wait a run really spent; the
   output limit counts the run's real output, not the `thinking_delta` events pi streams for a reasoning executor
   (gpt, deepseek and any other behind pi), so a failover onto a reasoning executor no longer closes a unit with no
   edits (p-sksopwqyto, p-3jtwwzchjl, p-ldgg5up76w).
3. **An ack watch names its recipient.** `AckWatch` and `Notice` carry an optional `to_label` that old records read
   without (p-gao5iqcu7j).
4. **The mailbox takes head facts from Identity.** The Claude session file is read once, by Identity, with its
   `version`; the own-suffix rule has one home (p-5igcekysul).
5. **A dead runner's ticket settles when read.** `request result` judges a `running` ticket of any verb and writes
   `failed`/`runner-gone` when its runner is dead; settling a release ticket stops its check children and removes
   its release-check worktree, so no orphan suite holds the machine test queue; the flaky head-request test's cause
   is proven and fixed, not retried (p-2pbdhviq6w, p-o6iyixwaeo, p-l46j4fsbcd).
6. **pi and omp heads report a version.** The mailbox's version source covers pi and omp and their typed nudges
   (p-gu5u2zrj35).
7. **One assignment-layout door at T4.** The run-directory listing moves from `fgos-execution` (T5) into
   run-supervisor; `adopt_scan.rs`, run-result and the T5 callers use it; the two hand-written walks are deleted
   (p-uojivokdqy).
8. **The run-supervisor Node twins retire.** `cancel-registry.mjs` and `runtime-dir.mjs` are deleted; their callers
   use the Rust controller through the native door (scan D2, code part).
9. **Tier-4 model rows and specs say what the code is.** launch-gate's paths hold `gate.rs`, `go_pipe.rs` and
   `go_channel.rs`; the two docs directories are in their components' paths; `contracts.yaml` drops its 17 stale
   run-supervisor notes; run-supervisor `owns` names the head-request route; the run-supervisor spec stops saying
   Node where Rust runs; the mailbox spec drops "planned" and `codex_head.rs` (D1 rest, D2 spec, D3, D4, D5, D7).

## Acceptance criteria

1. [core] A test in `tests/controller_trust_store.rs` holds the lock and shows each of the four codex/agy edits
   refused `store-busy` with the store unchanged; `cargo test -p fgos-run-supervisor` passes.
2. [core] A `tests/lanes.rs` or `tests/controller_launch.rs` test shows a run that waited less than its lane budget
   gets a hard ceiling that adds only the wait spent; a test fed a pi stream fixture with many `thinking_delta` lines
   under the byte limit of real output is not stopped `output-limit`, and one over it is; `cargo test -p
   fgos-run-supervisor` passes.
3. [core] `core/tests/remote.rs` shows `to_label` carried on a remote ack watch and its notice; `core/tests/snapshot.rs`
   reads a record written without it; `cargo test -p fgos-mailbox-core` passes.
4. [core] `rg -n 'fn read_session_file|fn own_suffix_of' packages/mailbox apps/fgos/src/wiring/mailbox_identity.rs`
   finds at most one own-suffix rule and no second session-file parser; `version.rs` reads the version from
   Identity's session record; `cargo test -p fgos-mailbox -p fgos-identity -p fgos` passes.
5. [core] A `tests/head_request.rs` test writes a non-release `running` ticket with a dead pid and `request result`
   returns and stores `failed`/`runner-gone`; a test kills a release ticket's runner while its check child runs and
   shows that settling leaves no live check process, no test-queue hold and no release-check worktree; the flaky
   test's cause is written in the phase report with its proof
   and the test passes 20 runs in a row under `cargo test` with the workspace's default parallelism; no retry is
   added.
6. [core] `version.rs` returns a version for a pi and an omp head from their recorded process facts; `adapters.v1.json`
   has `typedNudges` entries for pi and omp; `cargo test -p fgos-mailbox` passes.
7. [debt-ok] Live proof: `mailbox --wake` types into a live pi or omp head with its version named. Run when the
   machine offers such a head; a missing one is named debt with what blocked it.
8. [core] `rg -n 'fn walk_assignments|fn scan_assignment_runs' packages/run-result` and the hand walk in
   `adopt_scan.rs` are gone; `fgos-run-supervisor` exports the listing and `fgos-execution` no longer defines it;
   `list-run-directories.yaml` names no debt; `cargo test --workspace` passes.
9. [core] `src/run-supervisor/cancel-registry.mjs` and `runtime-dir.mjs` are deleted and `test/node-files-baseline.txt`
   shrinks by two; `node --test test/session-host/ test/run-supervisor/` passes (the bwrap
   driver's own test, `bwrap-driver.test.mjs`, is there).
10. [core] `node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs` passes; `contracts.yaml` has no
    "path prefix did not cover" note for a `packages/run-supervisor/contracts/` file; `rg -n 'codex_head|planned and
    does not exist' docs/platform/agent-mailbox/spec.md` and `rg -n 'cancel-registry.mjs|runtime-dir.mjs|Node payload'
    docs/platform/run-supervisor/spec.md` find nothing stale.
11. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report.
    `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree <integration
    worktree>`).

## Non-goals

- Every item in the table above.
- New Node files. New code is Rust; `test/node-files-baseline.txt` only shrinks.
- Moving `packages/execution/contracts/assignment/` with the code: the contracts stay where their vector tests read
  them unless phase 7 shows a test cannot reach them, and then the move is a widen.
- Changing the pi adapter in `packages/agent-protocol` (tier-3 phase 6 holds it). If phase 2 shows the count needs
  the adapter, the lead widens the phase after tier-3 phase 6 lands.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Lock on codex/agy trust edits | run-supervisor | survivor: the `seed_trust` lock body, made one helper the five edits share |
| Lane-wait give-back on the hard ceiling | launch-gate | survivor: `lanes.rs` `unused_wait` and `give_back`; retired: the unconditional add of `lane_wait_ms` |
| Real-output measure | launch-gate | survivor: the capture tail `supervise.rs` already judges; retired: the raw sum of capture file sizes |
| `to_label` on ack watch | agent-mailbox | survivor: `AckWatch`/`Notice`, serde-default |
| Claude session version | identity | survivor: `cli_dirs.rs` `ClaudeSession` gains `version`; retired: `read_session_file` and `claude_session_version` in the mailbox, one of the two own-suffix rules |
| Ticket settle on read | run-supervisor | survivor: `ticket_runner_verdict` and `write_ticket`; retired: Node `viewOf` computing a state it never stores |
| Stop a settled release ticket's children | run-supervisor | survivor: the process door's group stop (`fgos-process`) and `reap_release_checkouts`' worktree removal; no second killer |
| Assignment-layout door | run-supervisor | survivor: `assignment_layout.rs` (moved from `fgos-execution`); retired: `adopt_scan.rs` and run-result hand walks |
| Cancel and runtime-dir from Node | run-supervisor | survivor: `controller/cancel.rs`, `controller/runtime_dir.rs` through the native door; retired: the two Node twins |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Trust edits take their lock](phase-01-trust-edits-take-the-lock.md) | - | packages/run-supervisor/rust/src/controller/trust_store.rs, packages/run-supervisor/rust/tests/controller_trust_store.rs, `packages/execution/engine/tests/settlement.rs` | 1 | done |
| 2 | [The gate's limits measure what they say](phase-02-gate-limits-measure-what-they-say.md) | - | packages/run-supervisor/rust/src/controller/launch.rs, packages/run-supervisor/rust/src/supervise.rs, packages/run-supervisor/rust/src/lanes.rs, packages/run-supervisor/rust/src/gate.rs, packages/run-supervisor/contracts/controller/launch.v1.json, packages/run-supervisor/rust/tests/lanes.rs, packages/run-supervisor/rust/tests/controller_launch.rs, packages/run-supervisor/rust/tests/gate_ceiling.rs, packages/run-supervisor/rust/tests/supervise_lifecycle.rs, packages/run-supervisor/rust/tests/fixtures/** | 1 | done |
| 3 | [An ack watch names its recipient](phase-03-ack-watch-names-its-recipient.md) | - | packages/mailbox/rust/core/src/ack.rs, packages/mailbox/rust/core/src/notices.rs, packages/mailbox/rust/core/src/policy.rs, packages/mailbox/rust/core/src/sweep.rs, packages/mailbox/rust/core/src/frame.rs, packages/mailbox/rust/core/tests/remote.rs, packages/mailbox/rust/core/tests/snapshot.rs, `packages/mailbox/rust/core/src/delivery.rs` | 1 | done |
| 4 | [The mailbox takes head facts from Identity](phase-04-mailbox-head-facts-from-identity.md) | - | packages/mailbox/rust/store/src/adapters/claude_head.rs, packages/mailbox/rust/store/src/adapters/version.rs, packages/mailbox/rust/store/src/head.rs, packages/mailbox/rust/store/src/hook/resolve.rs, packages/mailbox/rust/store/tests/head_finder.rs, packages/mailbox/rust/store/tests/head.rs, packages/mailbox/rust/store/tests/verbs.rs, apps/fgos/src/wiring/mailbox_identity.rs, packages/identity/rust/src/cli_dirs.rs, `packages/mailbox/rust/store/src/nudge.rs` | 1 | done |
| 5 | [A dead runner's ticket settles when read](phase-05-dead-runner-ticket-settles.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, src/session-host/head-request.mjs, `test/session-host/head-request.test.mjs` | 2 | done |
| 6 | [pi and omp heads report a version](phase-06-pi-omp-version-source.md) | 4 | packages/mailbox/rust/store/src/adapters/version.rs, packages/mailbox/contracts/adapters.v1.json, packages/mailbox/rust/store/tests/verbs.rs, packages/mailbox/rust/store/tests/nudge_typed.rs, `packages/mailbox/rust/store/src/adapters/mod.rs`, `packages/mailbox/rust/store/tests/nudge.rs` | 2 | done |
| 7 | [One assignment-layout door at T4](phase-07-one-assignment-layout-door.md) | - | packages/run-supervisor/rust/src/assignment_layout.rs, packages/run-supervisor/rust/src/lib.rs, packages/run-supervisor/rust/src/controller/adopt_scan.rs, packages/run-supervisor/rust/tests/controller_sweep.rs, packages/execution/rust/src/lib.rs, packages/execution/rust/src/assignment_layout.rs, packages/execution/engine/src/assignment/mod.rs, packages/execution/engine/tests/assignment.rs, apps/fgos/src/wiring/run_dirs.rs, apps/fgos/src/wiring/dispatch_subs/observe.rs, packages/execution/node-addon/src/execution.rs, packages/run-result/rust/Cargo.toml, packages/run-result/rust/src/lib.rs, packages/run-result/rust/tests/layout_fixture.rs, packages/component-authority/model/doors/list-run-directories.yaml, Cargo.lock, `docs/platform/component-boundary.md`, `test/architecture.test.mjs` | 2 | done |
| 8 | [The run-supervisor Node twins retire](phase-08-node-twins-retire.md) | 7 | src/run-supervisor/cancel-registry.mjs, src/run-supervisor/runtime-dir.mjs, src/session-host/head-start.mjs, src/session-host/head-stop.mjs, src/runner/dispatch/confinement/drivers/bwrap.mjs, src/runner/dispatch/confinement/resources.mjs, src/native/execution-door.mjs, packages/execution/node-addon/src/execution.rs, test/run-supervisor/cancel-registry.test.mjs, test/run-supervisor/runtime-dir.test.mjs, test/suite-baseline.json, test/node-files-baseline.txt, test/golden-recorders/run-supervisor-controller.recorder.mjs, packages/run-supervisor/contracts/controller/runtime-dir.v1.json, packages/component-authority/model/doors/process-facts-proc.yaml, `packages/run-supervisor/rust/src/controller/mod.rs`, `packages/run-supervisor/rust/src/controller/cancel.rs`, `packages/component-authority/model/doors/execution-s-node-seam.yaml`, `packages/component-authority/model/doors/node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml` | 3 | done |
| 9 | [Tier-4 model rows and specs](phase-09-model-rows-and-specs.md) | 1, 2, 3, 4, 5, 6, 7, 8 | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, docs/platform/run-supervisor/spec.md, docs/platform/agent-mailbox/spec.md, `docs/platform/README.md`, `docs/platform/agent-confinement/spec.md`, `docs/platform/runner/spec.md`, `docs/platform/component-boundary.md`, `docs/platform/architecture-map.md`, `docs/platform/system-overview/spec.md` | 4 | done |
| 10 | [Integrate, gate, close the rows](phase-10-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9 | plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox/reports/**, plans/backlog/p-dlnzf4fqru-*.md, plans/backlog/p-sksopwqyto-*.md, plans/backlog/p-3jtwwzchjl-*.md, plans/backlog/p-gao5iqcu7j-*.md, plans/backlog/p-5igcekysul-*.md, plans/backlog/p-2pbdhviq6w-*.md, plans/backlog/p-l46j4fsbcd-*.md, plans/backlog/p-gu5u2zrj35-*.md, plans/backlog/p-uojivokdqy-*.md, plans/backlog/p-ldgg5up76w-*.md, plans/backlog/p-o6iyixwaeo-*.md | 5 | done |

Wave 1 phases (1-4) share no file and may run at once. Phase 6 follows phase 4 (`version.rs`, `verbs.rs`). Phase 8
follows phase 7 (both edit the addon's `execution.rs`). Phase 9 rewrites the specs once the code is final.
No phase edits a run-supervisor or mailbox spec before phase 9. Waves state only what may run together; the lead
starts no more phases at once than the machine's capacity allows (one release gate per machine). Capabilities:
phases 1-9 `code:implement`, phase 10 `code:test`.

**Dependence on tiers 2 and 3.** Phases 1-4 do not depend on either: they share no file with any phase of
`261203-0800` or `261203-0930` not yet done (checked against both phase tables and their widen commits up to
`cc491b3018`). So the supervisor may admit this plan into tier 2's slot now. Four phases hold, each written as
`draft` with a Hold line (not parked, p-qo6dsjzbfu); the lead lifts each with a land that sets its row to `ready`:
- Phase 5 shares `head_request.rs` with tier-3 phase 9. It lifts once tier-3 phase 9 has landed.
- Phase 6 shared `adapters.v1.json` and `nudge_typed.rs` with tier-3 phase 6, which landed at `2692fc0206`
  before this plan went ready; it now waits only on phase 4.
- Phase 7 edits the addon that tier-2 phase 13 moves to `packages/execution/node-addon/`, a door row under its
  `doors/**`, and `Cargo.lock`. It lifts once `261203-0800` is `done`.
- Phase 8 edits the same addon and `head-start.mjs` (tier-3 phase 9). It lifts once `261203-0800` is `done` and
  tier-3 phase 9 has landed.
- Phase 9 shares `components.yaml` with tier-2 phase 13 and tier-3 phase 10, and `contracts.yaml` with tier-3 phases
  3 and 10. It lifts once `261203-0930` is `done` (which itself waits for tier 2).

Phase 10 closes the tier only after all of them, so tier 4 is checked after tiers 2 and 3 close (D4).

Checked: `node scripts/plan-contract-check.mjs --plan plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox`
and `fgos resource-check --plan plans/261203-1159-tier-4-run-supervisor-launch-gate-mailbox`.

Prior art reused: the `seed_trust` lock and its `store-busy` refusal; `lanes.rs` `unused_wait`/`give_back`; the
release-ticket reap (`03b1aafaa7`) and its `ticket_runner_verdict`; Identity's `cli_dirs` session reader;
`assignment_layout.rs` as it is (moved, not rewritten), and its door row that already names this row in
`retiredBy`; the host `cancel` op behind `executionOp('cancel')`. Missing and added: a `version` field on Identity's
Claude session record, one addon export for the runtime directory, and a recorded pi stream fixture.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change, and no `protectedConfigPaths` key: the one row that needs one
(p-gfdhojihyf, a `land` gate) is left out above and handed to the secretary. Phase 7 moves a module between existing
crates and adds no component; phase 8 deletes Node code and adds one addon export for an existing Rust function.
Every step reverts with its merge.

### Split

Parallel phases by file boundary, landed as one plan. The four phases that touch no running tier's file can run
now; the four that do hold on a named landing rather than blocking the plan. One big step per phase, not staged
releases: each change is internal (no state outside the repository is written; the settle-on-read writes a ticket
the reap already writes for release tickets), so the reverse path is a revert of the merge.

## Owner questions

None. p-gfdhojihyf needs an owner answer for a `land` gate; it stays its own row, and the closing report gives the
secretary the exact gate (`node scripts/check-decision-citation-drift.mjs` with `when: plans/backlog/**, docs/**`)
with its reason and benefit (RUL104).

## Risks and rollback

- **Settle-on-read races a live runner.** The verdict is `ticket_runner_verdict`, the one the reap uses (pid plus
  start time); a live runner is never settled. Phase 5's test covers a live and a dead pid.
- **The new output measure lets a runaway run go longer.** The limit still applies to real output; phase 2 keeps
  the byte limit and proves a run over it still stops.
- **Moving the layout door breaks a T5 caller.** `fgos-execution` re-exports or its callers move in the same phase;
  `cargo test --workspace` and the addon's Node tests gate it.
- **Async cancel in `head-start.mjs`.** The native `cancel` op is async; phase 8 awaits it where `requestCancel` was
  called and keeps the head tests asserting what they assert.
- **Held phases.** If tier 2 or 3 stalls, phases 1-4 still land; held phases wait and the closing report names the
  wait. Nothing is half-done on main.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
