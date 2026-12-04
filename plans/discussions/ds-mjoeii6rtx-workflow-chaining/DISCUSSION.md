---
id: ds-mjoeii6rtx
title: "Chaining an item's workflows: declared artifacts in and out, and the workflowFor seam"
status: open
source:
  - p-xz3rns7o52
created: 2026-12-04
---

discussion: open

## Seed

Opened by the secretary (Miu) on the owner order of 2026-12-04, relayed by the shaper of `ds-3in4yb5thk`, which was split in three (D29, D30 of that discussion; D31: all three stay `open`). This discussion is set B of the split. Read `ds-3in4yb5thk` §3 rows 11, 12, 38, 40, 44 and 45 first, and its §7 "Hand-off of sets B and C". Park owner questions in the question store instead of waiting on them.

- **Outcome:** several short workflows of one item join by standardised artifacts, and the `workflowFor` seam names the next workflow from the item and the artifact just produced, on the one case engine.
- **Carries from `ds-3in4yb5thk`:**
  - D23: every workflow declares an input (an artifact type in a status) and an output (an artifact type); `workflowFor` stays and becomes a decision seam, with a smart decision part beside the table. The decision part is not designed yet.
  - D3's second half: a new item is opened only when the subject changes, with `discoveredFrom`.
  - D21: one engine for every workflow. The coding cutover already designed in workflow spec §10.2 is still to do.
  - D7's `ceiling` check at the seam: a stage past the item's ceiling is never entered (criterion 4).
  - Criterion 3: the supervisor's two hard-coded hand-offs (settled discussion to planner, ready plan to lead) go through the seam.
  - B's share of the retirements: Work's step machine, `runner/loop.mjs`, `operation-choice.mjs`, the four pools and `work-driver`.
- **Reads** the set A record (`ds-3in4yb5thk`, the work item record) and declares its stage mapping against that record's root stage list.
- **Not here:** the item record itself (set A) and pulling work in order within capacity (set C, `ds-ipvis4jkpc`).

## 1. Trạng thái hiện tại

**Round 2, 2026-12-04.** Owner answered in chat: B5 = A (each hop is a small declared workflow that names its runner, a head or a case) and B2 = short (the coding cutover splits the long `feature.yaml` into short workflows). Q1 `q-viwofbw2u3` is closed as answered in chat. Asked "which workflows?", the shaper proposed the list in row B8: six short coding workflows joined by four artifacts, and `bugfix.yaml` folds into the same workflows as routes. Round 1's finding still holds: the keeper's `discussions` source and `wake.rs` `admit_ready` are the two hand-written instances of the seam (row B4).

- **Settled here:** nothing minted yet. B5 = A and B2 = short are owner answers, to be locked as D-IDs once they hold another round.
- **Leaning:** L1 (row B1): the seam's home and the shape of its smart part. L2 (row B6): the `ceiling` check sits in the seam. L3 (row B8): the list of short coding workflows.
- **Open, in the conversation:** the B8 list; whether `discover` writes its result as a short-form discussion (B8 point 1).
- **Open, not yet asked:** B3 (retirement order).

## 2. Mục tiêu & đề bài

