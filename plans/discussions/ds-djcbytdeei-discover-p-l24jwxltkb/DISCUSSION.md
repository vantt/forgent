---
id: ds-djcbytdeei
title: "Discovery: Decide whether the routing rule from the gate-question discussion (pattern disagreement is the machine's, only goal disagreement escalates) is already inside the when-to-ask rule"
status: settled
source:
  - p-l24jwxltkb
created: 2026-12-24
case: wf-run-1798141062967-47b42f5a
---

# Discovery: Decide whether the routing rule from the gate-question discussion (pattern disagreement is the machine's, only goal disagreement escalates) is already inside the when-to-ask rule

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already covered: the when-to-ask rule leaves a pattern or command disagreement inside an approved goal to the agent, and makes a change to the goal or acceptance an owner question. Add no sentence to the rule; add a coverage note to the row and close it through the work-item door.

## 4. Quyết định đã chốt

**D1**

> Do not add a sentence to the when-to-ask rule: it would duplicate the rule (design principle 1).

**D2**

> The unqualified wording 'pattern disagreement is the machine's' is also too broad: a pattern change that weakens acceptance is already an owner question.

**D3**

> Record the coverage under a '## Covered by the when-to-ask rule' heading on the row; the row reaches done only through a plan (work-item door).

## Hand-off

**Outcome (the item as written)**

> Decide whether the routing rule from the gate-question discussion (pattern disagreement is the machine's, only goal disagreement escalates) is already inside the when-to-ask rule
> 
> 
> # Why
> 
> Left open by discussion ds-5i3t6na4ym (Q2, reconciled 2026-12-18). The discussion proposed: a disagreement about a pattern or command is machine work, and only a disagreement about the goal of a verify goes to the owner. The shipped when-to-ask rule (plan 261127-0144-when-to-ask-owner-rule, done) and the Communication Standard say when the owner is asked, but this pattern-versus-goal line is not in the always-loaded instructions. The re-ask cap (Q3) was also open; no friction class on main records a repeated ask, so no row is opened for it until a case is seen.
> 
> # Done when
> 
> Either the line is added to the when-to-ask rule in one sentence with the evidence-question-classification report as its source, or a note on this row shows it is already covered and the row closes.
> 
> # Notes
> 
> Small. Read plans/discussions/ds-jxoz3h2qgk-when-to-ask first; do not add a rule that duplicates it (design principle 1).

**Verify command**

> grep -q '^## Covered by the when-to-ask rule' plans/backlog/p-l24jwxltkb-decide-whether-the-routing-rule-from-the-gate-question-discussion-pattern-disagreement-is-the-machine-s-only-goal-disagreement-escalates-is-already-inside-the-when-to-ask-rule.md

**Evidence**

> core/skills/_shared/owner-communication.md:102-104 - the owner answers only questions that set or change a direction; an actionable task is done and reported
> core/skills/_shared/owner-communication.md:106-111 - acceptance criteria are part of the approved goal and may not be waived or weakened without the owner
> core/skills/_shared/owner-communication.md:122 - an answer that lives in the machine (code, logs, state, docs) is looked up, not asked
> core/skills/_shared/owner-communication.md:128-133 - deviation from approved outcome or acceptance is an owner question; unsure cases are measured cheaply; no deviation means do it
> core/skills/_shared/owner-communication.md:166-167 - a technical trade-off with a clear best option is not asked; options that truly tie and depend on the owner's wish are
> core/instructions/owner-communication.md:21 - the always-loaded Communication Standard says to ask only to set or change a direction and to run the three questions first
> plans/discussions/ds-5i3t6na4ym-gate-question-quality-and-routing/DISCUSSION.md:799-800 - the routing line was never locked; it was marked shaky because it might be one judge's bug rather than a routing rule
> plans/discussions/ds-5i3t6na4ym-gate-question-quality-and-routing/DISCUSSION.md:304-318 - the verify-dispute routing problem was recorded as mostly gone once its cause (the second judge) was removed
> plans/discussions/ds-jxoz3h2qgk-when-to-ask/evidence-question-classification.md:19-33 - none of the 13 question groups is a verify pattern or command disagreement, so the report is no source for a new sentence

Source: p-l24jwxltkb

discussion: settled
