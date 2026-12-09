---
id: p-m6gudauaug
title: "Component authority acts at every stage: coding runs locate and check before land, the model matches the code, placement debt is cleared (component-authority, P1; owner 2026-12-08)"
status: proposed
priority: P1
area: component-authority
created: 2026-12-09
createdBy: owner:tetcu
planner: head:planner-p-m6gudauaug
host: fg-server-sqs7es
---

# Why

Plan 261205-2102 made `fgos authority check` judge plan review, land (new edges) and release (score). Nothing tells a coding agent to run `authority locate` before adding a module or `authority check --diff` before landing, so a layering violation costs a whole land cycle. The model can also drift from the code (status, door and contract ledgers), and placement debt stays open (src/util, plugins/).

# Done when

- Coding skills run locate before a new module and check --diff before land, with a test showing a violating diff refused at that step.
- p-umgnowaomw, p-jue66ckosx, p-gyn72duyeg and p-5t2dc4k7va are done.
- p-3kjg52xfaa and p-f5cdjbk5lq are done.
- design-principles text no longer names the deleted Node guards.
- Not in it: p-peokivdmox, p-54zqhvv3rd, p-2lb5zjj7wq, p-43k6sgxn66.

# Notes

Handoff: plans/reports/handoff-261208-2330-planner-component-authority-everywhere.md. Prior art: ds-zfqskcns7j, plan 261205-2102 closing report. Footprint must avoid land.rs, .fgos/config.yaml and head_request.rs while the umbrella holds them.
