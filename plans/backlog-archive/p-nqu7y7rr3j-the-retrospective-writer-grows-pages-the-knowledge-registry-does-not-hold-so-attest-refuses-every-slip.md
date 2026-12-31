---
id: p-nqu7y7rr3j
title: the retrospective writer grows pages the knowledge registry does not hold, so attest refuses every slip
status: done
statusC: done
area: documentation
workType: task
source:
  - discussion:ds-tdrfqhgen4
ceiling: execute
created: 2026-12-30
createdBy: agent:claude-33tl@fg-server
---

# Why

In phase 6 of plan 261127-1003-h2-step2-core-write-door, five done plans were run through coding/retro on 2026-12-30: 10 claims, all decided grow, all into documentation pages outside the knowledge registry (docs/how-to/use-fast-test-feedback-commands.md, docs/platform/supervision/spec.md, docs/platform/seat-binding/spec.md, docs/platform/workflow/spec.md). fgos knowledge attest refused all 10 with 'not registered in knowledge registry' (docRegistry.enforce is true). fgos doc locate returns any page, registered or not, and the writer has no way to tell which; the skill says a claim carried outside the registry needs no slip, but nothing tells the writer how to check. So the lead's record step recorded nothing, and the registry holds no trace of the 10 evidence lines that are on main.

# Done when

A writer of fgos-coding-knowledge can tell, before it chooses grow, whether the candidate it grows is a registered unit (from the locate answer or one documented lookup), and the skill says what to do for each case; a rerun of the retro on one done plan yields either an accepted attest or a report line naming the unregistered carrier, with no refused slip.

# Notes

Evidence: plans/261127-1003-h2-step2-core-write-door/reports/phase-06-report.md sections 2 and 6, lesson 1. One friction record (knowledge-record-incomplete) was written by the lead. Decide first whether the registry should hold these pages or the skill should stop asking for attest on them; that is a direction for the owner.
