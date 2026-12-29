---
id: p-yq5c3ffg3c
title: Two machines edit one work item at the same time and one accepted write is dropped with no notice
status: proposed
area: work-item
workType: bug
created: 2026-12-26
createdBy: shaper:fgos-xx3z@fg-server2
---

# Why

A write that was answered as done can have no effect: when two machines edit one item from the same version, the fold keeps one event and drops the other, even when they change different fields, and nobody is told. Replaying the record of fg-server2 (7,511 work-item events, 2026-12-10 to 2026-12-25) found 27 dropped events; 6 of them, in 2 cases, lost a real intent: the merge link and the wontfix status of p-2gepw5ndww (2026-12-23), and a parked status of plan 261225-1225 that the other machine's ready overrode (2026-12-25).

# Done when

Concurrent edits of different fields or different links of one item are both kept. The same field with the same value counts as done. The same field with different values has one winner, the same on every machine, and the loser is recorded as a conflict and reported to the writer. Replaying the two real cases loses nothing silently. The items whose state changes under the new rule are listed before it takes effect, and no closed item reopens by itself.

# Notes

Where: fold_converging and apply_converging in packages/work-item/rust/src/model/view.rs. docs/platform/event-store/spec.md section 12 already asks for a recorded conflict. Two machines on different rules would compute different states, so both must be on the same release before the rule applies. Split from discussion ds-oeexio66vo on 2026-12-26: the owner set the Event Store as a store only, so what a concurrent edit means belongs to work-item.
