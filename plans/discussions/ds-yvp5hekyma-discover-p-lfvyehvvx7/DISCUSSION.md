---
id: ds-yvp5hekyma
title: "Discovery: Rename the upper supervisor layer to orchestration and clear the name clashes: two supervisor components and three gates"
status: open
source:
  - p-lfvyehvvx7
created: 2026-12-24
case: wf-run-1798156148059-4511f7f0
---

# Discovery: Rename the upper supervisor layer to orchestration and clear the name clashes: two supervisor components and three gates

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The naming clash and the lane-pool doc mismatch are real, but what exactly gets renamed, and to what, is a choice that the row and the discussion it cites leave open.

**Open: the missing point**

> (1) Scope of 'the upper layer': only the component id `supervision`, or also the verb `fgos supervisor`, the head persona and role `supervisor` / `head:supervisor-*`, the skill `fgos-supervisor`, the config block `supervisor:` and the `fgos.supervisor.*` observe kinds; and therefore which component keeps the word 'supervisor'. (2) Recorded `head:supervisor-*` role ids: keep reading the old ids, migrate them, or let them lapse, given that the row also asks for old names to be removed in the same change. (3) The target name of each gate, and whether the fourth meaning, the human gate (`fgos gate`), and `release check`'s closing gate are in scope. (4) Whether 'orchestration' is safe as a component name when `orchestration-ring` is already a layering (with a ring value `orchestrator`) and 'agent orchestration layer' is already an alias of `supervision`, whose meaning calls it the top of a wider orchestration layer that includes runner, workflow and mailbox.

**Evidence**

> plans/backlog/p-lfvyehvvx7-rename-the-upper-supervisor-layer-to-orchestration-and-clear-the-name-clashes-two-supervisor-components-and-three-gates.md:23 - the row says old role ids in events need a decision and that it needs a shaper before a plan; it names no new gate names
> plans/discussions/ds-sk6z2kthec-release-stops-filling-disk-and-memory/DISCUSSION.md:201 - the rename was ruled outside that discussion and handed on as its own topic, so no decision there covers it
> packages/component-authority/model/components.yaml:492 - component `supervision`; aliases include plan-lane-pool and 'agent orchestration layer' (lines 494-499)
> packages/component-authority/model/components.yaml:301 - component `run-supervisor`, with aliases attempt-supervisor and supervisor-process
> packages/component-authority/model/layers.yaml:67 - `orchestration-ring` is an existing layering; `orchestrator` is one of its values (line 83)
> packages/supervision/rust/src/wake.rs:503 - supervisor head roles are minted as `head:supervisor-<name>`
> packages/questions/rust/src/usecase.rs:28 - question cancel rights match the recorded role prefix `head:supervisor`
> core/watcher/definitions/session-gone.query.json:38 - a watcher definition selects heads by the prefix `head:supervisor-`
> packages/run-supervisor/contracts/receipt.v1.json:14 - durable receipts use `synthesizedBy: supervisor` for the run supervisor, a second recorded meaning of the word
> core/config-standard/supervisor.yaml:4 - config block `supervisor:`; packages/run-supervisor/rust/src/controller/launch.rs:629 - run-supervisor reads its machine floors from that block
> docs/platform/component-boundary.md:125 - the `supervision` row claims 'portfolio status and plan lane pool' (also components.yaml:532 and system-overview/spec.md:288)
> packages/run-supervisor/rust/src/lanes.rs:30 - the pool code, including GATE_POOL, is in run-supervisor; the run-supervisor row (component-boundary.md:117) does not mention lane pools
> docs/platform/supervision/spec.md:15 - the supervision spec also lists 'the lane pool' as canonical to it, and line 59 names the `fgos slots` lane pool read
> docs/platform/run-supervisor/spec.md:42 - 'Gate' is `fgos internal gate`, the process root of an agent (launch gate)
> docs/platform/session-host/spec.md:223 - the release gate takes a seat from the `gate` pool before `release run` / `release check`
> packages/host-runtime/contracts/command-manifest.json:1917 - `fgos gate` is the human gate door, a further meaning the row's count of three does not include

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Rename the upper supervisor layer to orchestration and clear the name clashes: two supervisor components and three gates
> 
> 
> # Why
> 
> Owner asked in the chat of shaper ds-sk6z2kthec on 2026-12-01. Two things are called supervisor (component supervision with the LLM supervisor head at layer 8, and run-supervisor at layer 4) and three are called gate (launch gate, land gates, release gate). Also the component-boundary row of supervision claims a plan lane pool although the seat and gate pools live in run-supervisor lanes.rs.
> 
> # Done when
> 
> The upper layer is named orchestration, each remaining name (supervisor, gate) means one thing, and the component-boundary row states where the lane pools live. Callers move and the old names are removed in the same change.
> 
> # Notes
> 
> Size seen by the shaper: fgos supervisor in about 200 files, head:supervisor role ids in about 100 files plus recorded events, so the old role ids in events need a decision. Facts: round 5 of plans/discussions/ds-sk6z2kthec. Needs a shaper before a plan.

**Open point**

> (1) Scope of 'the upper layer': only the component id `supervision`, or also the verb `fgos supervisor`, the head persona and role `supervisor` / `head:supervisor-*`, the skill `fgos-supervisor`, the config block `supervisor:` and the `fgos.supervisor.*` observe kinds; and therefore which component keeps the word 'supervisor'. (2) Recorded `head:supervisor-*` role ids: keep reading the old ids, migrate them, or let them lapse, given that the row also asks for old names to be removed in the same change. (3) The target name of each gate, and whether the fourth meaning, the human gate (`fgos gate`), and `release check`'s closing gate are in scope. (4) Whether 'orchestration' is safe as a component name when `orchestration-ring` is already a layering (with a ring value `orchestrator`) and 'agent orchestration layer' is already an alias of `supervision`, whose meaning calls it the top of a wider orchestration layer that includes runner, workflow and mailbox.

Source: p-lfvyehvvx7
