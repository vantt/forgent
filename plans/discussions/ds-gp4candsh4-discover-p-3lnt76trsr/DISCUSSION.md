---
id: ds-gp4candsh4
title: "Discovery: Owner questions only the owner can answer stall plans when they only ask for an unconfined shell command in a linked worktree"
status: open
source:
  - p-3lnt76trsr
created: 2026-12-24
case: wf-run-1798139603912-44b4fdf2
---

# Discovery: Owner questions only the owner can answer stall plans when they only ask for an unconfined shell command in a linked worktree

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A route to lead:SUPERVISOR already exists in skill text, but which repair class may skip the owner, and on what session, are owner decisions the repository material read here does not settle.

**Open: the missing point**

> Three owner choices are open. (1) Which commands form the named class. The two shell cases are committing a half-done merge of main in a linked worktree (q-5h5zy3ovqk) and clearing the ignored .fgos/runtime in a linked worktree (q-5iagaqy2ze); the item names no class or boundary. (2) Which unconfined executor runs it: skill text sends confinement-refused work to lead:SUPERVISOR, but the owner approved on 2026-11-21 that this manual session retires once the supervisor head runs one plan end to end, and no evidence read here says whether that condition is met. (3) What happens when no lead:SUPERVISOR session is live or the send is refused (today: ask the owner once), including whether an unconfined session may start without the owner. Unconfined execution without the owner widens a trust boundary.

**Evidence**

> plans/backlog/p-3lnt76trsr-owner-questions-only-the-owner-can-answer-stall-plans-when-they-only-ask-for-an-unconfined-shell-command-in-a-linked-worktree.md:21 - Done when says only 'a named class of unconfined-shell repairs'; no members are named.
> core/skills/fgos-supervisor/references/answers-and-help.md:61 - work the supervisor's confinement refuses goes to lead:SUPERVISOR by mailbox; when the send is refused or none is live, the owner is asked once.
> docs/platform/supervision/spec.md:436 - owner-approved 2026-11-21: the manual lead:SUPERVISOR session retires once the supervisor head runs one plan end to end alone.
> plans/261219-2357-owner-questions-fewer-right-place-never-stuck/plan.md:93 - this row was split out as a design decision: it widens a trust boundary, and which class and whether an unconfined session may start without the owner are the owner's to set.
> core/instructions/ready-plan-runs-unattended.md:1 - a new or widened trust boundary is beyond the rule and is asked of the owner (read through its AGENTS.md rendering).
> packages/session-host/contracts/head-permissions.v1.json:119 - the supervisor persona has `run`, `git recover` and `worktree remove --delivered-to`; its own rows name no verb for concluding a merge or clearing ignored files in a linked worktree (inherited head rows not read).
> .fgos/assignments/head-supervisor-forgent-1884 session transcript - q-5h5zy3ovqk asked to commit a half-done merge of main in the p09 worktree, q-5iagaqy2ze to clear the ignored .fgos/runtime in the p12 worktree; the supervisor noted `fgos git recover` does not finish a merge left open in a worktree.

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Owner questions only the owner can answer stall plans when they only ask for an unconfined shell command in a linked worktree
> 
> 
> # Why
> 
> Owner questions can only be answered by the owner (answer-not-owner when any agent CLI is an ancestor). q-a5erpfsa3d stayed open 21 hours, and q-5h5zy3ovqk, q-5iagaqy2ze and q-zgdzw5lgfm blocked plan phases. Two of those three only asked the owner to run a shell command inside a linked worktree.
> 
> # Done when
> 
> A named class of unconfined-shell repairs is allowed to lead:SUPERVISOR without an owner question.
> 
> # Notes
> 
> Found 2026-12-11.

**Open point**

> Three owner choices are open. (1) Which commands form the named class. The two shell cases are committing a half-done merge of main in a linked worktree (q-5h5zy3ovqk) and clearing the ignored .fgos/runtime in a linked worktree (q-5iagaqy2ze); the item names no class or boundary. (2) Which unconfined executor runs it: skill text sends confinement-refused work to lead:SUPERVISOR, but the owner approved on 2026-11-21 that this manual session retires once the supervisor head runs one plan end to end, and no evidence read here says whether that condition is met. (3) What happens when no lead:SUPERVISOR session is live or the send is refused (today: ask the owner once), including whether an unconfined session may start without the owner. Unconfined execution without the owner widens a trust boundary.

Source: p-3lnt76trsr
