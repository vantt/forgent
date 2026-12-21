---
id: p-na6mvie6vs
title: "npm test inside a confined head still ends with no test run: staging the git addon fails with EROFS under .fgos/runtime/git-addon when no fresh staged addon exists for the checkout"
status: done
statusC: done
area: agent-confinement
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Live proof of head-grants criterion 6 on release 42ba2c284b23 (2026-12-21): in a confined secretary head and in a confined supervisor head, `npm test -- test/scripts/check-decision-citation-drift.test.mjs` exits 1 with 0 tests run: run-tests ERROR: no test was run, the native addon and host binary could not be staged (EROFS, mkdir under .fgos/runtime/git-addon). Phase 04 of plan 261220-0011 made the run fail loudly but assumed the staged addon is reused; here it is not, and the cage cannot stage a new one.

# Done when

`npm test -- test/scripts/check-decision-citation-drift.test.mjs` runs and passes (26 tests) in a confined supervisor head and in a confined secretary head on the activated release, either because the addon is staged outside the cage before the head starts or because the stage path is writable in the cage; one owning test covers the chosen path.

# Notes

Evidence: probe heads secretary-probe and supervisor-probe on 2026-12-21. The loud failure works; the smoke itself does not. Row p-sqoycz664j was closed on the premise that the addon stage already works in a cage.
