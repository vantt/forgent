---
id: p-4wrkklzve5
title: "Fast-lane hardening in one plan: a lock between check and land, a lead cap that honours the reserve, lead start after the plan commit reaches origin, and the live proof (supervision, P1)"
status: done
statusC: done
priority: P1
area: supervision
workType: task
created: 2026-12-19
createdBy: agent:claude-oug5@fg-server
---

# Why

The owner asked on 2026-12-19 to group these open rows into one plan and start a planner for it. Three open rows all concern the fast-lane door; the live proof p-blfp65bwfp can only pass once the two faults are fixed, so order it last.

# Done when

Each child row meets its own Done when with one owning proof per behaviour; the plan cites all three under source so each closes through it; the live proof is recorded as a [core][live-proof] follow-up if it can only run on an activated release.

# Notes

Children are linked with --parent to this row. The planner reads each child row for its Done when. Keep the plan draft; never set it ready (the fg-server supervisor would admit it). Children: p-cogpl73u3o, p-g7ncliattc, p-blfp65bwfp
