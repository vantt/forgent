---
id: ds-47yl52ruie
title: "Discovery: The lead skill does not say how a lead picks the worker that fits each task (supervisor, priority medium; source: owner via Miu, 2026-11-21)"
status: settled
source:
  - p-56oslt7ejt
created: 2026-12-24
case: wf-run-1798124644913-0f6aee41
---

# Discovery: The lead skill does not say how a lead picks the worker that fits each task (supervisor, priority medium; source: owner via Miu, 2026-11-21)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's text is partly stale: the fgos-lead skill is retired and its rule now lives in core/skills/fgos-workflow/references/leading-a-plan.md, which already says every phase goes to a worker chosen by the phase's Capability line through `fgos dispatch decide`, and that the lead never implements. I found no test that owns this rule and no recorded live run of it, so the remaining work is that proof.

## 4. Quyết định đã chốt

**D1**

> The 'lead skill' is now fgos-workflow 'Leading a plan', with fgos-coding-delivering for coding plans.

**D2**

> The lead stays on `fgos run` units and starts no session or pane worker: its persona forbids starting or stopping a session and it holds no session start grant.

**D3**

> No new selection mechanism: capability comes from the phase file, executor from `dispatch decide`, tier and family from the capability pool through bind().

**D4**

> Close the Done-when with an owning skill-text test; a recorded live run is the alternative the item allows.

## Hand-off

**Outcome (the item as written)**

> The lead skill does not say how a lead picks the worker that fits each task (supervisor, priority medium; source: owner via Miu, 2026-11-21)
> 
> 
> # Why
> 
> The owner's principle: a lead coordinates the whole plan and does not do the plan's work; it starts and stops workers (a sub-agent or a pane, either is fine) and must start the worker that fits each task it hands out; the aim is to save tokens and keep the lead clear-headed. What exists: the lead persona holds `run`, `land`, `worktree create` and `request result` and no `session start`; the skill starts each phase with `fgos run ... --provider <id> --capability <purpose>` and reviews with a `code-reviewer` subagent (`.agents/skills/fgos-lead/SKILL.md`, `src/session-host/head-grants.mjs`). What is missing: no rule or evidence for choosing `<id>` and `<purpose>` per phase (tier, family, task kind), so the choice is left to each lead's own guess; the persona text also frames the lead as a crew lead who runs the planned steps. Not decided: whether a lead may start a session or pane worker itself, or stays on `fgos run` units.
> 
> # Done when
> 
> The lead skill states how a worker is chosen per phase (from the task kind and tier of the plan, through the existing capacity selection, no new mechanism) and keeps the lead out of implementing; an owning test or a recorded live run shows a lead handing a phase to a worker chosen by that rule.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> node --test test/skills/fgos-workflow-lead-worker-choice.test.mjs

**Evidence**

> core/skills/fgos-workflow/references/leading-a-plan.md:54 - every phase goes to a worker; the lead never implements, tests or edits; capability is the phase file's Capability line
> core/skills/fgos-workflow/references/leading-a-plan.md:56 - executor only as `dispatch decide` answered; tier and family from the capability's pool through bind()
> domains/coding/skills/fgos-coding-delivering/SKILL.md:20 - the lead never implements a phase's files
> docs/platform/supervision/spec.md:186 - the same rule is recorded as a settled fact
> core/agents/lead.yaml:5 - the lead never starts or stops a session
> packages/session-host/contracts/head-permissions.v1.json:55 - the lead row grants run and no session start
> core/skills/fgos-cook/references/propose.md:28 - a writing slice takes capability, pattern and rigor from the slice-kinds table
> test/skills/fgos-supervisor-idle-lead.test.mjs:9 - the existing lead-related skill test reads only fgos-supervisor files; git grep found no test reading leading-a-plan

Source: p-56oslt7ejt

discussion: settled
