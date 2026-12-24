---
id: ds-spaki7tz4v
title: "Discovery: Seats are often cut off mid-way and their output is truncated, so work stops before it is done"
status: settled
source:
  - p-23sgjfdke6
created: 2026-12-24
case: wf-run-1798124108242-edae0d46
---

# Discovery: Seats are often cut off mid-way and their output is truncated, so work stops before it is done

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item can be planned. Scope is every place a seat's output or run is cut: name it with its cause, record a cut result as cut, and give each cut or truncated run a retry or park. The note 'where the owner sees it is still to be named' needs no owner answer, because the Done-when says each place; the owner also named the main symptom in the source discussion (long-output tasks on deepseek are always cut). Some cuts are already named (runner output-limit, head-ticket truncated marker, reply-too-large refusal). One gap found by reading code: the direct-mode classifier treats every non-error, non-pending stopReason as a completed reply, and no token-limit stop reason is matched anywhere in packages/ or apps/, so a reply cut at the model's token limit would not be recorded as truncated (inferred from code, not reproduced on a run). The inventory in this pass is not complete and no run records were read; the plan's first phase completes it. The one-week criterion can only be proven live.

## 4. Quyết định đã chốt

**D1**

> ds-paus4buons D10: facet 'seat runs to completion' includes no cut or truncation, and an executor that cannot finish a long brief leaves the route (plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md:80)

**D2**

> q-ndntnkx57f option A: claude goes first for code:implement while the deepseek/thehive long-brief failure stands (.fgos/config.yaml:51)

**D3**

> The 'no seat run of one live week' criterion is a live proof, so a plan should mark it as such with a named owner and keep the recording behaviour merge-provable

## Hand-off

**Outcome (the item as written)**

> Seats are often cut off mid-way and their output is truncated, so work stops before it is done
> 
> 
> # Why
> 
> Owner 2026-12-20 (ds-paus4buons round 19, goal seat and account lifecycle stable, facet run to completion): seats are often cut mid-way and their output is truncated. No open backlog row and no friction class covers truncated or cut-off seat output (scan of open rows and fgos friction classes, 2026-12-20); only execution-timeout exists.
> 
> # Done when
> 
> Each place where seat output is cut is named with its cause (CLI output cap, context or token limit, transport or reply size, timeout, kill), a truncated result is recorded as truncated instead of read as complete, and no seat run of one live week ends truncated or cut without a named cause and a retry or park.
> 
> # Notes
> 
> Where the owner sees it is still to be named (worker run results, head panes, session read, agent claim summaries). Related: p-hiuuaescu3, p-7svdtjfsij, friction class execution-timeout.

**Verify command**

> cargo test -p fgos-agent-protocol -p fgos-run-supervisor -p fgos-execution-engine -p fgos-execution

**Evidence**

> packages/agent-protocol/rust/src/direct/mod.rs:243-246 - only stopReason error is a stop; any other non-pending value, which would include a token-limit stop, ends the search as not an error
> packages/execution/engine/src/assignment_runner/seat.rs:469-475 - seat output is capped by maxBuffer, default 10485760 bytes
> packages/run-supervisor/rust/src/supervise.rs:1090-1099 - the supervisor stops an agent for cancel, output-limit, soft-deadline or idle
> packages/execution/engine/src/steps/settle_attempt.rs:168-181 - output-limit settles with a named cause, but a result already in the outbox is judged as reported whatever else the receipt says
> packages/run-supervisor/rust/src/head_ticket.rs:460-461 - a head verb result over the size cap is stored as truncated: true
> packages/session-host/rust/src/forwarder.rs:580-582 - a host answer over ANSWER_MAX_BYTES is refused reply-too-large
> packages/terminal-control/rust/src/core.rs:904 - a recent-lines read is clamped to MAX_RECENT_LINES (1000, port.rs:10)
> plans/discussions/ds-paus4buons-goal-chain-themes-and-goals/DISCUSSION.md:56 - owner, round 20: deepseek is always truncated, so tasks with long output are always cut; three earlier rows were closed and the failure recurred
> plans/backlog-archive/p-atqxw6gly4-deepseek-through-pi-on-thehive-stops-on-long-briefs-again-12-tier-8-and-tier-9-units-ran-with-no-edit-find-whether-the-output-limit-counts-pi-thinking-events-again-runner-priority-high.md - long briefs on deepseek/thehive still timed out after the fix; code:test and code:refactor still tried gemini then deepseek at 2026-12-07
> plans/backlog-archive/p-kxvb3kyj6s-runner-does-not-commit-when-worker-is-cut-off-by-quota.md - done: a worker cut off by quota must never produce a commit, so that cut point already has a rule

Source: p-23sgjfdke6

discussion: settled
