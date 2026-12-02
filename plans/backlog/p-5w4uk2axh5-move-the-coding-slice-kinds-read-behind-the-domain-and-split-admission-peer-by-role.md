---
id: p-5w4uk2axh5
title: Move the coding slice-kinds read behind the domain and split admission-peer by role
status: proposed
priority: P3
area: workflow
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

workflow keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

src/workflow/propose-classify.mjs no longer reads domains/coding/slice-kinds.yaml from core (domain-scope isolation count 1 to 0); src/workflow/admission-peer.mjs loses its held hexagon exception; the reports show no violation in workflow paths.

# Notes

Files listed under workflow in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.
