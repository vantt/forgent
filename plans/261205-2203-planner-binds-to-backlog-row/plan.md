---
contract: plan-v1
title: "A planner binds to a settled backlog row, so a row that needs no shaping reaches a planner without a hand-seeded discussion"
status: running
priority: P2
blockedBy: []
base: 4dc68fb95d626d0588ed64e896930323f3ed1f8c
source:
  - plans/discussions/ds-pydxfgvmm6-no-head-can-create-a-discussion/DISCUSSION.md
  - p-7voq66pfrn
  - plans/standing-orders.md
created: 2026-12-05
footprint:
  - plans/261205-2203-planner-binds-to-backlog-row/**
  - src/session-host/head-plan.mjs
  - src/session-host/head-start.mjs
  - test/session-host/head-plan.test.mjs
  - test/session-host/head-start.test.mjs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/portfolio.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/main.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/instructions/head-first-step-planner.md
  - packages/agent-start-context/goldens/opening/planner-task*.txt
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
  - domains/coding/skills/fgos-coding-planning/SKILL.md
  - docs/platform/session-host/spec.md
  - changelog.d/261205-2203-planner-binds-to-backlog-row.md
  - plans/backlog/p-7voq66pfrn-*.md
lead: head:lead-forgent-261205-2203-planne-4a1ca
host: fg-server2-jdp2bv
---

# A planner binds to a settled backlog row

Discussion `ds-pydxfgvmm6` (settled, seeded by hand by the supervisor, which is the gap itself) and backlog row
`p-7voq66pfrn`. The owner order of 2026-12-05 21:16 and 21:56 (`plans/standing-orders.md`): one small separate plan,
run before the head-permission group (`p-6ock5utzfd`), with no footprint overlap with plan
`261205-0611-stabilize-land-door-gate-and-reads`.

Shape chosen by the owner (q-e646y2kpcx, answered A on 2026-12-06): **A, the planner binds to a backlog row**. The
owner added one condition, relayed by lead:SUPERVISOR: A must not become a second hard hand-off path. Plan
261205-1429 (workflow chaining by declared artifacts) removes the hard hand-offs and routes every hand-off through
`workflowFor`, whose input is "an artifact in a status". So this plan states the planner's source as one declared
input, read by one door, and adds no special branch that 1429 would have to remove. Why A over B (a coordinator verb that creates a discussion from a row): A adds no verb, no mint kind
and no permission-table row; it reuses three things that already exist, the planner claim door
(`fgos internal claim-planner`, `apps/fgos/src/wiring/supervision.rs`), the start-request task kind `backlog`
(`packages/agent-start-context/contracts/start-request.v1.json`, already in the enum and parsed in `request.rs`), and
the task binding `taskOfHead` (`src/session-host/head-plan.mjs`). B needs a new verb, a new `ds-` mint kind (the mint
door has none today: `fgos identity mint` knows `work`, `backlog`, `d-adr`, `decision-file`, `question`) and a row in
`packages/session-host/contracts/head-permissions.v1.json`, which plan 261205-0611 owns (its phase 9 is parked on
it). RUL104: better, not bigger.

Prior art: `git log -S'discussionOfHead'` shows the planner was bound to discussions only from the start
(`head-plan.mjs` task binding); no earlier row binding existed or was removed. The start-request contract already
lists `backlog` as a task item kind for a head, unused until now.

## Outcome

`fgos session start planner --name p-<id>` (the project handle prefix optional, as for a discussion) binds the
planner to `plans/backlog/<id>-<slug>.md` when that row's status is `proposed`, claims it on origin exactly as a
discussion is claimed (`planner` and `host` written into the row's frontmatter, refusals `held-other-machine:<host>`
and `held-claimed:<planner>`), and opens with `# Task` naming the row. Discussions, shapers and leads bind exactly as
before.

The planner's source is one declared input, an artifact in a status, held in one table in the claim door
(`PLANNER_INPUTS`, `packages/supervision/rust/src/portfolio.rs`):

| artifact | status | also needs |
|---|---|---|
| discussion (`plans/discussions/<dir>/DISCUSSION.md`) | `settled` | - |
| backlog row (`plans/backlog/<id>-<slug>.md`) | `proposed` | a `Done when` heading (any level, outside code fences; real rows use `# Done when`) |

The claim door checks every planner start against that table and nothing else decides readiness. The Node binding
only resolves a name to a file; it checks no status. Doctrine says "start the planner on a planner input; the claim
answers whether it is one" and carries no per-kind branch.

## Acceptance criteria

1. [core] A planner name `p-<id>` (with or without the project handle prefix) resolves to
   `{ kind: 'backlog', dir: '<id>', path: 'plans/backlog/<id>-<slug>.md' }`; a `p-` name with no row is
   `row-not-found`; two rows matching is `task-ambiguous`; a shaper name `p-<id>` is refused `row-not-shapeable` (a
   shaper needs a discussion); every discussion name resolves and refuses exactly as before. Proof: `node --test test/session-host/head-plan.test.mjs`.
2. [core] `placeHead` for a planner bound to a row calls the claim with `--row <id>` and the opening carries a
   `task` payload with `itemKind: 'backlog'`. Proof: `node --test test/session-host/head-start.test.mjs`.
3. [core] `fgos internal claim-planner --row <id> --planner <role> --json` writes `planner` and `host` into a
   `proposed` row that has a `Done when` heading (every other byte kept) and publishes it; any other row is refused
   `row-not-ready`; the `--discussion` form answers exactly as before (`discussion-not-settled` kept). Both forms read
   readiness from the one `PLANNER_INPUTS` table, and no other code checks a planner input's status. Proof:
   `cargo test -p fgos-supervision --test portfolio` and `cargo test -p fgos --test supervision_verbs`.
4. [core] The planner first-step rule, the supervisor's standing-order step and the planning skill's "No claimed
   item" path name the planner input (a settled discussion or a proposed row with `Done when`) as the planner's
   source, without a branch per artifact: the supervisor starts the planner on the step's item and raises
   `coordination-help` only when the claim refuses it (`row-not-ready`, `discussion-not-settled`). No keeper source
   and no new start path are added. Proof: `grep -n "planner input" core/skills/fgos-supervisor/SKILL.md` and
   `cargo test -p fgos-agent-start-context --test goldens`.
5. [core] Full gate on the integrated tree: `npm test` and `cargo test --workspace` green through
   `fgos release check --worktree <integration worktree>`.
6. [debt-ok] `docs/platform/session-host/spec.md` "Task binding" states the row binding, and one `changelog.d/`
   fragment names the user-visible change. Proof: `grep -n "plans/backlog" docs/platform/session-host/spec.md`.

## Non-goals

- No new verb, no new mint kind, no permission-table row (the shape-B pieces).
- No second hand-off path: no keeper source for rows, no per-artifact branch in doctrine or code, no readiness check
  outside `PLANNER_INPUTS`.
- The keeper does not start planners for rows on its own each tick; only the standing-order step (supervisor) and a
  hand start do. A row needing shaping still goes to a shaper.
- The shaper flow, the lead's plan binding and the planner's write grant are unchanged.
- `p-6ock5utzfd` and its head-permission group are a later plan.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Planner task binding to a backlog row (`taskOfHead` / `discussionOfHead` grown, `head-plan.mjs`) | session-host | grows the existing task-binding door; no new module |
| Planner input declaration `PLANNER_INPUTS` (artifact, status, needed section) | supervision | one table read by the claim door for both artifacts; plan 261205-1429 moves it into `workflowFor` route rows |
| Planner claim of a backlog row (`claim-planner --row`, `portfolio::planner_claim` and the claimed-text writer generalised over the item file) | supervision | survivor: `claim_planner` and `planner_claim`; retired: nothing, the `--discussion` form stays as one caller of the same writer |
| Task payload `itemKind: backlog` for a planner opening | agent-start-context | contract `start-request.v1.json` already holds the value; no contract change |
| Backlog row frontmatter keys `planner`, `host` | portfolio/backlog-item.schema.v1 | schema allows extra properties (`additionalProperties: true`); no schema change |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A planner head binds to a backlog row](phase-01-planner-binds-to-row.md) | - | src/session-host/head-plan.mjs, src/session-host/head-start.mjs, test/session-host/head-plan.test.mjs, test/session-host/head-start.test.mjs | 1 | done |
| 2 | [The planner claim writes a backlog row](phase-02-planner-claim-on-row.md) | - | packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/tests/portfolio.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/main.rs, apps/fgos/tests/supervision_verbs.rs | 1 | done |
| 3 | [Doctrine, docs and the full gate on the integrated tree](phase-03-integrate-doctrine-and-gate.md) | 1, 2 | core/instructions/head-first-step-planner.md, packages/agent-start-context/goldens/opening/planner-task*.txt, core/skills/fgos-supervisor/SKILL.md, core/skills/fgos-secretary/SKILL.md, domains/coding/skills/fgos-coding-planning/SKILL.md, docs/platform/session-host/spec.md, changelog.d/261205-2203-planner-binds-to-backlog-row.md, plans/backlog/p-7voq66pfrn-*.md | 2 | ready |

The interface between phases 1 and 2 is fixed here so they run in parallel: phase 1 calls
`fgos internal claim-planner --row <id> --planner <role> --json` and reads the same one-line answer
(`{"claim":"claimed"|"ours"}` or `{"code":"..."}`); phase 2 serves exactly that argv. Phase 1's tests use the
`claimPlanner` port, so they do not need phase 2's binary.

Checked with `node scripts/plan-contract-check.mjs --plan plans/261205-2203-planner-binds-to-backlog-row` and
`fgos resource-check --plan plans/261205-2203-planner-binds-to-backlog-row`: wave 1 footprints are disjoint.

**Cross-plan footprint (warnings, met at land).** Plan 261205-0611 (running) lists
`core/skills/fgos-supervisor/SKILL.md`; the phase of 0611 that writes it (phase 10) is `done`, and its parked phase 9
does not touch it, so phase 3 here rebases on whatever is on main at land. 0611's hot files
(`head-permissions.v1.json`, `apps/fgos/src/routing.rs`, `head_request.rs`, `session_write_publish.rs`) are not in this
plan: phase 2 calls `publish_edit` and changes nothing in it. Plan 261205-2102 (ready, blocked by 0611) lists
`apps/fgos/src/wiring/supervision.rs`; phase 2 touches only `claim_planner` there. Plan 261205-2218 (work-pull,
running) writes `portfolio.rs` (its `order()`, phases 3 and 5) and the supervisor skill; phase 2 here touches only
the planner-claim functions and adds `PLANNER_INPUTS`. Plan 261205-1653 (unit runs, ready) writes `head-plan.mjs`
(its phase 11, planner on a draft plan) and the supervisor skill; phase 1 here touches only the name resolution in
`taskOfHead`. Each meets at land by rebase.

**Plan 261205-1429 (workflow chaining, draft) turns this into a route row.** 1429 routes every hand-off through
`workflowFor`, input "artifact in status", deletes the keeper `discussions` source and `admit_ready`'s lead start, and
keeps `claim-planner` as the start-time guard (its phase 7, step 1). This plan adds nothing it would have to delete:
no keeper source, no start path, no doctrine branch per artifact. Its only readiness rule is the `PLANNER_INPUTS`
table, and its two rows are exactly the `workflowFor` route rows 1429 writes for the planner (`discussion@settled ->
planner`, `backlog-row@proposed with Done when -> planner`); 1429 then moves the table into the route table and has
the claim read the route row (L10, one change). 1429's phase 7 owns `core/skills/fgos-supervisor/**`, so whichever
plan lands second rebases that one sentence.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |
| live proof: a planner binds to a proposed row and claims it | fgos session start planner --name p-7voq66pfrn | lead |
| stop the proof planner once its opening shows the row | fgos session stop planner --name p-7voq66pfrn --reason "binding proof" | supervisor |

### Cleanup

Standing rule. The live proof's claim leaves `planner` and `host` in row `p-7voq66pfrn`; phase 3 then sets that row
`done` in the same land, so the claim is history, not a hold.

### Beyond the rule

| item | question |
|---|---|
| The mechanism: planner binds to the row (A) or a coordinator verb creates a discussion (B); RUL104 makes it the owner's choice. Answered A, with the condition that the planner's source stays one declared input | q-e646y2kpcx |

### Split

Split by file boundary into two parallel code phases (Node binding, Rust claim) and one integration phase; no staged
release, because the change only adds a new name form and a new claim flag, and reverting is one revert of the
integration merge.

## Owner questions

- q-e646y2kpcx (answered A, 2026-12-06): Planner for a settled backlog row: bind it to the row (A) or add a verb that makes a discussion (B)?

## Risks and rollback

- A row that really needs shaping is planned straight. Mitigation: `PLANNER_INPUTS` accepts a row only when it is
  `proposed` and carries a `Done when` heading; any other row is refused `row-not-ready` and the supervisor keeps
  the current raise.
- A `p-` name could shadow a discussion directory starting with `p-`. Discussion directories are `ds-<id>-<slug>`
  (or older topic names); phase 1 resolves a name as a row only when it matches `^p-[a-z2-7]{10}$` after the handle
  prefix, and its test proves a discussion name is unaffected.
- The claim publishes a row edit through `publish_edit`; a row land regenerates `plans/backlog.md` as every row land
  does today.
- Rollback: revert the integration merge commit; no state migrates, and a row that carries `planner`/`host` keys is
  still a valid row (extra keys allowed).
