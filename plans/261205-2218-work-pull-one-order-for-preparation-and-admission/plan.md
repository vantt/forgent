---
contract: plan-v1
title: "Work pull: one machine-computed order for preparing backlog items and admitting ready plans, gated by the item's ceiling and the referee's portfolio verdict"
status: ready
priority: P1
blockedBy:
  - 261125-2137-domain-agnostic-item-component
  - 261205-1429-workflow-chaining-by-declared-artifacts
base: f8070aa28752c9706f9e8bd0ad1726dcf5c7b892
footprint:
  - plans/261205-2218-work-pull-one-order-for-preparation-and-admission/**
  - packages/supervision/rust/**
  - packages/supervision/contracts/**
  - apps/fgos/src/wiring/resource_check.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - Cargo.lock
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - core/skills/_shared/plan-contract.md
  - core/skills/fgos-supervisor/**
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - docs/platform/supervision/spec.md
  - docs/platform/resource-referee/spec.md
  - docs/decisions/index.md
  - changelog.d/*
  - packages/resource-referee/rust/**
  - packages/resource-referee/contracts/resource-referee.v1.json
source:
  - plans/discussions/ds-ipvis4jkpc-work-pull/DISCUSSION.md
  - p-xz3rns7o52
created: 2026-12-05
lead: head:lead-forgent-261205-2218-work-p-73e4d
host: fg-server2-jdp2bv
---

# Work pull: one order for preparation and admission

Answers `ds-ipvis4jkpc` (work pull, set C of the split of `ds-3in4yb5thk`), settled by the owner 2026-12-05
(round 9, "ok A chốt"). Every choice below cites the D-id it honors, from that discussion unless another is
named. None is reopened.

## Outcome

One place decides what runs next, in two halves of one pull that the supervisor runs on each wake (D12):

- **Admission** of `ready` plans (D14, D15, D17, D20, D21): a plan is admitted only when its item's `ceiling`
  is Execute or later, the referee's portfolio verdict accepts it, its `host` fits, and the capacity read
  has room. A reject names its finding. Overlap is reported and never holds a plan.
- **Preparation pull** (D16): with the room left after admission, the top item in pull order whose ceiling
  is Plan or later and that has no `ready` or running plan gets its next-stage head, through set B's seam.

Both halves use one order, computed at pull time and never stored (D19, D20; ds-3in4yb5thk D4 as amended):
owner P0 first (its dependencies inherited), then flow-blockers that the machine derives from the item graph
and the incident queue, then the owner's goal order, then unblockers inside a goal, then a stated tie-break,
with one slot kept for goal-less items (ds-3in4yb5thk D6). The pull reports every jump. It raises one
deduplicated owner notice when the owner's order fights the graph or a flow-blocker waits (D19), and one
batched question when the goal list is unhealthy (D18). Cross-plan conflicts have one door: one shared
function in `supervision` turns the portfolio into referee units. Admission, `fgos resource-check
--portfolio` and `scripts/plan-contract-check.mjs` all reach the same verdict through it (D3, D4, D15).
`frontier.mjs`, `priority-formula.mjs` and `rankImpact` are retired (done by harden-next-round, see the re-plan).

## Re-plan 2026-12-17 (base f8070aa287)

Re-planned on main after harden-next-round (all Node payload deleted, Work layer deleted) and plan
`261205-1429-workflow-chaining-by-declared-artifacts` (the seam, cut 1: admission starts no lead, the keeper starts it;
`sources::Discussions` deleted) landed. Facts checked against main:

| Phase | Verdict | Evidence |
|---|---|---|
| 1-3 | done, unchanged | `73430a3daa`, `3ad8597c6f` and the phase reports |
| 4 | still needed, no longer held | set A is done: `fgos-work-item` has the view and the queries (`goals`, `top_unblock`, `what_if`, item `ceiling`, `goal`, `priority`, `links.depends_on`). Supervision (T8, use-case) depends on `fgos-work-item` (T8, domain): inward, same tier. |
| 5 | still needed, footprint grows | `order()` and the `originFloor` key are still on main, and the wiring reads them too (`apps/fgos/src/wiring/supervision.rs` `origin_floor`, `HostPortfolio::read_with_refusals`). No live item carries a `ceiling` today (checked 2026-12-17 on the items the active plans name), so the cutover also sets ceiling `execute` on each resolved item that has none (D17's intent: every plan admittable today stays so). |
| 6 | still needed, retargeted onto the seam | Workflow chaining feeds the seam ready plans and settled discussions only and leaves "bare items, open discussions" to this plan (its deviation 4). The keeper starts records in record order under `caps.starts`, read after admission, so the preparation pull is: feed the seam in pull order, gated by ceiling `plan`. |
| 7 | **done by harden-next-round** | `src/` and `bin/` are gone: `ff458fddbb` deleted `priority-formula.mjs`, `c59e306753` (harden 5m) deleted `frontier.mjs` and `impact.mjs` with their tests. Criterion 8's checks hold on main; nothing is left to do. |
| 8, 9 | still needed | retargeted to what phases 4-6 build. |

Decided in the re-plan (reported, not asked):

- **Fast-lane plans keep their door.** A `lane: fast` plan is admitted by the owner-invoked `fgos supervisor fast-lane`
  door; the ceiling hold applies to the wake's admission of normal plans only. The owner's call is the commitment.
- **Notices go through the supervision queue, the questions through the supervisor.** The wake runs in the watcher
  process, which has no head Identity to ask as. Synthesising an asker would be a new trust boundary, so the wake
  raises one deduplicated `owner-notice` event per condition (stable id, so a condition is raised once), and the
  supervisor skill turns each into one five-part `fgos questions ask` with ref `work:<item>#<gate>` (skipping a ref that
  already has an open question). Jumps are raised as `pull-jump` events that the watcher closes itself (recorded,
  never asked), like the capacity kinds.
- **Goal-list limits are config.** "Active goals below N" and "the review date expired" need N and a period; neither
  exists. Two keys are added to the supervisor config standard: `goalListMinActive` (default 1) and
  `goalListReviewDays` (default 30).
- **A flow-blocker waiting across wakes** is a ready plan whose item is a flow-blocker or P0 and that admission holds
  for room. The first wake records a closed `pull-jump` event `waiting`; a later wake that finds it already raised
  raises the owner notice.

## Acceptance criteria

1. [core] A `ready` plan whose item has no ceiling, or a ceiling below Execute, is never admitted. Check: the
   ceiling cases in `packages/supervision/rust/tests/wake.rs` (phase 5).
2. [core] An item or `draft` whose ceiling is Plan or later is prepared when the pull picks it: its
   planner or validator head is started. Check: the preparation cases in
   `packages/supervision/rust/tests/wake.rs` (phase 6).
3. [core] A `ready` plan is admitted only when the referee verdict accepts it. A reject names its finding
   (`cycle`, `dangling-edge` for an unknown `blockedBy`, `footprint-empty`, `footprint-entry-invalid`).
   Overlap is reported as advice and never refused (D15). Check: `cargo test -p fgos-supervision
   portfolio_verdict` and the verdict cases in `tests/wake.rs` (phases 1, 3).
4. [core] Planners (`fgos resource-check --portfolio`) and `scripts/plan-contract-check.mjs` reach the same
   verdict through the same function. Check: `cargo test -p fgos resource_check` and
   `node --test test/scripts/plan-contract-check.test.mjs` share one fixture portfolio and assert equal
   finding codes (phases 1, 2).
5. [core] `core/skills/_shared/plan-contract.md` tells planners to run `fgos resource-check --portfolio`
   before `ready`. Check: `rg -n "resource-check --portfolio" core/skills/_shared/plan-contract.md` (phase 2).
6. [core] The pull order is computed at pull time by the key chain and never stored. The count comes from the
   capacity read admission already uses (ds-3in4yb5thk criterion 5). Check: `cargo test -p fgos-supervision
   pull_order`, and `rg -n "originFloor|priority.*rank" packages/supervision/rust/src` finds no second order
   (phases 4, 5).
7. [core] When active goals fall below N, the goal list's review date expires, or the goal list drains, one
   batched owner question is raised, deduplicated by ref and never a silent fallback. The pull goes on
   through the goal-less slot meanwhile (D18). Check: the goal-list cases in `tests/wake.rs` (phase 6).
8. [core] `src/state/frontier.mjs`, `src/state/priority-formula.mjs` and `rankImpact` are deleted. Each
   retired test names its new owner in the phase report, and a `changelog.d/` entry says so. Check:
   `ls src/state/frontier.mjs src/state/priority-formula.mjs` fails and
   `rg -n "rankImpact" src bin scripts` is empty. Done by harden-next-round (`ff458fddbb`, `c59e306753`); phase 7
   only re-runs the check.
9. [core] No new red against the branch point (D-ADR0086): the plan's own tests and the affected tests, plus
   `npm test`, `cargo test --workspace`, clippy and fmt on the integrated tree (phase 9).
10. [core] At cutover, every plan in `draft`, `ready` or running resolves to an item, so no plan that runs
    today stops for lack of one (D17). Check: `reports/cutover-admittable-before.txt` and
    `reports/cutover-admittable-after.txt` are identical (phase 5). The cutover writes (`fgos backlog add`, `fgos
    backlog set --ceiling execute`) are host steps the landing session runs before phase 5 lands; the after file is
    written then.
11. [core] An item linked as a blocker of running or landing work, or of an open incident, is pulled before
    every goal-ordered item with no owner action, and the pull reports why it jumped (D19). Check: the
    flow-blocker cases in `packages/supervision/rust/tests/pull_order.rs` (phase 4).
12. [core] A new item whose `dependsOn`/blocks links are recorded at intake takes its place at the next pull,
    with no manual reorder (D19). Check: the new-item case in `tests/pull_order.rs` (phase 4).
13. [core] In each of three cases the pull raises one deduplicated reminder and never silently overrides the
    owner's goal list: the owner's order puts an item ahead of something it depends on; a P0 is pulled while a
    flow-blocker waits; a flow-blocker waits unpulled across wakes (D19). Check: the reminder cases in
    `tests/wake.rs` (phase 6). The reminder is an `owner-notice` queue event the supervisor asks from (re-plan).

All thirteen are `[core]`, as the owner confirmed on 2026-12-05 (rounds 7 and 9).

## Non-goals

- The item record, its store, `ceiling`, goals and the item keys (set A, `ds-3in4yb5thk`, plan
  `261125-2137-domain-agnostic-item-component`). This plan reads them through set A's Rust crate
  `fgos-work-item` and its queries (top-unblock, goals, what-if).
- Which head prepares an item, and how workflows chain (set B, plan
  `261205-1429-workflow-chaining-by-declared-artifacts`). The pull decides *which item and when*; the seam
  decides *which runner*.
- The capacity gate itself (p-kvqp2ih4mf, phase 7 of plan `261205-1653-stabilize-speed-resources-and-flaky-tests`).
  Both halves ask the one capacity read `admit_ready` already uses.
- A sequence file, a cross-plan `layer` (D8), pkm in conflict judgement, a numeric priority score, and
  stopping a running lead to make room (D21).
- Deleting Work's frozen store: that belongs to whichever of sets A, B and C finishes last (ds-3in4yb5thk row 51).
  Set B's plan holds it as its phase 9.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| shared function: plan portfolio → referee units → verdict (`portfolio_verdict`) | supervision | Owns plan admission (spec l.45). overlaps the facts builder in `apps/fgos/src/wiring/resource_check.rs` (`units_of_plan`, `collide`, `graph_input`): survivor: supervision; retired: the wiring's private copy, which becomes a caller (D4, principle 1) |
| the portfolio ruleset (collision advisory; cycle, dangling edge, footprint problems blocking) | resource-referee/resource-referee.v1 | Ruleset given as data, the referee's own shape. No referee code change unless a gap is found, and a gap is closed inside the referee (D3) |
| `fgos resource-check --portfolio [--plan <dir>]` | resource-referee | A new mode of the existing planner door (D4). No new verb |
| pull order (`pull_order`): P0, flow-blocker, goal order, unblockers, tie-break, goal-less slot, with a reason for each jump | supervision | overlaps `order()` in `packages/supervision/rust/src/portfolio.rs` and the Node order: survivor: supervision `pull_order`; retired: `order()`'s `originFloor`→`priority`→`created` chain, `src/state/frontier.mjs` (`compareReadyOrder`), `src/state/priority-formula.mjs`, `rankImpact` in `src/state/impact.mjs` (D19, D20; ds-3in4yb5thk D26 (b), (c)) |
| plan → item resolution through `source`, else the item that names the plan (D17) | supervision | Read-only over set A's record. No new store |
| cutover: one item per active plan that resolves to none, ceiling Execute | write-door | Through the existing `fgos backlog` door (set A's D27). No side writer |
| preparation pull: pull order applied to the seam's preparation records, within capacity room | supervision | Set B's seam emits the records and this filters and orders them. No new runner (D12, D16) |
| goal-list question and the D19 reminders | questions | Through `fgos questions ask`, deduplicated by an open question on the same ref (D18) |
| retired config key `supervisor.originFloor` | supervision | survivor: goal order; retired: `core/config-standard/supervisor.yaml` `originFloor` and its schema entry (D20) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Portfolio verdict through the referee, one door](phase-01-portfolio-verdict.md) | - | packages/supervision/rust/src/portfolio_verdict.rs, packages/supervision/rust/src/lib.rs, packages/supervision/rust/Cargo.toml, packages/supervision/rust/tests/portfolio_verdict.rs, apps/fgos/src/wiring/resource_check.rs, packages/host-runtime/contracts/command-manifest.json, Cargo.lock, `packages/resource-referee/rust/src/catalog.rs`, `packages/resource-referee/rust/src/ruleset.rs`, `packages/resource-referee/rust/tests/referee.rs`, `packages/resource-referee/contracts/resource-referee.v1.json`, `docs/platform/resource-referee/spec.md`, `packages/host-runtime/contracts/command-routes.json`, `packages/resource-referee/rust/src/verdict.rs`, `packages/resource-referee/rust/src/lib.rs` | 1 | done |
| 2 | [Plan contract check and planner rule use the portfolio verdict](phase-02-plan-check-through-verdict.md) | 1 | scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, core/skills/_shared/plan-contract.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, `apps/fgos/src/wiring/resource_check.rs`, `packages/supervision/rust/tests/fixtures/portfolio/**`, `packages/supervision/rust/tests/portfolio_verdict.rs` | 2 | done |
| 3 | [Admission holds on the verdict's named findings](phase-03-admission-uses-verdict.md) | 1 | packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/tests/portfolio.rs, plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/verdict-vs-today.md, `apps/fgos/src/wiring/supervision.rs`, `packages/supervision/rust/src/supervisor.rs` | 2 | done |
| 4 | [Pull order, one function](phase-04-pull-order.md) | - | packages/supervision/rust/src/pull_order.rs, packages/supervision/rust/src/lib.rs, packages/supervision/rust/Cargo.toml, packages/supervision/rust/tests/pull_order.rs, packages/supervision/rust/tests/all.rs, Cargo.lock | 3 | ready |
| 5 | [Admission by ceiling and the one order; cutover items](phase-05-admission-ceiling-and-order.md) | 3, 4 | packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/tests/portfolio.rs, apps/fgos/src/wiring/supervision.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/cutover-*, changelog.d/261205-2218-admission-by-item-ceiling-and-pull-order.md | 4 | ready |
| 6 | [Preparation pull, goal-list question and reminders](phase-06-preparation-pull.md) | 5 | packages/supervision/rust/src/wake.rs, packages/supervision/rust/src/pull_notice.rs, packages/supervision/rust/src/lib.rs, packages/supervision/rust/tests/wake.rs, apps/fgos/src/wiring/supervision.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, changelog.d/261205-2218-preparation-pull.md | 5 | ready |
| 7 | [Retire the Node order modules](phase-07-retire-node-order.md) | - | plans/261205-2218-work-pull-one-order-for-preparation-and-admission/phase-07-retire-node-order.md | 1 | done |
| 8 | [Docs, supervisor skill and decision history](phase-08-docs-and-decisions.md) | 6 | docs/platform/supervision/spec.md, docs/platform/resource-referee/spec.md, docs/decisions/index.md, core/skills/fgos-supervisor/**, .agents/skills/fgos-supervisor/**, plugins/fgOS/skills/fgos-supervisor/**, .claude/skills/fgos-supervisor/** | 6 | ready |
| 9 | [Integration](phase-09-integration.md) | 8 | plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/integration.md | 7 | ready |

**Waits.** None since the re-plan: set A (`261125-2137`) and set B (`261205-1429`) are done on main. Phases 4-6
share `wake.rs`, `lib.rs` and the wiring, so they run one after another in one worktree.

**Checks run (2026-12-05).** `node scripts/plan-contract-check.mjs --plan` printed `ok`. `fgos resource-check --plan`
returned `accept (9 units, 0 findings)`, and every collision it lists is between phases in different waves.
The rendered skill copies are shared by phases 2 and 8 (waves 2 and 5), and `reports/` by phases 3, 5 and 9. Waves are strictly later than dependencies. The only
paths shared inside the plan are `packages/supervision/rust/src/lib.rs`, `Cargo.toml` and `Cargo.lock` (phases
1, 4, 6), `portfolio.rs` and `tests/portfolio.rs` (phases 3, 5), and `wake.rs` and `tests/wake.rs` (phases 3, 5,
6). Each pair sits in different waves. Cross-plan overlap is advice (D15): set B also writes
`packages/supervision/**`, `apps/fgos/**` and the supervisor skill; set A's phase 2 writes
`plan-contract.md` and `plan-contract-check.mjs`. Any conflict is met once, at land.

**Capability.** Every phase is `code:implement`, except phase 9, which is `code:test`.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| reality check of each phase branch before land | fgos release check --worktree <phase-worktree> | lead |
| land each phase branch | fgos land --worktree <phase-worktree> | lead |
| mint one item per active plan that resolves to none (phase 5, at cutover, before phase 5 lands) | fgos backlog add --input plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/cutover-items.json | lead |
| set ceiling execute on each resolved item without one, and on each minted item (phase 5, at cutover, before phase 5 lands) | fgos backlog set <id> --ceiling execute (one per id listed in reports/cutover-items.json) | lead |
| lift a parked phase when its lifter plan is done on main | fgos land --paths plans/261205-2218-work-pull-one-order-for-preparation-and-admission/plan.md | lead |
| full gate on the integrated tree | fgos release check --worktree <integration-worktree> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. No new component or verb: `--portfolio` is a mode of the existing `fgos resource-check` door, and
items are minted through the existing `fgos backlog` door. No grant, trust boundary or locked law changes.
The cutover mint is reversible: each minted item is listed in `reports/cutover-items.json` and can be closed
through the same door. It keeps today's behaviour, because every currently admittable plan stays admittable
(D17, owner-approved frame).

### Split
The plan is split into the smallest parallel pieces. Phases 1-3 are independent of sets A and B and run now;
the rest wait on those plans' builds, not their designs. Each phase is one revertable commit with no shims,
because no phase writes state outside its worktree before land except the cutover mint, which has its own
listed reverse path ("cost of waiting vs cost of being wrong").

## Owner questions

None. Q4 (`q-gkpos5rbgr`) is answered A (D20). Every other point was settled inside the approved frame
(D16-D21).

## Risks and rollback

| Risk | Proof point / mitigation |
|---|---|
| Moving the facts builder out of the wiring changes `fgos resource-check --plan` output | Phase 1 keeps the existing `--plan`/`--units` tests (the `tests` module of `apps/fgos/src/wiring/resource_check.rs`) unchanged and green; only `--portfolio` cases are added. |
| The portfolio ruleset rejects a plan that admission admits today (for example, a blocker naming a plan dir that was renamed) | Phase 3 runs the verdict over the live `plans/` tree and records any plan that today's rule admits and the verdict rejects in `reports/verdict-vs-today.md`. Each such plan is a real finding (dangling `blockedBy`) and is fixed in the named plan by its owner, never by loosening the ruleset. |
| Set A's crate lands with a different query shape than phases 4-5 assume (`goals`, `top-unblock`, item `ceiling`, plan reference on an item) | Phases 4-5 stay parked until set A is done on main, and read only its published queries. A missing field is a gap raised to set A's owner, not a side read. |
| Retiring `originFloor` before the owner writes a goal list loses the "November first" order | Phase 6's goal-list question fires on an empty or drained list, and the goal-less slot keeps work moving. Phase 5 writes the retirement in its changelog fragment. |
| The cutover mint leaves a plan unresolved, which would stop a plan that runs today | Phase 5 compares admittable-plan lists before and after (criterion 10) and refuses to switch admission while they differ. |
| A flow-blocker jump starves goal-ordered work | Jumps take free room only and never stop a running lead (D21). Each jump is reported, so the owner sees it. |

Rollback: each phase lands as one commit on main, and `git revert <commit>` undoes it, newest first. The only
state outside the tree is the cutover mint (phase 5). Its reverse path is to close each item listed in
`reports/cutover-items.json` through `fgos backlog`, after reverting phase 5's commit.

## Outstanding questions

None
