---
id: p-mekssqwdnq
title: The work-item component and the ordering of work move out of core into the portfolio pack
status: proposed
area: work-item
workType: task
discoveredFrom: p-p2fgejsyoe
created: 2026-12-24
createdBy: shaper:fgos-oucg@fg-server2
---

# Why

Managing work is not core: the owner decided on 2026-12-24 (discussion ds-zbaxjxckhe) that the work-item record and the ordering of work belong to the work-management pack, while graph stays core. Today packages/work-item sits in core. The workflow engine is almost free of it: its one tie is the stage list it embeds at build time from the work-item vocabulary contract (packages/workflow/rust/src/definition/validate.rs). Supervision reads items directly in 6 files, and the fgos host uses the crate in 14 files under apps/fgos/src/wiring.

# Done when

The work-item crate, its contracts and the ordering of work live in the work-management pack. The workflow engine builds and runs with no work-item present. Core components, supervision included, do not depend on the pack: they ask what work is next through a port. graph stays in core and knows nothing of work items. Every caller is moved and the old path is deleted in the same delivery. The fgos backlog door behaves as before.

# Notes

Source: ds-zbaxjxckhe section 3 (Work-item thuoc core hay pack), measured by reading code on 2026-12-24. The ordering itself already lives in work-item (query/order.rs, value.rs, unblock.rs); supervision only asks and filters. Hard part: 13 of 17 files of packages/supervision/rust/src call portfolio or pull_order, so the port comes before the move; about 4,700 of 9,250 lines look like the pack's side, sorted by file name and imports, not by a full read. The coding pack's precedent is that the host does not run pack code in its own process; the cost of that for the 14 host files is not measured. Pack name portfolio is proposed, not yet confirmed by the owner.
