---
id: p-ieorhtfdmv
title: "Live proof: merge consent by plan footprint, re-measure over 80 non-merge commits"
status: proposed
priority: P2
area: human-gate
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1049-merge-consent-plan-footprint landed (777fcb15b7). Its criterion 5 is provable only on the activated release: high merges inside an admitted plan footprint should decide auto with reason approved-scope.

# Done when

After a release carrying 777fcb15b7 activates, the supervisor measures the next 80 non-merge commits on main and records how many high merges asked versus ran under approved-scope, compared with the plan's before-measure.

# Notes

Owner: supervisor. Source: plans/261218-1049-merge-consent-plan-footprint/reports/lead-261218-1641-merge-consent-plan-footprint-closing.md. Also re-run criterion 4 proof (fgos doc locate --draft 'merge consent plan footprint' returns the human-gate spec) once the doc-locate index is ready; at land it answered partial: index starting.
