---
id: p-kkvgkh4roi
title: A plan goes ready without the case frame and the validateApprove grant, so its lead stops to ask the owner in the middle of the run
status: proposed
area: workflow
workType: task
discoveredFrom: p-zsfhrpi7y4
created: 2026-12-22
createdBy: lead:fgos-n43x@fg-server
---

# Why

The settled rule of discussion ds-que32ftgg6 (unit ready-plan-runs-unattended) says a ready plan runs to done without the owner and every foreseeable owner question is asked once, before ready. Its list of such questions does not name the run frame of the workflow cases or the validateApprove grant, while the skill fgos-lead (Per wave, step 2) tells the lead to ask the owner for the frame after the plan started. So the stop is built in. Two plans hit it on 2026-12-22: 261222-1141-fast-p-pabnpvvakr (q-ldsbvej2cn) and 261222-1138-value-facts-intake-discover (q-r2q6omyomd). The owner said on 2026-12-22 that questions must be foreseen and settled while planning, because nobody is there to answer during the run.

# Done when

A plan cannot become ready until the run frame of all its phases and the validateApprove grant for its footprint are approved in the one batched owner question asked before ready; fgos coding plan check refuses it otherwise; fgos-lead opens every phase case from that approval and asks again only when a frame would be exceeded or the approved goal changes; one plan is shown going from ready to its first writing run with no owner question.

# Notes

Texts that disagree today: core/instructions/ready-plan-runs-unattended.md, core/skills/_shared/plan-contract.md section 3, core/skills/fgos-lead/SKILL.md Per wave step 2. Related: p-huxlfxjbmv and p-xwdn7jbma3 (workflow propose cannot answer a lead for apps/fgos slices), which make the frame a hand estimate; fixing them alone does not remove the question.
