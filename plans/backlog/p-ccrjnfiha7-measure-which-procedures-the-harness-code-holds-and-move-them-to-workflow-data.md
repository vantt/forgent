---
id: p-ccrjnfiha7
title: Measure which procedures the harness code holds, and move them to workflow data
status: proposed
area: supervision
workType: task
created: 2026-12-23
createdBy: shaper:fgos-xprx@fg-server2
---

# Why

The owner finds that the harness carries too many procedures (discussion ds-36yq5wi7h7, 2026-12-23). The settled direction there is that code keeps only what must never go wrong (permission, irreversible steps, owner consent, records and evidence) and checks the milestones a workflow declares, while the procedure of a kind of work lives in the workflow file. That discussion slims the text; the code side is not measured yet.

# Done when

A discussion holds a measured list of the procedures found in product code, each marked keep in code, move to workflow data, or delete, with its reason and its evidence; and the owner has settled which of them are done.

# Notes

Start by measuring, not by moving. First places seen, read only and not judged: seam_step, coding_routes and the lead admission wait in apps/fgos/src/wiring/supervision.rs, which know role names and the coding domain. Best started after the plan of ds-36yq5wi7h7 lands, because that plan gives the procedures a place to move to. Source of the request: discussion ds-36yq5wi7h7, section 3 rows 22 and 23.
