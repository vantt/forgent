---
id: p-g7ncliattc
title: fgos supervisor fast-lane starts the lead only after its plan commit has reached origin
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-4wrkklzve5
created: 2026-12-16
createdBy: supervisor:fgos-p2sr@fg-server2
---

# Why

On 2026-12-16 the verb failed for both rows it was given. For p-nsvu76fsx7 it landed the plan on local main and started the lead before the commit was on origin, so the start was refused because the plan was not at the trunk tip. The plan was left running with a claim and no lead. For p-ruv3qjcgpj the claim was refused lock-busy, which left plan.md saying running with a lead while the store said ready with no claim. A supervisor had to repair both by hand.

# Done when

After fgos supervisor fast-lane lands a plan, the claim and the lead start run only once origin holds the commit. A busy lock at the claim is waited out, or the answer names the hold and plan.md and the store agree. A test covers a push that finishes late and a busy claim.

# Notes

Friction class fast-lane-start-before-push. Cause of the first failure is confirmed by the same start succeeding after fgos land --catch-up; the source of the lock-busy was not traced.
