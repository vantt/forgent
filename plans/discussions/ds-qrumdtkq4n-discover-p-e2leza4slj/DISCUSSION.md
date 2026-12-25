---
id: ds-qrumdtkq4n
title: "Discovery: A live coding plan run writes m4/m5 records (coding domain, priority P3; source: tier-7-domain closing, named debt on a debt-ok criterion)"
status: settled
source:
  - p-e2leza4slj
created: 2026-12-25
case: wf-run-1798163412057-83f98933
---

# Discovery: A live coding plan run writes m4/m5 records (coding domain, priority P3; source: tier-7-domain closing, named debt on a debt-ok criterion)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal and proof are defined. The item's premise is partly stale: the driving skill that wrote fgos.plan.scope.checked was retired, so m4 has no writer, while the validating skill still writes m5. No record of either kind is stored. The m4/m5 rows can only be proven by a real plan run on an activated release after the writer is restored.

## 4. Quyết định đã chốt

**D1**

> Restore the per-phase fgos.plan.scope.checked record in fgos-coding-delivering, which now reviews each phase diff.

**D2**

> State that the session receiving a dispatched validation reviewer's findings records fgos.plan.defect.found when the reviewer cannot write.

**D3**

> Treat the m4 and m5 rows from a real plan run as a live-proof criterion.

## Hand-off

**Outcome (the item as written)**

> A live coding plan run writes m4/m5 records (coding domain, priority P3; source: tier-7-domain closing, named debt on a debt-ok criterion)
> 
> 
> # Why
> 
> The coding domain now declares fgos.plan.scope.checked and fgos.plan.defect.found and its driving and validating skills write them (94000bec41), but no coding plan has yet been driven through those skills on an activated release that carries them.
> 
> # Done when
> 
> fgos metrics query --def domains/coding/observe/definitions answers m4 and m5 rows from a real plan run, naming the run.
> 
> # Notes
> 
> Context: plans/261204-0552-tier-7-domain/reports/lead-261204-0937-tier-7-closing-report.md. Requested by the plan lead through the secretary under the debt-ok rule.

**Verify command**

> fgos metrics query --def domains/coding/observe/definitions

**Evidence**

> domains/coding/observe/README.md:21 - fgos.plan.scope.checked has no writer since fgos-coding-driving was retired
> domains/coding/skills/fgos-coding-validating/SKILL.md:95 - the fgos.plan.defect.found write is still instructed
> domains/coding/skills/fgos-coding-delivering/SKILL.md:54 - the lead reviews each phase diff; the skill holds no scope-check record
> domains/coding/observe/definitions/m4-scope-fidelity.query.json:1 - m4 requires fgos.plan.scope.checked
> plans/261204-0552-tier-7-domain/reports/lead-261204-0937-tier-7-closing-report.md:29 - criterion 3 was left as named debt waiting on a live run
> plans/261222-1321-free-agent-slots-per-machine/reports/lead-261223-1500-phase-1-validate-dispositions.md:4 - a real validation returned NOT READY, yet no defect record is stored

Source: p-e2leza4slj

discussion: settled
