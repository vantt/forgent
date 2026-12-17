---
id: p-kf4qq3kn5x
title: Land plan-file guard judges any pack's plan model, not plans/<name>/plan.md and plan-v1 only
status: done
statusC: done
priority: P3
area: coding-pack
workType: task
dependsOn:
  - p-swtkbr2abm
created: 2026-12-17
createdBy: agent:claude-c4po@fg-server
---

# Why

The land consent hook (apps/fgos/src/wiring/land.rs:249) and the head land frame call fgos_supervision::plan_guard, which hard-codes the path plans/<name>/plan.md, the marker `contract: plan-v1`, and the keys footprint, host, lead, planner and base. Other domains may have a different plan model. Today domains/marketing and domains/council have no plans or footprint, so there is no second model to test against; the owner decision of 2026-12-15 (Q4) says plan frame and admission are platform, contract content is the domain's.

# Done when

The `contract: <id>` value in plan frontmatter selects a plan model that a pack declares in pack.yaml (file glob, envelope keys, content check verb); the guard keeps the platform envelope (claim, host, footprint, marker) for any declared model; is_plan_file is no longer hard-coded; land and the head land frame gain no command runner and no new step; coding's plan-v1 is the first declared model.

# Notes

Needs an owner decision before work: it touches the claim and host trust boundary (rule: Beyond the rule asks once, before ready). Depends on the plan-contract verb row. Option B on the table: leave the guard as is until a second domain needs a plan model. Preserve the owner test: the guard stays in core only for what breaks an invariant (two leads on one plan, a branch widening its own footprint).
