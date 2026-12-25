---
id: ds-i7pms7cwll
title: "Discovery: A friction entry cannot name a discussion as its subject"
status: settled
source:
  - p-n2dcrvllq7
created: 2026-12-25
case: wf-run-1798162807065-0737ad8f
---

# Discovery: A friction entry cannot name a discussion as its subject

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The friction subject kinds come from one declaration, packages/observe/rust/friction-kinds.json, which the CLI, validation and record door read; `discussion` is missing from it. Of the two Done-when options, accept `discussion:<id>`: it matches the row title and the plan-subject precedent (p-7nqygnztum), and `discussion:<topic>` is already a ref form for owner questions.

## 4. Quyết định đã chốt

**D1**

> Accept `discussion` as a subject and ref kind of friction records and resolves, rather than telling the shaper to use another kind.

**D2**

> Declare `discussion` in the friction declaration (subjectKinds, and the subjects of fgos.friction.recorded and fgos.friction.resolved), as `case`, `work` and `executor` are declared there; the shared observe-names.json list need not change.

**D3**

> Extend the existing subject-kind proof in friction.rs instead of adding a new test.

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

> cargo test -p fgos-observe

**Evidence**

> packages/observe/rust/friction-kinds.json:26 - subjects of fgos.friction.recorded are run, session, executor, case, work, plan, phase, backlog; no discussion
> packages/observe/rust/friction-kinds.json:52 - fgos.friction.resolved carries the same list
> packages/observe/rust/friction-kinds.json:3 - the declaration adds its own subjectKinds (case, work, executor, project)
> packages/observe/rust/src/friction.rs:136-158 - parse_subject reads that list for both --subject and --ref and names it in the refusal
> packages/observe/rust/src/record/registry/validate.rs:118-119 - the record door refuses a subject kind the merged registry does not declare
> packages/observe/rust/src/friction.rs:1316-1322 - friction show filters by the parsed subject, so an accepted discussion subject is queryable
> packages/observe/rust/src/friction.rs:2141-2155 - existing proof of which subject kinds are accepted
> packages/observe/contracts/observe.friction.v1.json:46 - the schema enumerates the same kinds (again at line 135; the $comment at line 6 lists them too)
> docs/platform/observe/spec.md:162 - the spec lists the accepted kinds (line 59 lists the kinds friction adds)
> packages/questions/contracts/questions-input.v1.json:14 - `discussion:<topic>#Q<n>` is an existing ref form
> plans/backlog.md:742 - p-7nqygnztum, the same gap for plan subjects, is done

Source: p-n2dcrvllq7

discussion: settled
