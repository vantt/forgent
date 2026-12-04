---
id: p-5w4uk2axh5
title: Move the coding slice-kinds read behind the domain and split admission-peer by role
status: done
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

Done by plan 261204-0149 tier 6 (full gate green at c68dc41f42, release check c-26206-1796342633832; on main 8f8b0f24f0). Landed ec66a438af (propose reads slice kinds through domainCatalog sliceKindsPath and activity roles from the guide; domain-scope 0 in workflow) and f97fa4e9f1 (admission-peer.mjs exception removed: it is an adapter, the default infra, so no split by role was needed). Closing report: plans/261204-0149-tier-6-workflow/reports/lead-261204-0736-closing-report.md.
