---
id: ds-zculiseayr
title: "Discovery: Live proof on the activated release: land refusal names its step and Git command (plan 1529 criterion 8)"
status: settled
source:
  - p-fwcs5dcqre
created: 2026-12-24
case: wf-run-1798080375178-6e03b61a
planner: head:planner-ds-zculiseayr
host: fg-server2-jdp2bv
---

# Discovery: Live proof on the activated release: land refusal names its step and Git command (plan 1529 criterion 8)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> What to prove, where to read it and who proves it (supervisor) are all stated. The behaviour is on main and listed in the v0.2.0-rc.46 changelog, so the wait for the next rc is over as far as tagged releases go. None of the land git-timeout friction records found carries the new form (all found predate the change and read 'step prepare'), so the live proof is still outstanding.

## 4. Quyết định đã chốt

**D1**

> Pass bar comes from plan 261218-1529 criterion 8: during the first week on the activated release, every land git-timeout friction names a step other than prepare and a Git command, and no new checkpoint-git-timeout-leaves-pending-chain record appears. The row's Done-when adds one refusal checked in its text and in the step attribute of the fgos.land.refusal metric.

**D2**

> In the answer text the step shows as the sub-step prefix (for example 'fast-forward main:') and the 'steps reached:' line; the recorded step value (for example sync) is written to the friction detail and to the metric attribute. The metric carries code and step, not the Git command.

**D3**

> A refusal that is not a Git deadline can show the step only, so the Git command part needs a git-timeout refusal.

## Hand-off

**Outcome (the item as written)**

> Live proof on the activated release: land refusal names its step and Git command (plan 1529 criterion 8)
> 
> 
> # Why
> 
> Plan 261218-1529 criterion 8 is provable only on an activated release: a real land refusal on a live host should name the land step and, for a Git timeout, the Git command and its timings.
> 
> # Done when
> 
> After the next rc is activated, one real land refusal (or a deliberately induced one) shows the step and Git command in its text, friction record and fgos.land.refusal.step metric. Owner: supervisor.
> 
> # Notes
> 
> Live-proof follow-up of plan:261218-1529-land-git-timeout-traced-and-named (p-6zzm6c3fxc).

**Verify command**

> grep -rhE 'land refused at step (sync|fast-forward|commit|push|publish)( \([^)]*\))? with git-timeout after [0-9]+ ms .*; git .* ran out of time' .fgos/observe/records && grep -rhF '"kind":"fgos.land.refusal"' .fgos/observe/records | grep -F '"fgos.land.refusal.code":"git-timeout"' | grep -E '"fgos.land.refusal.step":"(sync|fast-forward|commit|push|publish)"'

**Evidence**

> plans/261218-1529-land-git-timeout-traced-and-named/plan.md:115 - criterion 8 is [core][live-proof: supervisor] with its pass condition
> CHANGELOG.md:125 - the step-and-Git-command change is listed under v0.2.0-rc.46; later tags reach rc.52
> apps/fgos/src/wiring/land/refusal.rs:73 - the recorded step is the land's own step, falling back to one read from the code
> apps/fgos/src/wiring/land/refusal.rs:99 - the fgos.land.refusal metric carries the code and step attributes only
> apps/fgos/src/wiring/land/refusal.rs:119 - the friction detail names step, sub-step, code, time, scope and the timed-out Git call
> packages/land/rust/src/land.rs:205 - the Git command text with prepare, spawn and run times
> apps/fgos/src/wiring/land.rs:350 - the refused answer is the detail plus a 'steps reached' line
> .fgos/observe/records/305ce4fa-8c7c-40d7-a523-18d345963001.jsonl - a land git-timeout friction of 2026-12-15, before the change, reads 'step prepare' with no Git command
> .fgos/installation/activation.json - the active release sha256:cccf0bd4 is a local build activated 2026-12-24; that it contains commit 8cbcd567ea is inferred, not verified

Source: p-fwcs5dcqre

discussion: settled
