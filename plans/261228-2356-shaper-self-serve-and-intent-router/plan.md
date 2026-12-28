---
contract: plan-v1
title: "A shaper does its whole job alone, and one router reads what the owner wants"
status: draft
blockedBy: []
base: fc736c6aa478b8e430cdb58dfde1eca5e3265d7d
footprint:
  - plans/261228-2356-shaper-self-serve-and-intent-router/**
  - packages/workflow/rust/**
  - packages/workflow/contracts/**
  - packages/work-item/rust/**
  - packages/work-item/contracts/**
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/contracts/head-session-refusals.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/route.rs
  - packages/run-supervisor/rust/tests/head_relay.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/pull_order.rs
  - packages/supervision/rust/src/sources.rs
  - packages/supervision/rust/src/standing_order_source.rs
  - packages/supervision/rust/tests/**
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/**
  - apps/fgos/tests/**
  - domains/coding/registry.yaml
  - domains/coding/workflows/shape.yaml
  - domains/coding/compiled.json
  - domains/coding/task-specs/judge-ambiguity.md
  - domains/coding/skills/**
  - core/skills/**
  - core/agents/shaper.yaml
  - core/instructions/work-item-door.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - packages/agent-context-engine/shipped/core-rules.json
  - packages/agent-start-context/goldens/**
  - test/skills/**
  - docs/platform/**
  - changelog.d/261228-2356-shaper-self-serve-and-intent-router.md
source:
  - plans/discussions/ds-67wbywrx4h-split-large-topics/DISCUSSION.md
  - p-oeoxkrbqg6
  - p-ek72npfrkg
  - p-d755jkcoyt
  - p-xhjljneehs
created: 2026-12-28
---

# Shaper self-serve and the intent router

Mode: high-risk. Flags: permissions, the owner's approval gate, a stored event shape, git merges in a head's worktree, the
start path of every item. No smaller lane is honest: a mistake lets a discussion settle without the owner, or sends work
down the wrong path. `impact-analysis: degraded` (GitNexus is present; its index freshness was not checked): callers named
below were found with grep, and a phase that changes a symbol asks the tool and cross-checks with grep.

"The discussion" is `plans/discussions/ds-67wbywrx4h-split-large-topics/DISCUSSION.md`, approved by the owner on 2026-12-28
(`q-rd5xyyj57q`). D1 to D19 are its decisions, §6 its design.

## Outcome

The owner calls a shaper on an item and it works at once: it makes its own discussion, splits it when it is too large, keeps
its branch current and lands, with no other session in between. An item the owner did not call a shaper for goes through
discover, which sends it to a planner only when it has no doubt left. One router in the workflow engine picks the path from
the item's facts and the owner's recorded intent. Who must approve and what a shaper may land are read from the workflow.

## Facts found while planning

- **Minting.** The discussion (§3, point 1) says the mint door has no discussion kind. It has one since `1a9c612829`
  (`packages/identity/rust/src/mint.rs`). Only the permission row is missing: a shaper's call becomes an owner question.
- **P1 answered.** A hand edit of `compiled.json` is not detected when it is read: `read_compiled`
  (`packages/workflow/rust/src/definition/compile.rs`) checks the contract id and that digests exist, not that they match. Only
  `workflow compile --check` compares, and this repo runs it in one test. So the two laws read the file through that comparison
  and fall back to the strict answer (phases 1, 3).
- **Loosening.** `loosenings` in the same file asks the owner when an activity or `must` weakens. It does not look at
  `acceptedBy`, which decides nothing today. It must, once approval is read from there.
- **P2 answered.** The Git component already merges a ref into a worktree, leaves a conflict open and concludes it
  (`start_sync`, `continue_sync`, `packages/git/rust/src/sync.rs`; used by `fgos run --sync`). `session save` already writes
  git on the host. So the refresh is a step inside save and land, with no new verb.
- **P3 answered.** A planner started on a row is a direct start: `workflow_of` (`head_session/start.rs`) finds that `item:init`
  routes to a case, names no workflow, and the start goes on. The row's `Done when` is checked by the claim (`PLANNER_INPUTS`).
  Both stay; the router only adds the workflow's name. The standing order starts a planner today, and no longer does on the
  allocator's branch.
- **An unknown event type stops an older release.** `StoreItemLog::events` answers `work-item-event-unreadable` for the whole
  record on a type it does not know. An unknown optional field of `work-item.facts-set` is ignored. So intent is a field there.
- **Claims already keep discover away.** A discovery claims `discussion:<row id>` (`head_claim.rs`), and so does a head started
  with `--row`. A shaper on a row takes the same claim, which is the reservation §6.2 asks for.
- **Prior art of the split.** "Step 4: Decide the split" of the planning skill went away in `b5d13c5ce1`; one pointer to it is
  left in `fgos-coding-shaping` and one in a knowledge document. Nothing of it is brought back.
- **Neighbour.** `261226-1826-allocator-ledger-and-board` is verified on its branch and waits for a rehearsal the owner opens
  (`q-4o66uldbsi`). It rewrites the keeper's start path and the standing order. Only phase 6 stands on that code.

## Approach

**Chosen.** Contracts first, inside the workflow and work-item crates; then the host reads them; then the prose. Each law
keeps a ceiling in code and gets its value from the workflow (D12, D13).

- **Land scope.** A top-level key of a workflow, `land: { scope: [own, "new:<directory>"] }`. `own` is the directory the head is
  bound to. `new:<directory>` allows directories directly under it that do not exist on the target. Absent means `own`. The
  directory must lie inside the persona's `writes`, else the land is refused. Top level, because older releases ignore an
  unknown key there and refuse one inside `runner`.
- **Approval.** A caller needs the owner when it is the runner of a workflow that puts out `discussion:settled` or `plan:ready` and
  the workflow's closing milestone needs `owner`. `reviewer or owner` does not need the owner; `owner` and `reviewer and owner` do.
- **Intent.** `fgos backlog set <row> --intent discuss|investigate|plan`, kept with who said it and when. Words and the stage each
  one reaches live in the work-item vocabulary. Only a person, or the secretary passing on the owner's word, may write it.
- **Router.** `records_of_item` grows an intent step; it stays the only chooser, and every entry asks it.

**Rejected.** A new event type for intent (stops older releases). A verb for refreshing a branch (P2: prefer none). Letting the
supervisor land the child discussions (D9). An expression language in the route table (non-goal). Naming `shaper` in the new
code paths (D12). Shaping under the row's own id instead of a minted one (two address forms for one discussion).

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A discussion settles, or a plan turns ready, without the owner | high | phase 3: planner, shaper and unresolved head refused with a changed, hand-edited, stale and missing compiled file |
| A shaper lands over someone else's discussion | high | phase 3: a branch touching an existing directory, and one made on main meanwhile |
| A refresh loses text or leaves a merge nobody ends | high | phase 4: killed between merge and commit; conflict in the own file; dirty file before the save |
| Two shapers, or a shaper and a discover, on one item | high | phase 5: keeper run while the row's shaper is live, before and after its land |
| The router changes where existing work goes | high | phases 1, 6: the present route table replayed with no intent gives the same answers |
| An older release meets the intent field | medium | phase 2: the event read by the event shape without the field |
| Discover sends too much to the owner | medium | phase 7 states it; the rate of `unclear` is read after release (Integration) |

**Order.** Phases 1, 2, 4 and 7 start at once. Phase 6 waits for the allocator to be on main; nothing else does.

## Acceptance criteria

Numbered as in §6.6, whose wording governs. The owner marked 1 to 8 core and 9 debt-ok in `q-rd5xyyj57q`.

1. [core] From one shaper session, a discussion is split into three by one land, with no other session and no permission question. `apps/fgos/tests/head_relay.rs`, on a real repository with a bare origin.
2. [core] The land is refused when the branch changes an existing discussion of someone else, or when `shape.yaml` declares more than the permission ceiling. `packages/run-supervisor/rust/tests/head_relay.rs` and `apps/fgos/tests/head_relay.rs`.
3. [core] A shaper opened on a row with no discussion runs, makes and lands its own; discover does not run on that row meanwhile. `apps/fgos/tests/head_session.rs`.
4. [core] The same item at `item:init`: with no intent the router answers `coding/discover` and the keeper runs it; with the owner's `discuss` it answers `coding/shape`. An intent an agent sets by itself is not accepted. `packages/workflow/rust/tests/projection.rs`, `apps/fgos/tests/backlog_door.rs`.
5. [core] Direct start, fast lane, standing order and keeper take their path from the router; what they do today does not change. `apps/fgos/tests/head_session.rs`, `apps/fgos/tests/supervision_verbs.rs`.
6. [core] Changing the approver or the land scope in a workflow takes effect after compile and land, with no Rust build; the code of these two laws compares no persona name. `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/head_relay.rs`; the phase 3 review reads the code.
7. [core] A shaper or planner without the owner's `Approve` still cannot set `settled` or `ready`. `apps/fgos/tests/backlog_door.rs`.
8. [core] A discussion branch never lacks its discussion when a session opens, also when the discussion reached main just before; a branch behind main is refreshed and landed by the shaper itself. `apps/fgos/tests/head_session.rs`, `apps/fgos/tests/session_write_publish.rs`.
9. [debt-ok] The shaping and planning skills, the shaper persona and discover's doctrine match §6; no pointer to the old split list is left. `npm run build:skills`, `node --test test/skills/`, and `git grep -n split-list -- core domains docs/knowledge` finds nothing.

## Non-goals

- Moving other processes out of code (`p-ccrjnfiha7`); a numeric confidence score; an expression language in routes.
- Changing the order between items; turning `maxDiscoveries` on again.
- Making the keeper start a shaper on an item whose ceiling stops before `plan`: the preparation pull keeps its rule. An intent
  `discuss` is served at once by the session the owner opens.
- Detecting a hand-edited `compiled.json` for every reader; only the two laws check it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The `land` key, the approval reader and `onIntent` in a workflow and its route table | `workflow` | keys of the existing definition; at: packages/workflow/rust/src/definition/laws.rs |
| The intent step of the router | `workflow` | survivor: records_of_item; retired: the second lookup in `workflow_of` of apps/fgos/src/wiring/head_session/start.rs |
| Intent on an item | `work-item` | an optional field of the existing facts event, and `--intent` on the existing verb |
| What a head's branch may land | `land` | survivor: the land request of packages/run-supervisor/rust/src/head_relay.rs; retired: its `shaper` and `lead` comparisons |
| Who may mint a discussion id or write an intent | `session-host/head-permissions.v1` | rows of the existing table |
| Refreshing a discussion branch inside save and land | `git` | reuses `start_sync` and `continue_sync`; no new door |
| A shaper bound to a row | `session-host` | reuses the row claim |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Workflow declares approver, land scope and intent routes](phase-01-workflow-laws-and-routes.md) | - | packages/workflow/rust/**, packages/workflow/contracts/**, domains/coding/registry.yaml, domains/coding/workflows/shape.yaml, domains/coding/compiled.json, docs/platform/workflow/spec.md | 1 | draft |
| 2 | [The owner's intent on an item](phase-02-owner-intent-on-item.md) | - | packages/work-item/rust/**, packages/work-item/contracts/**, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/cli_projector.rs, apps/fgos/src/routing.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, docs/platform/work-state/spec.md | 1 | draft |
| 3 | [The two laws are read from the workflow](phase-03-laws-read-from-workflow.md) | 1, 2 | apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/item_discovery.rs, apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/workflow_laws.rs, apps/fgos/src/wiring/mod.rs, packages/run-supervisor/rust/src/head_relay.rs, packages/run-supervisor/rust/tests/head_relay.rs, packages/run-supervisor/contracts/head-request-refusals.v1.json, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/head_relay.rs, docs/platform/run-supervisor/spec.md | 2 | draft |
| 4 | [A discussion branch is always usable](phase-04-branch-freshness.md) | - | apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/src/wiring/head_session/start.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/src/route.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/session-host/contracts/head-session-refusals.v1.json, apps/fgos/tests/session_write_publish.rs, apps/fgos/tests/head_session.rs, docs/platform/session-host/spec.md | 1 | draft |
| 5 | [A shaper opens on a row, makes and splits discussions](phase-05-shaper-on-a-row.md) | 3, 4 | apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/head_claim.rs, apps/fgos/src/wiring/head_session/start.rs, apps/fgos/src/wiring/head_session/vectors.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/session_write_publish.rs, packages/run-supervisor/rust/src/head_relay.rs, packages/run-supervisor/rust/tests/head_relay.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/pull_order.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/pull_order.rs, apps/fgos/tests/head_relay.rs, apps/fgos/tests/head_session.rs, docs/platform/session-host/spec.md | 3 | draft |
| 6 | [Every entry asks the router](phase-06-entries-ask-the-router.md) | 5 | apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/allocator/**, apps/fgos/src/wiring/head_session/start.rs, packages/supervision/rust/src/sources.rs, packages/supervision/rust/src/standing_order_source.rs, packages/supervision/rust/tests/sources.rs, packages/supervision/rust/tests/standing_order_source.rs, apps/fgos/tests/head_session.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/supervision/spec.md | 4 | draft |
| 7 | [Discover knows when it is sure enough](phase-07-discover-doctrine.md) | - | domains/coding/skills/fgos-coding-discovering/**, domains/coding/task-specs/judge-ambiguity.md, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/** | 1 | draft |
| 8 | [Skills, persona and rules say how](phase-08-skills-and-persona.md) | 5, 7 | core/skills/**, core/agents/shaper.yaml, core/instructions/work-item-door.md, domains/coding/skills/fgos-coding-shaping/**, domains/coding/skills/fgos-coding-planning/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, packages/agent-context-engine/shipped/core-rules.json, packages/agent-start-context/goldens/**, test/skills/**, docs/knowledge/how-to-hold-an-open-ended-design-brainstorm-with-fgos-coding/** | 4 | draft |
| 9 | [Integration, land and close](phase-09-integration.md) | 6, 8 | plans/261228-2356-shaper-self-serve-and-intent-router/**, changelog.d/261228-2356-shaper-self-serve-and-intent-router.md | 5 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch merged with main | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land shaper-self-serve-and-intent-router/plan | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New grant: a shaper may mint a discussion id by itself (`identity mint discussion`); today this becomes an owner question | |
| Wider land: a shaper's branch may carry new discussion directories it made, inside its present ceiling `plans/discussions` | |
| New write: the secretary may record the owner's intent on an item, which can raise the item's ceiling to the stage the intent names; every other head and agent is refused | |
| Host git for a shaper: save and land merge main into the shaper's own discussion branch, outside its sandbox | |

### Split

One plan branch and one land. The parts lean on each other, and a half state (approval read from a file nobody checks, or a
shaper on a row whose land is still refused) is worse than none. No state outside the branch is touched before the land; the
way back is one revert and the previous release.

## Owner questions

The approval question of this plan; its id is written here when it is asked.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

None.

## Risks and rollback

- **The workflow file becomes a safety file.** Today a wrong `acceptedBy` decides nothing; afterwards it opens the approval gate.
  Guards: weakening it needs the owner's answer at compile; the two laws compare the compiled file with its source and take
  the strict answer on any doubt; phase review reads each change. Someone who edits source, compiled file and the loosening
  record together, and gets it past review and land, is not stopped.
- **The allocator does not land soon.** Phase 6 parks on `261226-1826-allocator-ledger-and-board`; the rest is built and verified, and
  the plan lands once phase 6 is done. If that plan is withdrawn, phase 6 runs on the code main then has.
- **Conflicts with the allocator branch** in `supervision.rs`, `start.rs`, `head_claim.rs` and `backlog_host.rs`. The later lander merges.
- **Rollback.** Revert the merge commit and activate the previous release. Intent fields already written stay and are ignored.
  A worktree with an open merge is ended with `fgos session save` before the older release is activated, or its merge aborted
  by an unconfined session.
