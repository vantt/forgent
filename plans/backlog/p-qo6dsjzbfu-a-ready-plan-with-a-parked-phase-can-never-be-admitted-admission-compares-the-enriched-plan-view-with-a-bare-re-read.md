---
id: p-qo6dsjzbfu
title: "A ready plan with a parked phase can never be admitted: admission compares the enriched plan view with a bare re-read"
status: proposed
priority: P1
area: supervision
created: 2026-12-02
createdBy: supervisor:fgos-drlv@fg-server2
---

# Why

Every supervisor wake since 2026-12-02 20:11Z refused tier-1 plan 261202-1059 with publish-failed:admission-plan-stale (fgos.supervisor.wake spans in .fgos/observe/records). The portfolio reader attaches each parked phase park line from its phase file (attach_parked_at, apps/fgos/src/wiring/supervision.rs), but HostAdmission::admit compares that Plan with portfolio::read_plan of the plan.md text alone, which leaves Phase.parked empty, so the two never compare equal while any phase is parked. Admission is blocked with no event that names the real cause; help events kept asking to admit it for hours.

# Done when

A ready plan whose phase table holds a parked phase is admitted by the wake door when nothing else holds it, and a real change to plan.md between read and publish still refuses admission-plan-stale. One owning test in apps/fgos/tests/supervision_verbs.rs covers both.

# Notes

Fix options: compare with the same enrichment on both sides, or compare only frontmatter and phase table fields read_plan yields. Workaround used: lift the parked phase once its lifter is done.
