---
id: p-um7u7v6qlx
title: The merge gate asks the owner to approve deleting tracked files without naming one file
status: proposed
area: human-gate
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-jo2i@fg-server2
---

# Why

On 2026-12-29 the owner got q-uh5ksl7w7f, headed "Approve this merge step?". It gives a work reference, a digest and the reason codes risk:high and deletes-tracked-files, but no file name, no effect and no way back, so the owner cannot decide and a head had to raise a help request. The text is written by default_question in packages/human-gate/rust/src/ops.rs, which uses the same English sentences for every subject and always recommends approve. Every merge the policy stops therefore reaches the owner as a question that breaks the decision question standard.

# Done when

A merge question the gate door asks by itself names the tracked files the merge deletes (a count and the first names when there are many), says what lands and how to undo it, and explains each reason code in plain words. It does not recommend approve when the door has no ground for it. A test of the generated question for a merge that deletes files proves it.

# Notes

Found by the supervisor on fg-server2 from help event 3937e32e47092674. The asker, claude-33tl@fg-server, was mailed to re-ask this one question by hand. Whether the subject's facts already carry the deleted paths was not checked. Related: p-lx4hp2afln (wakes from gate questions), core/skills/_shared/owner-communication.md section decision-question.
