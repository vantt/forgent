---
id: p-ein2j3mkf7
title: "Land gate fails often: 25 land-gate-failed friction records in 3 days; find the causes and remove the avoidable ones (land, P1)"
status: done
statusC: done
priority: P1
area: land
workType: task
created: 2026-12-18
createdBy: agent:claude-c4po@fg-server
---

# Why

fgos friction rank shows class land-gate-failed 25 times across 26 refs between 2026-12-13 and 2026-12-15, the top land friction of the month, next to merge-failed-unclassified (8) and capacity-held (7). A failed gate sends a lead back through verify and land, and each retry holds the merge slot. The causes are not yet split into: trunk red the branch did not cause, a stale or missing build, a test selection miss, load or timeout, and a real defect. Open rows already touch single causes: p-3ycelhhfa5 (stale test not selected), p-cjwu5qtesl (no clippy at the gate), p-egzfva5zkx (ETXTBSY under the gate), p-4k7nx6y7yu (trunk red). Evidence for the split does not exist yet; the first job is to measure it.

# Done when

The 25 records are read and grouped by cause with counts, each group naming the existing row that owns it or a new row. The avoidable groups get one plan with a fix per group, and a re-measure after the fix shows the class count falling (or says what still remains). No new gate, flag or retry loop is added for a cause the existing doors can remove (L10, RUL104 (better, not bigger)).

# Notes

Read first: fgos friction list for class land-gate-failed (detail text of each record), docs/platform/land/spec.md, core/instructions/ready-plan-runs-unattended.md (baseline-relative closing gate, D-ADR0086 (closing gate measured against the branch point)), plans/reports/analysis-261211-1052-land-tail-measures-and-friction-gap.md. Related: p-6zzm6c3fxc and p-szbeke5db4 (git-timeout), p-4k7nx6y7yu (trunk red). Keep the plan draft; the owner decides when it runs.
