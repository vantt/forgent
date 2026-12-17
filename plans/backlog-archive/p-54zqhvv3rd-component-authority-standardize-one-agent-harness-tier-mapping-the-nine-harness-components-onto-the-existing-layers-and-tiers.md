---
id: p-54zqhvv3rd
title: "Component-authority: standardize one agent-harness tier, mapping the nine harness components onto the existing layers and tiers"
status: wontfix
statusC: dropped
priority: P1
area: component-authority
created: 2026-12-01
createdBy: secretary:fgos-y2re@fg-server2
---

# Why

The owner asked on 2026-12-01 whether component-authority should gain one more layer that standardizes a tier of the agent harness. The article https://www.mindstudio.ai/blog/what-is-agent-harness-architecture-explained names nine harness components: model interface, tool registry, context manager, planning module, execution engine, memory system, feedback and observation loop, safety and guardrails layer, orchestration layer. packages/component-authority/model/layers.yaml today has five code layers (entry, use-case, infra, domain, kernel) and tiers 0 to 9. A first read of tier names suggests most components already have a home (dispatch and execution core, run supervisor, workflow, event store, skill and domain), while context manager, planning and guardrails have no clear one. This was read from tier names only, not verified against code or specs.

# Done when

A settled discussion maps each of the nine components to an existing layer or tier, or names exactly one new tier or layer with its rule, and says why the others need none. If a new tier is chosen, the model files and checks change through a plan.

# Notes

Source: owner via Miu, 2026-12-01, answer B (row only, no shaper yet). Needs a shaper discussion before any plan. Runs after Step 1b and the component-authority lane in plans/standing-orders.md. Under RUL104 (better, not bigger) the owner chooses before anything new is added. Related: p-esa3lau6kd, p-2lb5zjj7wq.
