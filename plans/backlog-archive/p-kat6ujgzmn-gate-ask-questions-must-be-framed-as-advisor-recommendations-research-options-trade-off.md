---
id: p-kat6ujgzmn
title: Gate/ask questions must be framed as advisor recommendations (research + options + trade-off…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Gate/ask questions must be framed as advisor recommendations (research + options + trade-off analysis + a stated recommendation), not bare open questions that ask the human what they want.

A recurring failure pattern in gate/ask questions today: the writer (an agent) reaches an unresolved point and just relays "what do you want here?" back to the human, without having first done any of the work an advisor would do -- gather the real information, identify the candidate options, weigh their trade-offs, and form a recommendation with reasoning. This forces the human to invent an answer from nothing, even when he explicitly does not know what "better/fits" looks like and is relying on the agent to have already figured that out.

The fix is a posture requirement on every gate/ask question: before asking, the writer must (1) gather the real information (scout the repo/docs/history relevant to the question), (2) name the candidate options, (3) analyze the trade-offs of each, and (4) present a recommendation with its reasoning as the primary content of the question -- the human's actual decision point becomes a narrow confirm/adjust on an already-formed position, not an open invention task.

Closely related to tsk-539's own self-sufficiency work (question wording must stand alone, cite context, be structurally complete per its D11) but a distinct requirement: tsk-539 is about whether a question can be UNDERSTOOD standalone; this item is about whether a question already carries a recommended ANSWER, not just a well-explained problem. Sequenced after tsk-539 so it can build on whatever mechanism (skill-prose convention vs. structural check) tsk-539 lands on for gate-question quality, rather than duplicating that design work.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2n6
old status: todo
kind: bug
deps: tsk-539
refs: none
