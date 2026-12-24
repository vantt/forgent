---
id: p-qlbwhu5zwd
title: Nothing starts coding/investigate for a committed bug item
status: done
statusC: done
area: supervision
workType: task
discoveredFrom: p-6iycmpub6m
created: 2026-12-23
createdBy: lead:fgos-xjje@fg-server2
---

# Why

The registry routes a bug at item:init to coding/investigate, a case runner with no maxRounds, so its record holds and the keeper never starts it. Plan 261222-1720 starts only case runners that state maxRounds.

# Done when

A committed bug item with no plan and no discussion gets its investigation started without a person, within a stated limit, or the owner decides it stays manual.

# Notes

Found by the validation of plan 261222-1720 (unit-run-1798014723026-47535402). Discussed in ds-36yq5wi7h7.
