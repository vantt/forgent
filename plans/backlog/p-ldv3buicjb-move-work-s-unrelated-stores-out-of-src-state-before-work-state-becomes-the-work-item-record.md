---
id: p-ldv3buicjb
title: Move Work's unrelated stores out of src/state before work-state becomes the work-item record
status: proposed
priority: P2
area: component-authority
parent: p-3ulx4375vx
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-04
createdBy: shaper:fgos-zy3l@fg-server2
---

# Why

The work-state row is being renamed work-item and narrowed to the work item record (ds-3in4yb5thk row 44: the owner chose the name `work-item` for the existing `work-state` row, kept `work-state` as an alias, and narrowed the row to the item record). src/state also holds stores that have nothing to do with a work item: knowledge-registry.mjs, porting.mjs and porting-store.mjs, graph-metrics.mjs, hot-lock.mjs. If they stay, the narrowed row keeps owning them under a name that no longer fits, or they are deleted by accident with Work's store (criterion 8a).

# Done when

Each of those modules has an owning component-authority row whose meaning fits it (an existing row where one fits; a new one only through the owner's answered question), every caller moved, the old path removed in the same change (L10), and the work-item row owns only the record.

# Notes

Found in ds-3in4yb5thk row 44 (b): work-state mixes six jobs; row 44 L25 (2) said the unrelated stores leave for their own owners as a separate item, which had not been opened. Must land before or with set A's plan, which narrows the row.
