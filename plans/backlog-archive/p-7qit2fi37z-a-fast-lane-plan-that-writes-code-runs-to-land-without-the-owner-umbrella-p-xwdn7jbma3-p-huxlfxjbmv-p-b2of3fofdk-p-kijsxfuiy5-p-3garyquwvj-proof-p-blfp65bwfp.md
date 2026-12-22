---
id: p-7qit2fi37z
title: "A fast-lane plan that writes code runs to land without the owner (umbrella: p-xwdn7jbma3, p-huxlfxjbmv, p-b2of3fofdk, p-kijsxfuiy5, p-3garyquwvj, proof p-blfp65bwfp)"
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-22
createdBy: agent:claude-bdc4@fg-server
---

# Why

Since 2026-12-20 about half of the fast-lane plans stop short: 8 done, 8 withdrawn, 2 running (counted from plans/*-fast-*). The one that closed fastest today (p-5ofiiuacok, 10 minutes) needed no code-writing case. Every fast lane that needs a worker to write code parks at the validate-approve step: the lead asks the owner to approve the case frame and to run `fgos gate grant --subject <plan>/reports/validate-approve-subject.json`, which a lead cannot request itself (live today: question q-udi7prtqbc of plan 261222-1329-fast-p-szbeke5db4; plan 261222-1141-fast-p-pabnpvvakr carries the same subject file; plan 261220-1505-fast-p-e3tmgbbeuw report lead-261220-1524-validate-approve-park.md). The frame is also mis-sized: `fgos workflow propose` through a lead socket fails for a slice under apps/fgos (p-xwdn7jbma3, p-huxlfxjbmv), so the lead gets 8 runs where 12 are needed and one plan ran out of frame with the work done and reviewed (plan 261220-1505-fast-p-e3tmgbbeuw, report lead-261220-1950-fast-lane-escalated-frame-exhausted.md). Reviewer seat faults spend the frame and do not fail over (p-b2of3fofdk, p-kijsxfuiy5), and validate-plan can loop on a one-hunk row (p-3garyquwvj). This contradicts the product priority 'release the human'. The owner chose on 2026-12-22 to fix the cause in one plan.

# Done when

A small fast-lane row that needs a code-writing worker reaches main without an owner answer or an owner-run gate grant: the case frame is computed correctly (a slice under apps/fgos gets its whole proposal through the lead socket), and the approval that today needs the owner's `fgos gate grant` is given inside the scope the owner approved when the row was sent through fast-lane, or the step is removed, whichever the plan shows is the smaller change. A reviewer seat contract fault or credential failure fails over to the next seat and does not use up the frame. validate-plan passes a one-hunk row, or the fast plan template asks for a validation it can pass. Proof: p-blfp65bwfp is measured on one real small code row (45 minutes, 2 sessions, 3 commits, no supervisor wake) and the numbers are recorded; a limit that is missed gets its own row. Each cause has one owning proof at the lowest layer that can observe it. The child rows close through the plan.

# Notes

Children: p-xwdn7jbma3 and p-huxlfxjbmv (the same fault; merge them in the plan), p-b2of3fofdk, p-kijsxfuiy5, p-3garyquwvj. Proof row: p-blfp65bwfp. Trust boundary: the grant step is a trust boundary, so a change to who may give that approval is a beyond-the-rule item that asks the owner once, in the five-part form, before the plan is ready. Sequencing: the 24 h wake measure of plan 261219-2355-measure-supervisor-wakes-true-false is open until 2026-12-23 03:25Z; do not land anything that changes which events the keeper raises or wakes on before then (this plan should not need to). The umbrella p-7ow6cecyge (keeper wrong raises) is separate work. Keep the plan draft until the owner or the supervisor lifts it. Prior art to read first: plan 261219-2354-fast-lane-hardening (done) and plan 261213-0816-fast-lane-and-unblocking (done); find what each already changed and why the park at validate-approve remained.
