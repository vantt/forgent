---
id: p-yd2a2j6ruy
title: Backlog area check finds the component model through the one authority model door
status: done
priority: P3
area: component-authority
created: 2026-12-01
createdBy: lead:fgos-qwwp@fg-server2
---

# Why

apps/fgos/src/wiring/portfolio.rs load_area_model keeps its own model-directory lookup (MODEL_DIR, then repo_root/.fgos/authority/model) beside wiring/authority.rs model_dir(), which resolves .fgos through the invocation-root door. In another project's linked worktree where .fgos is not at the tree root the two disagree and the area check is skipped without notice. model_dir cannot be called from portfolio.rs today because the test crates include portfolio.rs by #[path] and authority.rs imports crate::routing and super::questions.

# Done when

model_dir lives in one leaf module both authority.rs and portfolio.rs call (no second lookup), the area check in a linked worktree of a non-fgOS project finds that project's model, and a test proves it.

# Notes

Found by the review of the phase that made every backlog item name its component (plans/261127-1247-component-authority-layerings/reports/lead-261201-2119-phase-11-every-item-names-its-component.md). Also: copy_tree is written separately in apps/fgos/tests/backlog_add.rs, portfolio_check.rs and doc_locate.rs; a shared test helper would remove the copies.

2026-12-07 (secretary, owner confirmed): done by plan 261205-2102-component-authority-active-gate, landed at fec1020de7 (closing report in that plan's reports/). What is still open after the next release is activated is row p-xpd3c42wr7.
