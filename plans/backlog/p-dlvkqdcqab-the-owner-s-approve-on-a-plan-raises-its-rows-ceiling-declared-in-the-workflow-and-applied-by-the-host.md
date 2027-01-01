---
id: p-dlvkqdcqab
title: The owner's Approve on a plan raises its rows' ceiling, declared in the workflow and applied by the host
status: proposed
area: workflow
workType: task
created: 2027-01-01
createdBy: agent:claude-tqjl@fg-server2
---

# Why

A normal ready plan starts only when a row it answers carries a ceiling of execute or later, and approving the plan does not set it. The owner has to permit the same work twice, and a forgotten second step leaves an approved plan idle, shown only as held-no-ceiling or not-triaged. Found in allocator rehearsal stage 3 run 2 on 2027-01-01: both tiny plans were approved and neither could start until their ceilings were set by hand. The older release behaves the same, so this is not an allocator regression.

# Done when

An owner's Approve of a plan raises the ceiling of the rows in its source to what the workflow declares, never lowering it. A ready set without an owner's Approve grants nothing. The declaration lives in the workflow definition, not in code that names a stage; an unknown key refuses the compile; a project form that widens the grant asks the owner. lane: fast is unchanged.

# Notes

Owner direction 2027-01-01: the approval itself grants the permission (option 2), not hardcoded, in the workflow and run by the engine. Design still open. Proposal under discussion: on the coding/plan output plan:ready, onOwnerApproval: { raiseCeiling: execute }, one closed key, no generic action system; the host applies it, not the agent, because it grants permission. The stop point stays: nothing runs before approval, and a hold keeps an approved plan back. A second answer 'approve but do not run' was dropped from the first proposal; the owner has not yet confirmed that. See p-dn7fygs5ae (today any head may set a ceiling) and p-e36oyeuuxf (one approval per topic).
