---
id: p-xyznocwbz2
title: A backlog checkpoint cut off by the reply timeout leaves its files staged in the main checkout, and no granted door clears them
status: proposed
area: work-item
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-lr5h@fg-server2
---

# Why

On 2026-12-25 at about 22:43 on fg-server2 the supervisor's fgos backlog checkpoint answered verb-timeout with an empty detail. It had staged 12 rendered paths in the main checkout and committed nothing. The next checkpoint refused checkpoint-status-unreadable: foreign-staged-index, fgos git recover answered that nothing was interrupted, and a confined head cannot write the index, so main could not take a checkpoint until someone outside the sandbox unstaged the files.

# Done when

A checkpoint that dies after staging is settled by the next checkpoint or by fgos git recover, on proof that its process is dead and without losing a pending row file; a live or unknown process still refuses. A checkpoint that outlasts the reply limit answers with a ticket instead of being cut off.

# Notes

Related: p-tdd36wjq53 covers a dead paths land with the same refusal. Not checked: which step used the time, and whether the timeout itself ended the process.
