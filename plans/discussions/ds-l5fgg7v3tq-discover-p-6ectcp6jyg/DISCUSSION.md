---
id: ds-l5fgg7v3tq
title: "Discovery: The skill assembly render (`src/setup/skill-wrappers.mjs`) moves to Rust, so the door row `skill-generated-stamp` has an owner (distribution, priority high; source: owner via the manual supervisor, 2026-11-24)"
status: settled
source:
  - p-6ectcp6jyg
created: 2026-12-24
case: wf-run-1798151974876-8b0f573a
---

# Discovery: The skill assembly render (`src/setup/skill-wrappers.mjs`) moves to Rust, so the door row `skill-generated-stamp` has an owner (distribution, priority high; source: owner via the manual supervisor, 2026-11-24)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Move the skill assembly render (assembly into .agents/skills, the .claude/skills wrappers, the plugins/fgOS/skills mirror) from scripts/lib/skill-wrappers.mjs to Rust, reusing skill_stamp.rs, then delete the Node file and the door row skill-generated-stamp. The item's paths are stale: src/ is gone, the file moved to scripts/lib and registrations.mjs was deleted.

## 4. Quyết định đã chốt

**D1**

> Scope is the skill render only; the instruction projection (scripts/lib/instruction-projections.mjs), which the item does not name, stays in Node and is still run by npm run build:skills.

**D2**

> Keep today's refusal order: owned-name, foreign-directory and symlink checks plus the instruction projection compute all run before the first skill write.

**D3**

> npm run build:skills stays the entry point, because the regenerate chain in .fgos/config.yaml calls it.

**D4**

> For the planner: the render is repository tooling, so prefer a repository-only Rust entry over a new shipped fgos verb.

**D5**

> The Node tests that import ownedSkillNames or generateWrapperContent move to Rust or judge the rendered output; each behaviour keeps one owning proof.

## Hand-off

**Outcome (the item as written)**

> The skill assembly render (`src/setup/skill-wrappers.mjs`) moves to Rust, so the door row `skill-generated-stamp` has an owner (distribution, priority high; source: owner via the manual supervisor, 2026-11-24)
> 
> 
> # Why
> 
> The door row `skill-generated-stamp` (severity high) says "the render moves to Rust (no step owns that: the render is repository tooling)". The stamp and owned-name rule live twice: `packages/distribution/rust/src/skill_stamp.rs` and `src/setup/skill-wrappers.mjs`, tied only by the vectors of `skill-stamp.v1.json`.
> 
> # Done when
> 
> The render is written in Rust over the existing `skill_stamp.rs`, the Node twin and its callers (`src/setup/registrations.mjs`) are gone, and the row's `retiredBy` names this item and then the row is removed.
> 
> # Notes
> 
> Fast path: do not wait for phase 0 of `261124-1026-harden-next-round`. Needs a discussion or a planner first.

**Verify command**

> cargo test -p fgos-distribution && test ! -e scripts/lib/skill-wrappers.mjs && test ! -e packages/component-authority/model/doors/skill-generated-stamp.yaml && npm run build:skills && git diff --exit-code -- .agents/skills .claude/skills plugins/fgOS/skills AGENTS.md

**Evidence**

> scripts/lib/skill-wrappers.mjs:583 - renderSkillSurfaces checks targets, computes the instruction projection, then assembles, wraps, mirrors and materializes the projection
> scripts/lib/skill-wrappers.mjs:23 - the render imports the instruction projection from a separate module
> scripts/build-skill-wrappers.mjs:14 - the only production caller of renderSkillSurfaces
> packages/component-authority/model/doors/skill-generated-stamp.yaml:24 - retiredBy already names p-6ectcp6jyg and the scripts/lib path
> packages/distribution/rust/src/skill_stamp.rs:237 - owned_skill_names already exists in Rust, beside generated_skill_dirs:176 and cut_frontmatter:71
> test/helpers/packaged-definitions.mjs:9 - imports ownedSkillNames from the Node render
> test/skills/fgos-mirror.test.mjs:8 - imports generateWrapperContent and ownedSkillNames from the Node render
> test/setup/skill-wrappers.test.mjs:24 - tests of the Node render
> plans/261124-1026-harden-next-round/reports/phase-00-inventory-t9.md:97 - the earlier inventory moved the render to scripts as repository tooling

Source: p-6ectcp6jyg

discussion: settled