Today an item's workflows are hand-wired. A settled discussion reaches a planner through the keeper's `discussions` source and the supervisor's standing order, both written for that one artifact. A ready plan reaches a lead through `wake.rs` code. `workflowFor` is an empty lookup table (`domains/coding/registry.yaml` l.98) that only the frozen Work layer reads. The owner wants the workflows of one item to chain by declared artifacts: each workflow says what it takes in (an artifact type in a status) and what it puts out. One seam, `workflowFor`, then names the next workflow from the item and the artifact just produced. Its declared table is the default and the guard, and a smart decision part sits beside it. The seam also refuses a stage past the item's `ceiling`. It works the same for every domain, so marketing's short workflows chain the same way as coding's, and it runs on the one engine (D21). The hard-coded hand-offs and Work's second engine (the step machine, `runner/loop.mjs`, `operation-choice.mjs`, the four pools, the paper component `work-driver`) are then retired. The open design parts are the seam's decision part, what counts as a workflow for the head-run hops, and the order of the cutover and retirements.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Notes |
|---|---|---|---|
| B1 | Design of the seam's decision part beside the declared table | Leaning L1 (round 1) | **L1, the seam's home:** the seam is the one scheduling-record source for items. For each item it reads the latest artifact and its status from set A's record, looks up the domain's route table (`workflowFor`, keyed by `workType` and the input "artifact type in status"), checks the `ceiling` (B6), and emits one keeper record whose `needs` names the runner of the next workflow. The keeper stays as it is: pure, domain-neutral, it decides only who acts and when within caps (`docs/platform/supervision/spec.md` "Keeper", "Scheduling records"). **L1, the smart part:** the table row reuses the guide's decision vocabulary, which already means "a default plus guarded alternatives": `should` (the default next workflow), `mayInstead` (allowed alternatives), `reason`, `listedRoutesOnly` (`src/workflow/guide-schema.mjs` l.104-226; `domains/coding/workflows/feature.yaml` guide part, workflow spec §10.2). One `should` and no condition: the record is emitted directly, with no judgement. Several routes, or a condition only judgement can read: the record carries a judgement need, and the supervisor agent picks, but only among `should`/`mayInstead`, `none`, or "ask the owner". No row at all: judgement, never a guess. This makes "table = default and guard, smart part beside it" (D23) concrete with no new vocabulary. **Why not inside the case engine:** the engine knows no portfolio (ds-ubqlutna6r A4) and is the engine side of D-ADR0076, while the keeper is already the domain-neutral "who acts next". `fgos authority locate` puts "names the next workflow" at component `workflow` (score 3001), so the owning row is still open between `workflow` (the table and definitions) and `supervision` (the source and keeper). Lean: definitions and table in `workflow`, the source in `supervision`, which reads them through the workflow door. |
| B2 | Finish the coding cutover to the one case engine | Answered: short (owner, round 2) | **Owner 2026-12-04: "b2 ngắn".** The cutover splits the long workflow at its artifact joints (list in B8); §10.2's guide part (milestones, activities, decisions, `must`) is shared out among the short workflows rather than kept in one file. Background: Workflow spec §10.2 (l.505-576) holds the cutover design: `feature.yaml` keeps its lifecycle part until cutover and gains a guide part (milestones, activities, decisions, `must`). That design treats discovery → executing as **one** workflow. Under D23, an item runs several short workflows. So the cutover either keeps one long `coding/feature` (the seam then has only one hop inside coding) or splits it at the artifact joints (decision locked → plan validated → merged). D21 says finish this cutover, not build a new engine. Which form it takes depends on Q1. |
| B3 | Which retirements ship with this set and in what order | Open | Still present on this branch: `src/runner/loop.mjs`, `src/runner/operation-choice.mjs`, `src/state/step-fsm.mjs`, `src/state/{discover,plan,retro,cleanup}-pool.mjs`, `src/runner/work-dispatch.mjs` (the only reader of `workflowFor`, l.516). `work-driver` is `status: planned`, `paths: []` (parent row 44 (a)). Constraint from the parent: deleting the frozen store falls to whichever of A, B, C finishes last (parent row 51). Each retired test names its new owner or says the behaviour was removed (design principle 8). Order not drafted yet. |
| B4 | Today's hand-offs, as they are on 2026-12-04 | Clear (scan, round 1) | (1) **Settled discussion → planner:** the keeper's `discussions` source (`packages/supervision/rust/src/discussion_source.rs`) projects each settled discussion that no plan names as one standing planner record with one round (`docs/platform/supervision/spec.md` l.89). The wiring claims the planner into the discussion's frontmatter (`apps/fgos/src/wiring/supervision.rs` l.1016-1066, `internal claim-planner`). The supervisor skill's standing order also starts one (`core/skills/fgos-supervisor/SKILL.md` l.71-98). (2) **Ready plan → lead:** `wake.rs` `admit_ready` (l.499-610) picks plans with `status == "ready"`, admits them and calls `ports.start.start("lead", name)` in code. The `plans` source then keeps one `lead` step per running plan. (3) **Cases:** the `workflow-cases` source reads `fgos workflow records --json` (RUL-WF-42). **Consequence:** criterion 3 now means turning the `discussions` source and `admit_ready`'s lead start into two rows of the route table. Admission itself (footprint, budgets, capacity) stays in `admit_ready` and belongs to set C. Only the "which runner comes next" part moves to the seam. |
| B5 | What "a workflow" is for the shaping, planning and delivery hops | Answered: A (owner, round 2) | **Owner 2026-12-04: "b5 A".** Each hop is a small declared workflow with input, output and its runner (a head persona, or a case for unit-level work); heads keep working as today; D21's one engine governs the steps inside a workflow. Q1 `q-viwofbw2u3` closed as answered in chat. Background: Today these hops are head personas (shaper, planner, lead) running skills, not workflow definitions. No YAML declares their input or output, and no case is opened for them. D23 needs every workflow to declare in and out. So either the hops get definitions that name a head as their runner (lean A), or they become case-engine workflows with the head as the case's conductor (B), or the declarations stay inside the sources (C). Real tie on owner intent: D21's "one engine" can be read narrowly (the steps inside a workflow) or widely (every hop). |
| B6 | The `ceiling` check at the seam | Leaning L2 (round 1) | D7: a stage past the item's ceiling is never entered; a skipped stage counts as finished; person and system stops win. Under L1 the seam knows the next workflow and the stage(s) it covers (mapped onto set A's root stage list). If the first stage of the next workflow is past the ceiling, the seam emits no start record and the item rests at its current status. That is not an error and not a question; the item's display shows "stopped at ceiling". The ceiling value comes from set A's record and is written there by set C's pull (D7). |
| B7 | A new item only when the subject changes (D3's second half) | Clear, carried | A workflow's output may also be zero or more new items with `discoveredFrom`. The seam does not chain into those. Each new item enters at Init and is pulled by set C. Nothing to design here beyond letting a workflow declare "new items" as an output kind. |
| B8 | Which short workflows coding has (owner: "gồm workflows nào?") | Leaning L3 (round 2) | Built from the root stage list (parent D10, D20), the four lifecycle steps that `feature.yaml` and `bugfix.yaml` both have today (discovery, exploring, planning, executing), the §10.2 milestones, and today's hand-offs (B4). **Six workflows, four artifacts:** (1) `coding/discover`, stage Discover, runner a case (an agent alone, no owner): in = item leaving Init (`workType` pinned); out = a short-form discussion, `settled` when the verdict is clear, `open` when the owner is needed (activity `judge-ambiguity`). (2) `coding/shape`, stage Exploring, runner a shaper head: in = discussion `open`; out = discussion `settled`. (3) `coding/plan`, stage Plan, runner a planner head: in = discussion `settled`; out = plan `ready` (milestone `plan-validated`). (4) `coding/deliver`, stage Execute, runner a lead head that runs units as cases (`implement-item`, `review-item`, `fix-verify-red`, `integrate`): in = plan `ready`; out = plan `done` once merged (milestones `child-verified`, `integrated`, `approved`, `merged`; merge stays at the approve door). (5) `coding/retro`, stage Retrospective, optional per D20: in = plan `done`; out = a learning record (the `fgos-coding-knowledge` compound-learn of today's `statusSkills`). (6) `coding/cleanup`, stage Cleanup, optional per D20: in = plan `done` (after retro when declared); out = a cleanup record (worktrees and branches removed through `fgos worktree remove --delivered-to`). **Per `workType`, only routes differ, not workflows:** `bugfix.yaml` has the same four steps as `feature.yaml`, so it is retired into route rows (for example a bug whose discover verdict is clear goes straight to `plan`). The open point in the list: point (1), whether discover's output is a discussion (one artifact type for "decisions", reused by shape) or a separate discovery report. Lean: a discussion, so the seam has one artifact type per joint. |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Source |
|---|---|---|---|
| D23 (carried) | Workflows of one item join by standardised artifacts; `workflowFor` stays and becomes a decision seam. | 2026-12-01 | `ds-3in4yb5thk` D23 |
| D21 (carried) | One engine for every workflow. | 2026-11-29 | `ds-3in4yb5thk` D21 |
| D29-D31 (split) | This discussion is set B of the split of `ds-3in4yb5thk`; it stays `open`. | 2026-12-04 | owner order, via the shaper of `ds-3in4yb5thk` |

