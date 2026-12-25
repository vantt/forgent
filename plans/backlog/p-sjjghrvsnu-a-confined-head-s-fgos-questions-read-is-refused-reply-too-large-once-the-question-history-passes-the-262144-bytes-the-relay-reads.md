---
id: p-sjjghrvsnu
title: A confined head's fgos questions read is refused reply-too-large once the question history passes the 262144 bytes the relay reads
status: proposed
area: questions
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-izto@fg-server
---

# Why

On 2026-12-25 at 03:03 on fg-server a questions read by head:shaper-ds-v3czqvjstq was refused: 'questions: reply-too-large: the host verb printed 803340 bytes, over the 262144 the relay reads'. The plain fgos questions --json of the supervisor head still answered in the same wake, so the wider read (which flags is not known) is the one that fails. Each refusal also raises a coordination-help event that a supervisor has to judge.

# Done when

A questions read a skill tells a head to run answers within the reply limit at twice the present history, or says how many entries it left out and how to read them, proven by a test at the owner of the read.

# Notes

Supervision event 10741347e0fddfca. Same family for other verbs: p-3zmm5jihmg and p-ygiuqi3y2e (supervisor plans, session list), p-plowcjzpob (backlog query order).
