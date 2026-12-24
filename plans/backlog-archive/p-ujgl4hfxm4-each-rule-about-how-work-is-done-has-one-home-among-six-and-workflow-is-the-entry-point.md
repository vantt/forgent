---
id: p-ujgl4hfxm4
title: Each rule about how work is done has one home among six, and workflow is the entry point
status: done
statusC: done
area: workflow
workType: task
source:
  - discussion:ds-36yq5wi7h7
created: 2026-12-23
createdBy: agent:claude-2onu@fg-server2
---

# Why

Workflows, task specs, skills and personas restate and contradict each other. Seen on 2026-12-23: core/agents/lead.yaml on_wake says to set a phase done in the plan file and land it, while fgos-lead says never to land a status; domains/coding/task-specs/shape-plan.md names CONTEXT.md as the plan's only source while fgos-coding-planning says there is none; review is described in a task spec, the lead skill and coding/deliver. Also reported by an advisor and not yet verified: shaping and exploring disagree on when a decision id is assigned; fgos-coding-validating forbids a second review pass while plan.yaml runs one; fix-verify-red.md still names a land --test that is retired; only about 8% of assignment records mention a task spec.

# Done when

The placement rule is settled; each listed contradiction is resolved by deleting the losing sentence or pointing to the one home; skills stop retelling the step order a workflow owns; no new mechanism was added.

# Notes

Owner agreed the six homes in chat on 2026-12-23, asked first yes wins: (1) code holds only what must never be wrong (permissions, irreversible steps, owner consent, data correctness) and gives agents tools and evidence; judgement and method stay in doctrine, not hardcoded; (2) a rule true for many operations is a shared rule; (3) a constraint on one operation's result is a task spec; (4) step order is a workflow; (5) method is a skill; (6) voice and posture are a persona. AGENTS.md global rules are out of scope. The owner leans to workflow as the entry point and the main manager of the whole; not yet settled. To weigh in shaping: a coding workflow file carries both steps and a kind: guide part that describe the same work (guide is the old name of workflow, D-ADR0073 (one word per tier)); no rule says who wins when two homes disagree; the cost of the split is pointer chasing and losing local judgement in skills. Existing partial checks: the rule-unit gate (instructions units only) and the instruction-audit skill. Repo law RUL104 (better, not bigger) applies.
