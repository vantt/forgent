---
id: p-mle4cta4rt
title: "Run the confinement live after-table: declared verify commands, friction record, mail send and questions answer inside confined heads on a release containing 180703e57d"
status: done
priority: P1
area: agent-confinement
created: 2026-12-08
createdBy: supervisor:fgos-5xp6@fg-server2
---

# Why

Plan 261124-1853-confinement-to-rust closed on 2026-12-08 with acceptance criterion 4 only partly met: the before table and the pid-namespace evidence exist in its integration.md, but the live after-table rows never ran, because they need an activated release and head sessions that a lead cannot start. The criterion carried no core/debt-ok mark, so it counts as core.

# Done when

On an activated release that contains 180703e57d, the plan's declared verify commands, friction record, mail send and questions answer (from the secretary) each succeed inside a confined head, and test/live/head-grant-probe.live.mjs passes in a confined supervisor and secretary; the results fill the after table in plans/261124-1853-confinement-to-rust/reports/integration.md.

# Notes

Named debt in plans/261124-1853-confinement-to-rust/reports/lead-261208-1031-confinement-closing-report.md. Runs after the next rc release (standing order 2026-12-07 step 2).

Closed 2026-12-09 by plan plans/261208-1813-confinement-live-after-rc (owner answer q-wq56vloqrf, option A): the after
table in plans/261124-1853-confinement-to-rust/reports/integration.md is filled. Named debt: the npm smoke in the cage
and the secretary-to-supervisor mail are rechecked by p-sqoycz664j; the probe rows by p-dmuwwx53qu and p-u7t6ws4ezy.
