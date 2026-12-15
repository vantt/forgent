---
contract: plan-v1
title: "No head and no lane waits on something the system can do itself: the next planner opens by itself, a shaper records its own question, a review unit raises its own finding, a read shows one pane, an urgent item skips a busy lead"
status: done
lead: head:lead-forgent-261208-1813-no-wai-29c80
priority: P1
blockedBy:
  - 261207-1719-speed-stability-umbrella
footprint:
  - plans/261208-1813-no-waiting-on-people/**
  - packages/supervision/rust/src/standing_order_source.rs
  - packages/supervision/rust/src/lib.rs
  - packages/supervision/rust/src/sources.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/standing_order_source.rs
  - packages/supervision/rust/tests/sources.rs
  - packages/supervision/rust/tests/wake.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/src/routing.rs
  - core/config-standard/watcher.yaml
  - core/config-schema/watcher.schema.yaml
  - .fgos/config.yaml
  - core/watcher/briefs/periodic-review.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-shaping/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-shaping/SKILL.md
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/src/permissions.rs
  - packages/session-host/rust/tests/permissions.rs
  - packages/session-host/rust/tests/forwarder.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/questions/rust/src/refcheck.rs
  - packages/questions/rust/tests/**
  - apps/fgos/tests/questions_head.rs
  - src/session-host/head-plan.mjs
  - test/session-host/head-plan.test.mjs
  - packages/event-store/rust/src/layout.rs
  - packages/event-store/rust/tests/**
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/event-store/spec.md
  - changelog.d/261208-1813-no-waiting-*.md
  - plans/backlog/p-x27xexadzk-*.md
  - plans/backlog/p-u45wrvmnre-*.md
  - plans/backlog/p-a6uqmeqbvs-*.md
  - plans/backlog/p-6ock5utzfd-*.md
  - plans/backlog/p-k264v7n6an-*.md
  - plans/backlog/p-jeiiqpugwc-*.md
  - packages/questions/rust/src/usecase.rs
  - apps/fgos/src/wiring/head_questions.rs
  - .agents/skills/fgos-shaping/SKILL.md
  - .agents/skills/fgos-supervisor/SKILL.md
  - packages/event-store/rust/src/seal.rs
  - packages/event-store/rust/src/diagnostics.rs
  - packages/git/contracts/mutation-census.v1.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - docs/platform/component-boundary.md
  - docs/platform/README.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/workflow/spec.md
  - docs/platform/architecture-map.md
  - .fgos/instructions/effective/rules.json
  - plans/discussions/ds-y7ux45gnzk-no-waiting-probe/DISCUSSION.md
base: 3a0c45b5e7a426d76ea084ed7b97d3ecae5b30c5
keepOpen:
  - p-jeiiqpugwc
source:
  - p-x27xexadzk
  - p-u45wrvmnre
  - p-a6uqmeqbvs
  - p-6ock5utzfd
  - p-k264v7n6an
  - p-jeiiqpugwc
created: 2026-12-08
---

# No head and no lane waits on something the system can do itself

> **HANDOFF, read first (owner order 2026-12-08):** this plan is already implemented on fg-server; do NOT redo or re-plan phases 1, 2, 3, 4, 6, 7, 8. The work is on `origin/no-waiting-on-people` (tip 23e66c6f6b). Read `plans/261208-1813-no-waiting-on-people/reports/handoff-to-land-machine.md` on that branch first. Only the missing part is yours: create a worktree from that branch; merge `origin/main` (never rebase; the plan overlaps `head_request.rs` and `wiring/supervision.rs` with other plans); regenerate the skill mirrors in `plugins/` and `.agents/skills/` (`npm run build:skills` failed on the worker machine with rule-owner-unknown) and the mutation census; `fgos supervisor widen` for the files outside the footprint of phases 3 and 7; phases 5 and 9: `fgos release check --worktree <path>`, rc A and rc B through the plan host steps, the live proofs, closing.md; then close the six backlog rows and the plan in one land. Free at least 20 GiB of disk before a gate or the land is held.

Answers six backlog rows, all one defect: a head or a lane stops and waits for a person (or for a push by another
head) to do a step the system already knows how to do. The rows are named in `source:`. No discussion exists; the
direction is the product priority "Release con nguoi" (AGENTS.md, product-priority-order, priority 2) and each row's
own "Done when". `base` is the tip of main when this draft was written; the plan's admission resets it.

## Outcome

One release closes it, built in two milestones (cut line below):

- **M1 (rc A): nobody waits for a push.** On a plan-done or lane-free tick the next unplanned step of the newest
  standing order gets its planner started by the keeper, at most two lanes, with no supervisor wake and no human
  (p-x27xexadzk). A confined shaper records an owner question, writes and lands its own discussion branch and mails
  Miu and the supervisor through one working path, and a failed door raises a visible incident instead of silence
  (p-a6uqmeqbvs, p-6ock5utzfd). `fgos session read <role>` returns only that role's pane (p-jeiiqpugwc).
- **M2 (rc B): findings and urgent work do not stall.** A confined periodic review unit reads the supervision queue
  and plans and delivers each finding to the queue; read-only event-store verbs run on a read-only mount
  (p-k264v7n6an). An urgent item is never handed to a busy lead, in code (p-u45wrvmnre).

**Cut line.** Six rows touching the keeper, the head request socket, the terminal read and the review unit make this
the widest plan on the board. One rc would carry six independent behaviours at once, so a failure in the last would
hold back the first (cost of being wrong). M1 holds the rows with the largest human-wait cost and files disjoint
from M2's; M2 starts only after M1's rc is built and M1's live proofs are recorded, because the review unit's fix
rewrites `routing.rs` and `supervision.rs` after M1's phases wrote them. If the owner prefers one rc, drop phase 5
and the M2 wait; nothing else changes.

## Acceptance criteria

1. [core] On a plan-done or lane-free tick with a newest standing order whose next unplanned step names a planner
   input (settled discussion, ready backlog row or draft plan) and fewer than two leads and planners live, the keeper
   starts exactly one planner for it with no supervisor wake; at the cap, with the step already planned, with a live
   planner for the item, or with no step left it starts none and says why. Owning proof: new tests in
   `packages/supervision/rust/tests/standing_order_source.rs`; one wiring proof in
   `apps/fgos/tests/supervision_verbs.rs` (phase 1).
2. [core] `reports/shaper-refusals.md` shows the real refusal for each of a confined shaper's four acts (record a
   question, write its discussion file, land its branch, mail Miu and the supervisor), reproduced through the request
   socket with the shaper persona, and lists what plan `261130-0840-confined-heads-use-write-doors` and row
   p-nnaksnxtwu already delivered, so phase 3 subtracts it (phase 2).
3. [core] One test from a confined shaper's request socket in `packages/run-supervisor/rust/tests/head_request.rs`
   records an owner question, lands its own discussion branch and sends mail to Miu and the supervisor; a failure of
   any of the three raises one incident event naming the door and the refusal, never silence
   (`apps/fgos/tests/questions_head.rs` for the question door itself) (phase 3).
4. [core] `fgos session read <role>` of a role in a two-pane test returns the text of that role's pane only; if a seat
   really writes into another pane, the seat placement is fixed and the same test shows no cross-pane output. Test in
   `apps/fgos/tests/supervision_verbs.rs` (phase 4).
5. [core] A confined periodic review unit reads `supervisor plans` and `supervisor queue` and delivers each finding to
   the supervision queue; an undeliverable finding settles the unit `blocked`; `events status` and `events export`
   run under read-only confinement. Owning proofs: `packages/supervision/rust/tests/watcher.rs` (delivery),
   `packages/event-store/rust/tests/` (read-only mount) (phases 6, 7).
6. [core] A wake or keeper decision never gives an urgent item to a lead whose pane is `Busy`; it takes the next idle
   holder, a free lane, or waits for the lane. Owning proof in `packages/supervision/rust/tests/wake.rs` (phase 8).
   If phase 8's first step finds no code path that hands an item to a lead, the row closes with the recorded
   evidence and a test that pins the guard that exists.
7. [debt-ok] The urgent item's definition beyond plan priority `P0` (for example a `coordination-chore`) is recorded
   in `reports/urgent-definition.md` with the guard that enforces it; a wider definition than `P0` is named debt
   (phase 8).
8. [core] After rc A is built and staged, one live run shows the next planner opened by a plan closing (event ids and
   the planner's handle in `reports/live-m1.md`) and a confined shaper recording a real question (`fgos questions`
   shows its id); after rc B, one periodic review run raises a finding that appears in `fgos supervisor queue`
   (`reports/live-m2.md`) (phases 5, 9).
9. [core] `npm test`, `cargo test --workspace` and `fgos release check --worktree <path>` pass on the integrated tree
   at each milestone close (phases 5, 9).
10. [core] Each of the six rows closes with its fixing commit cited in the closing land, or is named debt in
    `reports/closing.md` with the remainder (phase 9).

## Non-goals

A new mechanism, store, persona or door (RUL104, L10): every behaviour extends a door named in the Authority map.
Changing the cap of two running plans, `supervisor.maxLeads` or the product priority order. Choosing the standing
order's contents (the secretary writes them; nobody here edits `plans/standing-orders.md`). The yield design rejected
in the stop-and-wake plan (`261129-0719-stop-wake-never-fire`: a lead's yield frees no lane); it is not rebuilt. The
claude-side trust entry of the composed run home is touched only if phase 6 proves it still writes none and no other
plan owns it. Edits to any other plan or backlog row: row closes are done by phase 9's closing land, and
`plans/backlog.md` is regenerated, never hand-edited.

## Prior art (reused and missing)

- **Standing order (p-x27xexadzk).** Skill text landed in `807e6267fa` ("supervisor fills a freed lane from the
  standing order"): an LLM supervisor, when woken by `plan-done` or `lane-freed`, reads the newest dated section and
  starts the planner. Reused: that selection rule (a step is planned when a plan's `source:` names it or its row is
  `done`; cap = min(`maxLeads`, 2) by `lead_load`). Missing: nothing in code runs it, and it depends on the
  supervisor being woken and alive, which is the waiting the row names (2026-11-30 22:34 to 12-01 08:30). The keeper
  already starts a planner with no wake for a settled discussion (`7ad8424d5a`, `discussion_source.rs`,
  `sources::Discussions`); the standing order becomes one more source of the same shape (add through the door). The
  extension points are `Source` in `sources.rs` and the config key `watcher.schedulingSources` (default `plans`,
  `workflow-cases`, `questions`, `discussions`).
- **Urgent yield (p-u45wrvmnre).** Built and not delivered in plan `261129-0719` phase 6 (branch
  `stop-wake-never-fire/p06`, `27f1659314`, kept as evidence): the premise failed, a lead's yield frees no lane
  (supervision spec decision history, 2026-11-30). Reused: admission already gives a freed lane to the `P0` plan
  first, and the `Activity` (`Idle`/`Busy`) port of `wake.rs`. Missing: the guard in code; the rule lives only as
  skill text ("An urgent item is never given to a busy lead; it waits for a free lane").
- **Shaper (p-a6uqmeqbvs, p-6ock5utzfd).** Delivered by plan `261130-0840-confined-heads-use-write-doors` (done) and
  row p-nnaksnxtwu (done): the permission table decides the confined route; the `shaper` row grants `mailbox send`,
  `session save` (native), `land` (only its own `discussion/<dir>` branch) and `request result`, with writes
  `plans/discussions`; every head inherits `questions ask|ack|cancel` and `supervisor raise --kind coordination-help`;
  `questions answer` is denied to the shaper; branch-only discussions resolve from the branch tip (`head-plan.mjs`).
  Not delivered (phase 2's reproduction decides, nothing is assumed): the shaper recording the owner's answer to its
  own discussion's question (the table denies it), a proven mail path to Miu (`head:secretary-*`), a visible
  incident when a door refuses, and one test from a confined shaper. The rows' `discussion-not-found`, `bad-args` on
  `--footprint` and untracked `.fgos/installation` refusals of 2026-11-29 may already be fixed.
- **Review unit (p-k264v7n6an).** The confined worker route `worker_door` in `apps/fgos/src/routing.rs` sends
  `supervisor plans|queue|raise` to the window frame, which needs `FGOS_HEAD_REQUEST_SOCKET`, which a unit lacks
  (`head_client.rs`, `request-socket-unavailable`); the event store takes `locks/event-append.lock` for every verb
  (`packages/event-store/rust/src/layout.rs`). The brief `core/watcher/briefs/periodic-review.md` already demands
  delivery with `supervisor raise` and a `blocked` claim on failure. Missing: a delivery route for a unit and a read
  path that takes no append lock; the 12-07 note on the row names a composed-home trust gap on the claude executor
  that plan `261205-1653-stabilize-unit-runs-release-and-heads` (done) did not close; phase 6 reproduces it.
- **Session read (p-jeiiqpugwc).** `read_session` in `apps/fgos/src/wiring/supervision.rs` resolves the target
  through Identity to one terminal key and reads `read_recent` of that key. Missing: a test that two panes stay
  apart (the existing test reads one scene with no terminal host).

## Decisions taken in planning (inside the approved frame, reported)

- **The review unit's delivery route is chosen by phase 6's measurement; default: the watcher.** The unit has no
  write grant by design. By default the watcher, which already publishes the unit's report and records completion
  (`watcher.rs`, `StartReview`, `ports.queue.raise`), raises the findings the unit lists in its result claim, and the
  read verbs run as read-only window calls. If phase 6 shows a confined unit can hold a request socket with a
  read-only table row at lower cost, that row replaces the default; either way one route is built, not both.
- **Urgent means plan priority `P0`** (the only signal admission reads; stop-and-wake D4), widened only with
  evidence (criterion 7).
- **The standing-order source counts caps from the plans read, not by hand:** `leadsLive` through `lead_load`, plus
  live planners of Identity.
- **Order against the umbrella plan.** `261207-1719-speed-stability-umbrella` edited
  `packages/supervision/rust/src/wake.rs` (its phase 13) and `packages/run-supervisor/rust/src/head_request.rs`
  (its phases 9 and 12), and is not closed. Its landed phases are on main; this plan waits for its close
  (`blockedBy`) so these files carry its changes and the rc it builds. The running plan
  `261208-1033-full-gate-green-under-load` and the draft `261208-1153-*` plans also list `head_request.rs` and
  `apps/fgos/src/wiring/supervision.rs`: that overlap is advice, met at land; phases 3, 4 and 7 write those files.
- **Changelog.** Each code phase writes its own fragment `changelog.d/261208-1813-no-waiting-<slug>.md`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| a `standing-orders` scheduling source: the next unplanned step of the newest order as one standing planner record | supervision | one more `Source` of the keeper, same shape as `Discussions`; reuses `lead_load` for the cap; no new store. survivor: supervision; retired: the skill-text-only rule in `core/skills/fgos-supervisor/SKILL.md` ("Standing order: the next step's planner") becomes a pointer to the source |
| shaper grant to record the owner's answer of its own discussion's question, and a visible incident for a refused door | session-host/head-permissions.v1 | a table row and policy edit of the existing `shaper` persona; no new persona or verb |
| question and answer ownership by the shaper's own discussion ref | questions | extends `refcheck.rs`; no second validator |
| confined review unit reads the queue and delivers findings | supervision | extends the existing watcher review port (`StartReview`) and the brief; no new executor |
| read-only event-store verbs take no append lock | event-store | the existing read path of `layout.rs`; correction, not a new reader |
| `session read` reads exactly one resolved pane | session-host | correction of `read_session`; resolution stays Identity's |
| urgent item skips a `Busy` lead | supervision | a guard in the existing admission/keeper decision using the existing `Activity` port |

No `declare:` row: nothing new is created.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Standing-order source starts the next planner](phase-01-standing-order-source.md) | - | packages/supervision/rust/src/standing_order_source.rs, packages/supervision/rust/src/lib.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/tests/standing_order_source.rs, packages/supervision/rust/tests/sources.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/watcher.yaml, core/config-schema/watcher.schema.yaml, .fgos/config.yaml, core/skills/fgos-supervisor/SKILL.md, plugins/fgOS/skills/fgos-supervisor/SKILL.md, docs/platform/supervision/spec.md, changelog.d/261208-1813-no-waiting-standing-order.md, `.agents/skills/fgos-supervisor/SKILL.md` | 1 | done |
| 2 | [Shaper: reproduce the real refusals](phase-02-shaper-reproduce.md) | - | plans/261208-1813-no-waiting-on-people/reports/shaper-refusals.md | 1 | done |
| 6 | [Review unit: reproduce the real refusals](phase-06-review-unit-reproduce.md) | - | plans/261208-1813-no-waiting-on-people/reports/review-unit-refusals.md | 1 | done |
| 3 | [Shaper: one working path for question, files, land and mail](phase-03-shaper-path.md) | 2 | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/src/permissions.rs, packages/session-host/rust/tests/permissions.rs, packages/session-host/rust/tests/forwarder.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/questions/rust/src/refcheck.rs, packages/questions/rust/tests/**, apps/fgos/tests/questions_head.rs, src/session-host/head-plan.mjs, test/session-host/head-plan.test.mjs, core/skills/fgos-shaping/SKILL.md, plugins/fgOS/skills/fgos-shaping/SKILL.md, docs/platform/session-host/spec.md, docs/platform/questions/spec.md, changelog.d/261208-1813-no-waiting-shaper.md, `packages/questions/rust/src/usecase.rs`, `apps/fgos/src/wiring/head_questions.rs`, `.agents/skills/fgos-shaping/SKILL.md` | 2 | done |
| 4 | [Session read returns one pane](phase-04-session-read-one-pane.md) | 1 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, changelog.d/261208-1813-no-waiting-session-read.md | 2 | done |
| 5 | [M1 close and rc A](phase-05-m1-close-rc-a.md) | 1, 3, 4 | plans/261208-1813-no-waiting-on-people/reports/live-m1.md, `packages/git/contracts/mutation-census.v1.json`, `packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`, `.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`, `.fgos/instructions/effective/rules.json`, `AGENTS.md`, `docs/platform/component-boundary.md`, `docs/platform/README.md`, `docs/platform/governance.md`, `docs/platform/system-overview/spec.md`, `docs/platform/observe/spec.md`, `docs/platform/workflow/spec.md`, `docs/platform/architecture-map.md`, `plans/discussions/ds-y7ux45gnzk-no-waiting-probe/DISCUSSION.md` | 3 | done |
| 7 | [Review unit delivers findings; read-only verbs under read-only confinement](phase-07-review-unit-delivery.md) | 5, 6 | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, apps/fgos/src/routing.rs, apps/fgos/src/wiring/supervision.rs, packages/event-store/rust/src/layout.rs, packages/event-store/rust/tests/**, core/watcher/briefs/periodic-review.md, docs/platform/event-store/spec.md, changelog.d/261208-1813-no-waiting-review-unit.md, `packages/event-store/rust/src/seal.rs`, `packages/event-store/rust/src/diagnostics.rs` | 4 | done |
| 8 | [Urgent item skips a busy lead](phase-08-urgent-skips-busy-lead.md) | 5 | packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/src/sources.rs, docs/platform/supervision/spec.md, plans/261208-1813-no-waiting-on-people/reports/urgent-definition.md, changelog.d/261208-1813-no-waiting-urgent.md | 4 | done |
| 9 | [M2 close, rc B and plan close](phase-09-m2-close-rc-b.md) | 7, 8 | plans/261208-1813-no-waiting-on-people/reports/live-m2.md, plans/261208-1813-no-waiting-on-people/reports/closing.md, plans/backlog/p-x27xexadzk-*.md, plans/backlog/p-u45wrvmnre-*.md, plans/backlog/p-a6uqmeqbvs-*.md, plans/backlog/p-6ock5utzfd-*.md, plans/backlog/p-k264v7n6an-*.md, plans/backlog/p-jeiiqpugwc-*.md | 5 | done |

Milestones: M1 = waves 1-3, M2 = waves 4-5. Phases 2 and 6 are read-only reproductions and run in wave 1 beside
phase 1, so their reports are in hand before the fix phases start. Phase 4 follows phase 1 (same
`apps/fgos/src/wiring/supervision.rs` and `supervision_verbs.rs`); phase 7 follows phase 4 for the same two files;
phases 7 and 8 share no file. Hot files: `docs/platform/supervision/spec.md` (phase 1 wave 1, phase 8 wave 4),
`core/skills/fgos-supervisor/SKILL.md` (phase 1 only), `apps/fgos/src/wiring/supervision.rs` (phases 1, 4, 7 in waves
1, 2, 4), `packages/supervision/rust/src/sources.rs` (phase 1 wave 1, phase 8 wave 4): one writer per wave.

Overlap against other plans (judged by `fgos resource-check --portfolio --plan plans/261208-1813-no-waiting-on-people`,
advice only): the umbrella (ordered by `blockedBy`), `261208-1033-full-gate-green-under-load` (running:
`head_request.rs`, `supervision.rs`) and `261208-1153-land-gate-blockers-group1` (draft, same two files).

Plan-contract reading: required keys and sections are present; every phase sits in a later wave than its
dependencies; phases in one wave have disjoint footprints (`node scripts/plan-contract-check.mjs --plan` and
`fgos resource-check --plan`).

**Capabilities.** Phases 1, 3, 4, 7, 8 are `code:implement`; phases 2 and 6 are read-only (`code:review`); phases 5
and 9 are `code:test`. No executor, provider or model is named.

**Impact analysis.** Each code phase runs `fgos dispatch decide --for impact-analysis --json` and, when GitNexus is
full, `impact` upstream on the symbols it changes (`read_session`, `worker_door`, `lead_load`, `Discussions`,
`decide` in `permissions.rs`), with an `rg` cross-check of callers; large files (`head_request.rs`, `supervision.rs`)
are cross-checked by `rg` regardless. The blast radius goes in the phase's closing note.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree at M1 and M2 close (phases 5, 9) | fgos release check --worktree <integration worktree> | lead |
| ask for rc A and rc B built and staged by the manual route (standing orders 2026-12-06 07:22, 2026-12-07 10:40) | fgos supervisor raise --kind coordination-help --ref plan:261208-1813-no-waiting-on-people --reason "<rc A or rc B: tip sha, release check ticket>" | lead |
| live proof of a confined shaper: start one on a throwaway discussion and have it record a question | fgos session start shaper --name no-waiting-probe | supervisor |
| live proof of the review unit: one review run after rc B | fgos supervisor raise --kind coordination-help --ref plan:261208-1813-no-waiting-on-people --reason "start one periodic review run on rc B and report its findings on the queue" | lead |
| record a footprint widen for a path a reproduction phase names | fgos supervisor widen 261208-1813-no-waiting-on-people --phase <id> --path <path> --criterion <n> | lead |
| close the plan's rows | fgos land --paths plans/backlog/<row>-*.md plans/261208-1813-no-waiting-on-people/plan.md --message "<closing>" | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Parallel phases inside each milestone and two staged releases, because heads run the activated release so a fix
helps only after its rc, and the review unit's fix rewrites files M1 touches; each phase is one step whose reverse
path is `git revert` of its commit and touches no outside state before it lands.

## Owner questions

None. Priority is settled by the product priority order; the definition of urgent and the review unit's delivery
route are decided in "Decisions taken in planning" and reported.

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| The standing-order source starts a planner twice (a restart or two machines) | high | phase 1's tests: an already-live planner, a claim held by another machine (`held-claimed`, `held-other-machine`) and a restart tick each start none; the start goes through the one claim door the discussion source uses |
| It starts a plan over the cap of two | high | the cap uses `lead_load` plus live planners; test at the cap |
| A shaper's `questions answer` grant lets a head decide for the owner | high | the row records only what the owner typed in the shaper's own pane for a question of its own `ds-` ref (refcheck); phase 3 asserts a foreign-ref answer is refused |
| A review unit raises duplicate or hostile findings | medium | the watcher raises through the existing queue (deduplicated by event id), caps the count and treats claim text as untrusted data (untrusted-input rule) |
| Read-only event verbs that skip the append lock read a torn tail | medium | phase 7 reads through the existing sealed-reader path and its test appends during a read |
| `session read` is correct and the mixed screen has another cause (reused terminal pane ids) | medium | phase 4 proves the two-pane case; if it passes, its report names where the text came from and the phase fixes the seat placement |
| A busy-lead guard holds a P0 plan forever | medium | the test covers wait-for-lane and next-idle-holder; the guard never holds a plan an idle holder can take |

Rollback: each phase is one commit on main; `git revert` it. An rc is rolled back by activating the previous release
through lead:SUPERVISOR (fgctl), as for any rc.

## Outstanding questions

None
