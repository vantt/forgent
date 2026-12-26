---
id: p-wqbu2peb7d
title: "Live proof: on the activated release, ready refuses a plan that breaks the plan contract"
status: done
statusC: done
priority: P2
area: supervision
workType: task
goal: p-zo3fzdvn5e
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261217-2108-plan-contract-one-coding-verb is done on main (28d303d2ed). Its criterion 8 is [core][live-proof: secretary]: the refusal can only be seen on an activated release that carries the plan, so it was recorded as one named follow-up in the closing report (lead-261217-2259-closing-report.md).

# Done when

On an activated release carrying 28d303d2ed, `fgos backlog set plan:<scratch dir> --status ready` on a scratch plan that breaks the contract is refused plan-contract-failed naming its errors, and a valid scratch plan goes ready; the evidence is noted on this row.

# Notes

Owner of the proof: secretary. It can be done by whoever activates the next rc on this machine.
Live proof 2026-12-26: release sha256:77447add2c23d84376715f2e38c75a88f8ea941a83d1e98d440610619bb10269 refused ready with plan-contract-failed (rule: blockedBy must be a list of plan directory names) and accepted the valid plan; report plans/261226-1019-ready-refuses-broken-plan-live-proof/reports/live-proof.txt.
