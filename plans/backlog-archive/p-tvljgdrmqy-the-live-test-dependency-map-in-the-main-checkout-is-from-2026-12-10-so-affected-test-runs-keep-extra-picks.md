---
id: p-tvljgdrmqy
title: The live test dependency map in the main checkout is from 2026-12-10, so affected-test runs keep extra picks
status: done
statusC: done
priority: P2
area: unplaced
workType: task
source:
  - discussion:ds-manamp7ukt
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-15
createdBy: supervisor:fgos-osxm@fg-server2
---

# Why

Plan 261213-0816-narrow-test-evidence landed narrower selection rules, but the map they read was recorded on 2026-12-10. Until it is recorded again, selections keep the old extra picks. A confined head cannot run the refresh.

# Done when

node scripts/test-affected.mjs refresh has run in the main checkout on a commit that contains 7e31d09824, and the map under .fgos/runtime names that commit or a later one.

# Notes

Owner: the owner or an unconfined session. The refresh runs the whole Node suite once; the recording of 2026-12-15 took 349 s. Source: the plan's closing report, Follow-ups.
