---
id: p-qshb4uhujq
title: "Clear the 20 remaining component-authority violations: crate roots read as imports, portfolio.rs layering, three ring and consumer model values"
status: done
statusC: done
priority: P1
area: component-authority
workType: task
created: 2026-12-17
createdBy: agent:claude-c4po@fg-server
---

# Why

fgos coding authority check --all on 2026-12-18 refuses with 20 violations and 3 problems on 2192 covered files (it was 588 on 2026-12-14; the Node part left with src/, the infra-to-kernel rule was settled 2026-12-14). They group as: (1) 12 of 15 hexagon/order-downward are crate roots, packages/supervision/rust/src/lib.rs and packages/land/rust/src/lib.rs, which hold only mod and use lines (land lib.rs is one line, pub mod land;) yet are classed use-case and read as use-case importing infra; (2) packages/supervision/rust/src/portfolio.rs (domain) imports pending.rs (infra) and portfolio_verdict.rs (use-case); (3) apps/fgos/src/wiring/land.rs imports crate::routing::Call, one edge counted three times (hexagon, stack, orchestration-ring); (4) packages/execution/engine/src/confinement/* ring none calling dispatcher, model value of agent-confinement; (5) three consumer-without-edge: host-surface CTR003 and CTR006 into runner, event-store into human-gate. Supersedes p-rdl2guk75f, whose 588 and 19-unchecked numbers are stale.

# Done when

fgos coding authority check --all answers no violation and no problem, each fix being a model value, a declared edge or a code change, and no violation silenced by a new exception unless it names its reason. The crate-root question is answered once (classify lib.rs by role in the model, or the check does not count mod and pub use as an import) and the answer lands in docs/platform/component-authority/spec.md section 7. portfolio.rs reads pending through a port.

# Notes

Planner decides group (1): classify lib.rs by role is preferred because it changes no general rule; changing the checker is a rule change and needs the owner. Group (2) is code and sits next to p-kf4qq3kn5x (land guard) and p-swtkbr2abm; check footprint overlap on packages/supervision before ready. Model changes go through fgos coding authority declare and may need owner approval (--approved-by). Keep the plan draft.
