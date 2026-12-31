---
id: p-umv766do55
title: "Live check: for 7 days on the activated release no checkpoint is refused drift-done-item-plan-running because of a skipped file"
status: proposed
area: work-item
workType: task
discoveredFrom: p-zmt4sl2wmt
notBefore: 2027-01-08T12:00:00+07:00
waitingOn: owner:supervisor
created: 2026-12-31
createdBy: lead:fgos-mmza@fg-server
---

# Why

Plan 261230-2139-checkpoint-plan-and-rows-together (main 6d7af8e574) makes fgos backlog checkpoint hold a finished plan and its rows back together when the reverse load skips one of their files. Tests prove it; only the activated release can show that real checkpoints on both machines are no longer refused (its criterion 4, live-proof, owner supervisor).

# Done when

Over 7 days after the release that carries main 6d7af8e574 is activated, no checkpoint was refused with drift-done-item-plan-running because of a skipped file, and a plan held for that reason is named in the warnings of a checkpoint that landed. If none was held in that time, say so.

# Notes

The due date assumes the release is activated by about 2027-01-01. If it is activated later, move it to 7 days after the activation. A refusal whose cause is a row already done while another plan citing it is unfinished is a different, older fault and does not count.
