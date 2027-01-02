---
id: p-glmzknp2b6
title: "discovery has no backpressure: supervisor.maxDiscoveries counts only running discoveries, so settled discussions nobody has used still let new ones open"
status: proposed
area: supervision
workType: task
created: 2026-12-28
createdBy: agent:claude-33tl@fg-server
---

# Why

The keeper opens discovery for committed rows with no plan or discussion, limited by supervisor.maxDiscoveries. That limit counts running discoveries only (docs/platform/supervision/spec.md, Discovery start). Open or settled discussions and ready plans take no place, so if discovery finishes and leaves five items that no planner or implementer has taken, the keeper keeps opening more, and the work is wasted before it is used.

# Done when

Discovery start also counts discussions and plans that are settled but not yet taken by a planner or lead, against a limit read from configuration; a test proves discovery stops at that limit and resumes when one is taken; the supervision spec states the rule.

# Notes

Raised by the owner on 2026-12-28 while maxDiscoveries was 0. The numeric limit and what counts as unused are the owner's to confirm.
