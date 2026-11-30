---
id: ds-mqxkeqf44j
title: "Stabilize fgOS step by step, from the lowest layer up"
status: open
source:
  - p-srf5nqbodo
created: 2026-11-30
---

discussion: open

## Request from the owner (2026-11-30, in the secretary's chat)

Too many plans run in parallel and none finishes, because the infrastructure and the working mechanisms under them keep blocking; more lanes make it slower. The owner wants fgOS to be stabilized in steps: finish what is under, make it stable, then go up, so that no work is "all started and none done". Running plans are the supervisor's job (see plans/standing-orders.md). This discussion decides how to proceed in steps.

The owner asks for someone to run a series of small agents that scan the systems (component, layering) from the lowest layer up, identify the backlog that has piled up, and settle each item fully.

## What to settle

1. The order of the layers and components, lowest first, taken from the component-authority model (layerings, stack), not from age.
2. For each layer: the small read-only scans (one agent per layer or component), what each must report (open backlog rows, discussions, plans, defects, half-done work, with evidence), and the stop rule.
3. For each layer: what "stable and done" means in checkable terms, and what must close before the next layer starts.
4. How November work is treated first (standing order of 2026-11-30 10:05).
5. Hand-off: an ordered list for the supervisor. This discussion opens no plan.

## Constraints

- Read-only scans only; no code, plan or backlog edits by the scanners.
- No new plan is opened while this runs (standing order 11:20).
- One owner question at a time in the five-part form, batched; the owner has asked to discuss this step by step with the secretary.