## 5. Q&A log

- 2026-12-04: opened by the secretary from the split. No round yet.
- 2026-12-04 (round 1, shaper): scanned today's hand-offs (row B4). The keeper's `discussions` source and `wake.rs` `admit_ready` are the two hand-written instances of the seam. Proposed L1 (the seam is the item record source of the keeper; table rows reuse `should`/`mayInstead`/`listedRoutesOnly`; judgement only when the table is not decisive) and L2 (ceiling check in the seam). Parked Q1 `q-viwofbw2u3` on what counts as a workflow for the head-run hops (row B5).
- 2026-12-04 (round 2, owner in chat): "b5 A; b2 ngắn, gồm workflows nào?" B5 = A, B2 = short; Q1 closed as answered in chat. The shaper proposed six short coding workflows (row B8, L3), with `bugfix.yaml` folded into route rows.

## 6. Thiết kế đã chốt {#design}

Nothing settled yet. Working sketch of L1, for the owner to react to; it is not a decision:

```mermaid
flowchart LR
  R[(Item record, set A:<br/>workType, latest artifact + status, ceiling)] --> S
  T[workflowFor route table, per domain:<br/>input artifact+status → should / mayInstead] --> S
  S{{Seam: item record source}} -->|one route, within ceiling| K[Keeper record: needs runner of next workflow]
  S -->|several routes or condition| J[Judgement need: supervisor picks among listed routes, none, or ask owner]
  S -->|past ceiling| H[No record: item rests]
  K --> X[Keeper starts the runner within caps]
```

## 7. Danh mục hạng mục / task {#tasks}

Not drafted. Tasks follow once B1, B2, B3 and B5 hold.
