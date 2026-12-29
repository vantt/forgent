---
id: ds-s4fcckd2ig
title: "Discovery: Node `detectTrunk` calls the Git trunk door (runner, git; priority low; lead:OPC review of plan 261118-1045 phase 14, 2026-11-18)"
status: settled
source:
  - p-welrqxgcsc
created: 2026-12-24
case: wf-run-1798155793211-fcca95aa
---

# Discovery: Node `detectTrunk` calls the Git trunk door (runner, git; priority low; lead:OPC review of plan 261118-1045 phase 14, 2026-11-18)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal is understood and already met. The Node trunk rule and its file are gone (commit ac01b5ba9d, 2026-12-16), so there is no Node caller left to move onto resolveTrunk. What remains is bookkeeping: close the row through a thin plan that cites it, with no code change.

## 4. Quyết định đã chốt

**D1**

> Do not plan a code change for this item: the Node rule named in 'Done when' no longer exists.

**D2**

> The Rust trunk callers that accept attached-head (apps/fgos/src/wiring/head_relay.rs and supervision.rs) are outside this item, which names detectTrunk and its Node callers; whether they should reject a side branch was not judged.

## Hand-off

**Outcome (the item as written)**

> Node `detectTrunk` calls the Git trunk door (runner, git; priority low; lead:OPC review of plan 261118-1045 phase 14, 2026-11-18)
> 
> 
> # Why
> 
> `src/runner/worktree.mjs` `detectTrunk` keeps its own rule (origin/HEAD, then main, then master) beside the Git component's `resolve_trunk`, which now reports how it knew (explicit, remote-default, attached-head). Two trunk rules can disagree on a repository without origin/HEAD.
> 
> # Done when
> 
> `detectTrunk` and its Node callers read the trunk through the Git door (the addon's resolveTrunk), the Node rule is deleted, and callers that must not trust a side branch treat attached-head as unknown. Belongs to the S6/S7 Rust migration of the runner.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> ! git grep -qw detectTrunk -- '*.mjs' '*.js' '*.cjs' '*.ts' '*.rs' && cargo test -p fgos-git --test all inspect

**Evidence**

> git log --diff-filter=D -- src/runner/worktree.mjs - deleted by ac01b5ba9d (2026-12-16), 542 lines
> git grep -n -w detectTrunk -- '*.mjs' '*.js' '*.cjs' '*.ts' '*.rs' - no match
> packages/git/rust/src/inspect.rs:291 - resolve_trunk is explicit, then the unique remote HEAD, then the attached main HEAD; no main/master guess
> packages/execution/node-addon/src/git/inspect.rs:148 - the addon still exposes resolveTrunk
> packages/land/rust/src/land.rs:932 - land treats attached-head as unknown
> packages/supervision/rust/src/discussion_source.rs:416 - discussion source treats attached-head as unknown
> apps/fgos/src/wiring/observe_sources/main_commits.rs:120 - main-commit source treats attached-head as unknown
> plans/backlog.md:205 - the row still reads proposed

Source: p-welrqxgcsc

discussion: settled
