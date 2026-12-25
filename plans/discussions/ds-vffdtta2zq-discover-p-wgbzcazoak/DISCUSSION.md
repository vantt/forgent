---
id: ds-vffdtta2zq
title: "Discovery: Fold `fgos ask`, Workflow gates and the five-part checker into the owner-question store (Work layer, owner questions; priority medium; when the Work layer resumes)"
status: open
source:
  - p-wgbzcazoak
created: 2026-12-24
case: wf-run-1798137958059-a9e8cdcb
---

# Discovery: Fold `fgos ask`, Workflow gates and the five-part checker into the owner-question store (Work layer, owner questions; priority medium; when the Work layer resumes)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Much of the item is already done: `fgos ask`'s Work-store path, src/state/decision-question.mjs and the doctor-bridge request `work-questions` were deleted on 2026-12-16 (bf3a0f0ed6, 5853beff05). What remains is that Workflow gates keep their question in the case ledger, and that the five-part rules still exist twice (questions-input.v1.json and free_text.rs). The route for closing both is not settled.

**Open: the missing point**

> Three owner-level points. (1) Should a gate approval move to `fgos questions answer`, as the item says, or stay on `fgos workflow answer --approve`, as the current questions and human-gate specs say? The same choice applies to gate steps that ask for input and not consent. (2) A gate asks one free-text string, while the ask door requires structured five parts for a `case:` ref outside the discovery-type stages. Who supplies the parts: every Workflow definition and generated gate text, or a new exception in the contract? (3) 'Five-part rules live only in questions-input.v1.json' requires a decision on the AskUserQuestion/ask/ask_question PreToolUse check in free_text.rs: remove it, replace it with a requirement that the prompt carry a stored q- id, or keep it as a second rule holder.

**Evidence**

> plans/backlog/p-wgbzcazoak-fold-fgos-ask-workflow-gates-and-the-five-part.md - done-when requires gates to ask through the store's ask door and be answered through `fgos questions answer`; its anchors bin/fgos.mjs and src/** no longer exist
> apps/fgos/src/wiring/questions.rs:7 - the list's Work section now holds only the open Workflow gates, read in process
> packages/workflow/rust/src/proposer.rs:936 - a human gate parks by writing its question to the case ledger (park_gate, line 181); no store question is asked there
> packages/workflow/rust/src/records.rs:417 - open_gate_questions lists each gate with `fgos workflow answer` as its answer door
> packages/workflow/rust/src/handoff.rs:405 - a gate question is one rendered string, defaulting to 'Approve step "<id>"?'
> apps/fgos/src/wiring/workflow.rs:1225 - an approval reuses a covering grant or has the human gate door grant the step subject and records its q- id
> docs/platform/questions/spec.md:62 - 'Approve a Workflow gate step' is `fgos workflow answer --approve`
> docs/platform/human-gate/spec.md:59 - the same boundary row stands in the human gate spec
> packages/questions/contracts/questions-input.v1.json:97 - outside the listed exceptions, an ask requires 2-4 options, one recommendation and a default
> packages/questions/rust/src/free_text.rs:29 - the five parts and their labels are defined again in code and judge question tool calls (ask_verdict, line 273)
> docs/platform/human-gate/spec.md:186 - the AskUserQuestion prompt is a granting answer channel, matched by the [q-<id>] marker
> plans/discussions/ds-hme6khnird-owner-questions/DISCUSSION.md:75 - OQ-D4 (2026-11-18) left gates and `fgos ask` answered through their own doors, to be folded when Work reopens

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Fold `fgos ask`, Workflow gates and the five-part checker into the owner-question store (Work layer, owner questions; priority medium; when the Work layer resumes)
> 
> 
> # Why
> 
> The question store plan (`plans/261118-1159-owner-question-store`) gives every owner question one door, `fgos questions`, on an Event Store consumer. Three other ways to ask the owner remain, by design, while the Work layer is on hold. `fgos ask` puts a Work item in `awaiting-human` (`bin/fgos.mjs:1631`). A Workflow gate keeps its question in the case projection (`src/workflow/case-projection.mjs:283`). The `AskUserQuestion` hook and `fgos ask` check the five parts in Node (`src/state/decision-question.mjs`). The list shows gates and ask items next to the store's questions only through one doctor-bridge request (`work-questions`), and S04 cannot answer gates.
> 
> # Done when
> 
> `fgos ask` and a Workflow gate record their question through the store's ask door, so they get an id, an asker and events. Their answers go through `fgos questions answer`. `decision-question.mjs` and the bridge request `work-questions` are deleted, and the five-part rules live only in `questions-input.v1.json` (L10). `npm test` and `cargo test --workspace` are green.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Three owner-level points. (1) Should a gate approval move to `fgos questions answer`, as the item says, or stay on `fgos workflow answer --approve`, as the current questions and human-gate specs say? The same choice applies to gate steps that ask for input and not consent. (2) A gate asks one free-text string, while the ask door requires structured five parts for a `case:` ref outside the discovery-type stages. Who supplies the parts: every Workflow definition and generated gate text, or a new exception in the contract? (3) 'Five-part rules live only in questions-input.v1.json' requires a decision on the AskUserQuestion/ask/ask_question PreToolUse check in free_text.rs: remove it, replace it with a requirement that the prompt carry a stored q- id, or keep it as a second rule holder.

Source: p-wgbzcazoak
