---
id: p-6mjpagxus3
title: An approval question whose deadline passed disappears from fgos questions, so the owner never sees it again
status: proposed
area: questions
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-pzri@fg-server
---

# Why

`fgos questions` lists open questions only. When an approve-end-state question passes its deadline, its default (the discussion stays open) is applied and it leaves the list, although a late answer is still accepted and the work still waits for it. Seen 2026-12-25 on fg-server: q-dq5qr7ffwa (row p-sdwybf7yre), q-zmuqzqu23y (row p-u4gmg3dqfx) and q-6qi3j7gcgn (rows p-6l2wynngvu, p-cqzv55d2w6, p-pfp2bf5vtp) all wait on the owner, and none is in the list of 20 the owner reads. Each was visible only by reading the idle shaper's screen.

# Done when

The default `fgos questions` answer shows, apart from the open ones, every question that defaulted, still accepts an answer and still has work waiting on it, with its answer command. A question whose work is done or withdrawn is not shown. A test covers both cases.

# Notes

Reuse the existing defaulted state and answerStillAccepted field; no new state is needed. Evidence: the screens of head:shaper-ds-odda2leple, head:shaper-ds-hqrqjt44nx and head:shaper-ds-v3czqvjstq.
