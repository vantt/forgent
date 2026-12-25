---
id: ds-mefowidwlq
title: "Discovery: A friction entry cannot name a discussion as its subject"
status: settled
source:
  - p-n2dcrvllq7
created: 2026-12-25
case: wf-run-1798162913713-d4cecbf5
---

# Discovery: A friction entry cannot name a discussion as its subject

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The refusal comes from the closed subject list in friction-kinds.json, which lacks `discussion`. Add it to `subjectKinds` and to the `subjects` of fgos.friction.recorded and fgos.friction.resolved. Parsing, validation, show and resolve all read that list, so no logic change is needed. This takes the first of the item's two accepted outcomes.

## 4. Quyết định đã chốt

**D1**

> Accept discussion:<id> rather than telling the shaper to use another subject kind, following the plan-subject fix (p-7nqygnztum).

**D2**

> fgos.friction.unsettled keeps its `project` subject; the legacy shard schema enum is not extended because new friction is not written in that form.

## Hand-off

**Outcome (the item as written)**

> A friction entry cannot name a discussion as its subject
> 
> 
> # Why
> 
> A shaper's obstacles are about its discussion, but `fgos friction record --subject discussion:<id>` is refused friction-invalid-input (kinds: backlog, case, executor, phase, plan, run, session, work). Seen 2026-12-19 from head:shaper-ds-qwiw5qjsjf (supervision event 2dcb6ded832ff113); the shaper's friction was lost.
> 
> # Done when
> 
> `fgos friction record --subject discussion:<id>` is accepted and the entry is queryable by that subject, or the shaper skill names the subject kind a shaper must use instead.
> 
> # Notes
> 
> Same gap as done row p-7nqygnztum (plan subject), now for discussions.

**Verify command**

> cargo test -p fgos-observe friction

**Evidence**

> packages/observe/rust/friction-kinds.json:26 - fgos.friction.recorded subjects are run, session, executor, case, work, plan, phase, backlog; line 52 repeats the list for resolved
> packages/observe/rust/src/friction.rs:136-150 - subject_kinds() reads that declaration and parse_subject refuses any other kind
> packages/observe/rust/src/friction.rs:1316-1324 - show parses the same way and filters by subject, so an accepted entry is queryable
> packages/supervision/rust/observe-kinds.json:3 - `discussion` is already a declared subject kind, and packages/observe/rust/src/record/registry/merge.rs:96 merges subject kinds as a set
> docs/platform/observe/spec.md:162 - the spec lists the accepted --subject and --ref kinds, so it changes with the declaration
> packages/observe/rust/src/friction.rs:2141-2150 - the existing test owning 'a subject takes every kind a ref takes' is the place to add discussion:<id>

Source: p-n2dcrvllq7

discussion: settled
