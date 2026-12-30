---
id: ds-vw32sp3qkk
title: "Discovery: fgos backlog checkpoint refuses drift-done-item-plan-running when the plan fact is done but its plan.md render still says running, so it cannot render away the drift it checks (work-item, P1)"
status: settled
source:
  - p-zmt4sl2wmt
created: 2026-12-24
case: wf-run-1798149516940-5e9959aa
planner: head:planner-ds-vw32sp3qkk
host: fg-server-sqs7es
---

# Discovery: fgos backlog checkpoint refuses drift-done-item-plan-running when the plan fact is done but its plan.md render still says running, so it cannot render away the drift it checks (work-item, P1)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A checkpoint must never close a cited row as done while leaving that row's done plan.md at running, and the drift check must judge the state after the checkpoint's own writes. The item's stated cause does not hold for the ordinary path: rendered files are written before port.index runs, and an existing test covers a store-done plan whose file says running. From code reading (not run), one path does fit the refusal: a judged plan whose plan.md the reverse load skips keeps its running bytes, while its cited rows still close and render done. The trigger of the 2026-12-19 refusal is not confirmed.

## 4. Quyết định đã chốt

**D1**

> Reproduce the refusal in a failing test before changing code; start with a judged plan whose plan.md the load skips (for example a refused claim-field hand edit), then check the withheld and held paths.

**D2**

> Fix the invariant, not the drift rule: rows of a plan and that plan's done render land together or neither does; do not relax drift-done-item-plan-running.

**D3**

> The item asks for the test in apps/fgos/tests/portfolio_check.rs, but that file drives check_portfolio and the index builder; the checkpoint-level reproduction likely belongs in apps/fgos/tests/backlog_checkpoint.rs, which owns the checkpoint (one owning proof).

**D4**

> Also check the store-rendered index path (checkpoint_index), which runs no drift check and so could land done rows under a running plan.

## Hand-off

**Outcome (the item as written)**

> fgos backlog checkpoint refuses drift-done-item-plan-running when the plan fact is done but its plan.md render still says running, so it cannot render away the drift it checks (work-item, P1)
> 
> 
> # Why
> 
> On 2026-12-19 plan 261219-1634-fast-p-7t2jdbzscj was set done through the door (fact version claude-olc4@fg-server 11:46Z) but its plan.md frontmatter still renders status: running. The checkpoint derives row p-7t2jdbzscj as done from the plan fact, then the drift check in apps/fgos/src/wiring/portfolio.rs (rule drift-done-item-plan-running) reads the stale plan.md and refuses: checkpoint-row-invalid. Every checkpoint on this checkout is refused until the render changes, and only the checkpoint writes that render.
> 
> # Done when
> 
> A plan whose fact is done renders done in the same checkpoint that derives its cited row done, and the drift check judges the facts or the renders after this checkpoint's own writes, not the stale file; a test in apps/fgos/tests/portfolio_check.rs reproduces the refusal first.
> 
> # Notes
> 
> Seen by head:supervisor-forgent on 2026-12-19 19:47 local. Refusal text: checkpoint-row-invalid: item-invalid: drift-done-item-plan-running: backlog item 'p-7t2jdbzscj' is 'done' but citing plan '261219-1634-fast-p-7t2jdbzscj' is 'running'.

**Verify command**

> cargo test -p fgos --test backlog_checkpoint && cargo test -p fgos --test all portfolio_check

**Evidence**

> apps/fgos/src/wiring/backlog_checkpoint.rs:853-859 - the load's rendered files are written to disk before the index step
> apps/fgos/src/wiring/backlog_checkpoint.rs:873-898 - port.index runs only when the load produced no index, and maps a row error to checkpoint-row-invalid
> apps/fgos/src/wiring/portfolio.rs:836-859 - the index builder prefixes row errors with item-invalid, matching the reported refusal text
> apps/fgos/src/wiring/portfolio.rs:1308-1319 - drift-done-item-plan-running compares the item file and plan.md on disk
> apps/fgos/src/wiring/backlog_checkpoint.rs:2635-2642 - a refused hand edit skips the whole file
> apps/fgos/src/wiring/backlog_checkpoint.rs:2802-2834 - rows in request.closing are closed without regard to whether their plan file was skipped
> apps/fgos/src/wiring/backlog_checkpoint.rs:3089 and :842 - skipped files are removed from what is written, so a skipped plan.md stays as it was
> apps/fgos/src/wiring/backlog_checkpoint.rs:3025-3040 - a plan not judged in this checkpoint whose render says done is withheld when the tip does not say done
> apps/fgos/tests/backlog_checkpoint.rs:3375-3440 - existing test: store-done plan with a running file checkpoints and renders done
> commit 77ca2c5384 (2026-12-19 19:46:53 +0700) - a checkpoint rendered plan 261219-1634-fast-p-7t2jdbzscj from running to done and removed its base line

Source: p-zmt4sl2wmt

discussion: settled
