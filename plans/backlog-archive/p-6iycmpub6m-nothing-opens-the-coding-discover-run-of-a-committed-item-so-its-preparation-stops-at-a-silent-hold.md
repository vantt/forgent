---
id: p-6iycmpub6m
title: Nothing opens the coding/discover run of a committed item, so its preparation stops at a silent hold
status: done
statusC: done
area: supervision
workType: task
discoveredFrom: p-5qreqhts4k
ceiling: execute
created: 2026-12-22
createdBy: lead:fgos-loy5@fg-server2
---

# Why

The preparation pull projects a coding/discover record for every committed item with no plan and no discussion. Its workflow has runner kind case and no door opens a case for an item, so the record only carries hold case-runner:coding/discover. On 2026-12-22 the project had 298 such records on fg-server: none of them moves unless a person or a head starts it by hand.

# Done when

It is decided who opens the case of a case-run hop (coding/discover first) and within which cap, and a committed item whose ceiling reaches plan gets its discovery started that way without a needs-judgement event; one test at the layer that decides it proves it.

# Notes

Taken out of p-5qreqhts4k, whose other half (the false needs-missing event) is on main in ac9c471ae5; plan 261220-1401 criterion 6 left this half as named debt. Code: packages/workflow/rust/src/records.rs records_of_item, domains/coding/workflows/discover.yaml. Plan 261222-1138 settles what discovery writes, not who starts it. A cap is part of the choice: starting all 298 at once would flood the worker lanes.
