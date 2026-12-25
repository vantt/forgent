---
id: p-wfpcburno7
title: A land is refused by another plan's dirty rendered files sitting in the main checkout
status: proposed
area: git
workType: bug
created: 2026-12-25
createdBy: agent:shell-g7e2@fg-server2
---

# Why

The land gate judges the main checkout's dirty paths against the paths that differ between the target tip and the candidate plus the land's declared footprint (packages/git/rust/src/land.rs:490-570 main_checkout_overlap, :600-610 land_gate, refusal at :112; the land crate's early check at packages/land/rust/src/land.rs:1348-1360). Facts written through the work-item door render into plan.md frontmatter and phase tables, and are landed by fgos backlog checkpoint once at a checkpoint (core/instructions/writes-to-main.md), so between checkpoints the main checkout holds dirty rendered files that belong to other work. A footprint glob over plans/** or a candidate that differs from the target on such a path then refuses a land that will not write that path at all, and the refusal names a file of a plan the caller does not own. 5 records since 2026-12-22 under main-checkout-dirty-overlap, the newest 2026-12-25T04:21Z, two of them at the step 'sync (fast-forward main)'; the main checkout is dirty of exactly this kind right now (.fgos/distribution.json modified, three .fgos/config.yaml.fgos-backup-* untracked). It hurts Ship Faster (core/instructions/product-priority-order.md:21) because the head must stop, find another plan's dirty file and reason about whose field it is before it can land anything.

# Done when

A land whose candidate writes none of a dirty main-checkout path is not refused by that path, and the rendered status files of a plan that has not checkpointed stop refusing other heads' lands (or nothing leaves them dirty on main between checkpoints). A proof in packages/land/rust/tests/land.rs or packages/git/rust/tests/land_push_catch_up.rs covers both the footprint-glob case and the other-work rendered-file case, and main-checkout-dirty-overlap records no new friction for seven days.

# Notes

Distinct from the open row p-gfclyktgb4: that one is a dirty path whose working bytes already equal the incoming blob; this one is a dirty path whose bytes differ and which the land will never write, on a checkout the caller does not own. Land the relation as a --related edge, never a dependency.
