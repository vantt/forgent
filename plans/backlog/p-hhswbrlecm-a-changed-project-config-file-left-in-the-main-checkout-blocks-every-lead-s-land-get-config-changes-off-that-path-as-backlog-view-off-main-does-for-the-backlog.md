---
id: p-hhswbrlecm
title: "A changed project config file left in the main checkout blocks every lead's land: get config changes off that path, as backlog-view-off-main does for the backlog"
status: proposed
area: config
workType: task
source:
  - discussion:ds-7hwyqa42ms
created: 2026-12-31
createdBy: secretary:fgos-zcjm@fg-server
---

# Why

Owner, 2026-12-31 (secretary chat): there is a problem like the one plan 261231-1228-backlog-view-off-main solves, this time with config: it blocks main and leads cannot commit. Seen the same day on fg-server: .fgos/config.yaml sat modified and unlanded in the main checkout (mailbox.remote.bodyRef removed), and a head reported that the main checkout could not catch up with origin so lands from the machine could be refused. .fgos/distribution.json was modified there too.

# Done when

A config change made on any machine or by any head never leaves the main checkout in a state that refuses another head's land or catch-up with origin, and the change itself is not lost.

# Notes

Needs shaping: which config changes must be shared through main and which are per machine; who lands them. Related rows: p-lg2tc6b7rz (owner-approved patches stall on an unlandable config file), p-fvcfka7scy (split the config files), p-wfpcburno7 (dirty rendered files refuse a land). Prior discussion to reuse: plans/discussions/ds-qrbrstb7ej-backlog-view-off-main/DISCUSSION.md.
