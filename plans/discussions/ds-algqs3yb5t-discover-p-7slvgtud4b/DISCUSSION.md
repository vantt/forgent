---
id: ds-algqs3yb5t
title: "Discovery: Hardware for land gates: 64 GB RAM or a separate gate machine"
status: open
source:
  - p-7slvgtud4b
created: 2026-12-24
case: wf-run-1798110952361-b8b8118f
---

# Discovery: Hardware for land gates: 64 GB RAM or a separate gate machine

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The hardware condition is not met today (free -g: 45 GiB total; swap 7 of 7 GiB used at the time of reading). The item cannot be closed or planned as written for two reasons. First, 'a land gate under the usual parallel load' names a gate the land door no longer runs; verification now happens before land in the branch worktree, and the release check certifies the trunk. Second, the separate-machine option has no mechanism found in the repository (the release check runs its commands in a local checkout), so that option may need code although the item says no code change.

**Open: the missing point**

> Owner decision: (a, recommended) raise this machine to 64 GB or more, which needs no code, and restate the proof as 'a release check plus pre-land verification under the usual parallel load finishes without a resource failure'; (b) use a separate gate machine, which needs new work to run the release check remotely; (c) close the row if the heavy-job queue and the removal of the land gate have already ended the resource failures. It is not measured whether such failures still happen today, and 'usual parallel load' is not defined.

**Evidence**

> free -g on 2026-12-24 - Mem total 45 GiB, available 36 GiB; Swap total 7 GiB, used 7 GiB
> docs/platform/land/spec.md:36 - the land door runs no shell command
> docs/platform/land/spec.md:43 - the release check certifies the trunk; a land trusts its caller's verification
> .fgos/config.yaml:470 - release.checks lists the node tests, rust tests, authority check and format check
> packages/session-host/rust/src/release.rs:573 - the release check makes a local checkout and runs each command there (lines 595-621)
> plans/261213-0816-stop-self-congestion/reports/closing-report.md:76 - hardware is a named owner action from 2A
> plans/261213-0816-stop-self-congestion/plan.md:276 - the follow-up is about a machine for release gates, and the queue makes heavy jobs run one at a time

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Hardware for land gates: 64 GB RAM or a separate gate machine
> 
> 
> # Why
> 
> Named follow-up of plan 261213-0816-stop-self-congestion (owner action from 2A): land gates take 20 to 30 minutes on this machine and fail under memory pressure (ETIMEDOUT, host timeouts) when several run at once.
> 
> # Done when
> 
> This machine has 64 GB of RAM or more, or release and land gates run on a separate machine, and a land gate under the usual parallel load finishes without a resource failure.
> 
> # Notes
> 
> Owner action; no code change. Detail: plans/261213-0816-stop-self-congestion/reports/closing-report.md, Named follow-ups.

**Open point**

> Owner decision: (a, recommended) raise this machine to 64 GB or more, which needs no code, and restate the proof as 'a release check plus pre-land verification under the usual parallel load finishes without a resource failure'; (b) use a separate gate machine, which needs new work to run the release check remotely; (c) close the row if the heavy-job queue and the removal of the land gate have already ended the resource failures. It is not measured whether such failures still happen today, and 'usual parallel load' is not defined.

Source: p-7slvgtud4b
