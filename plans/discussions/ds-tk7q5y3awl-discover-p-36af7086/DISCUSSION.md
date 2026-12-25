---
id: ds-tk7q5y3awl
title: "Discovery: `research-260929-1203-herdr-cook-plan-vs-fgos-dispatch-coordination.md` đề xuất chạy thật một plan 3"
status: open
source:
  - p-36af7086
created: 2026-12-25
case: wf-run-1798166472518-7a2a630f
---

# Discovery: `research-260929-1203-herdr-cook-plan-vs-fgos-dispatch-coordination.md` đề xuất chạy thật một plan 3

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal (run one real 3-4 phase plan through herdr-cook-plan and through fgOS on the same external project, then record friction and throughput) reads clearly, but its two inputs are undecided and its original purpose may have moved.

**Open: the missing point**

> (1) Which external project the comparison runs on: both source reports leave it open and name mdview only as a candidate; a later owner answer dropped mdview from a different rollout (HARDEN landing), which does not settle this either way. (2) Which real 3-4 phase plan is run: none is named in the row or the reports read. (3) Whether the comparison is still wanted in its original form: it was proposed to arbitrate keeping or thinning the dispatch/coordination engine, and that engine is now retired. If it is still wanted, the fgOS side would be the current path (fgos-cook, fgos workflow start --units), and the owner should confirm that is the side to measure.

**Evidence**

> plans/backlog/p-36af7086-research-260929-1203-herdr-cook-plan-vs-fgos.md:18 - done-when requires one full run through each side on the same external project with concrete friction/throughput notes; it names neither project nor plan
> plans/reports/research-260929-1203-herdr-cook-plan-vs-fgos-dispatch-coordination.md:97 - proposes the bake-off before further investment; measures wall time, human interventions, tokens, review findings, infrastructure stalls; asks for herdr >= 0.9.1
> plans/reports/research-260929-1203-herdr-cook-plan-vs-fgos-dispatch-coordination.md:111 - which external project to use is listed as an unresolved question
> plans/reports/deep-comparison-260929-1446-harness-simplicity-herdr-cook-plan-vs-fgos.md:167 - project still open; mdview only a candidate
> plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md:271 - owner dropped mdview and mcp-skill-hub from the HARDEN landing list
> docs/platform/agent-coordination/spec.md:24 - the coordination engine was retired in 2180b4e72701bb090288af8fe8021008d9d42079
> docs/platform/runner/spec.md:60 - a plan's work now runs with fgos run or fgos workflow start --units and lands with fgos land
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:353 - the row is recorded as not started
> plans/backlog/p-n536gu4to3-a-project-other-than-fgos-installs-configures-and-runs-on-fgos-end-to-end.md:21 - the row's goal asks a second real project to complete install through one landed change with friction recorded; it names no project either

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> `research-260929-1203-herdr-cook-plan-vs-fgos-dispatch-coordination.md` đề xuất chạy thật một plan 3
> 
> 
> # Why
> 
> `research-260929-1203-herdr-cook-plan-vs-fgos-dispatch-coordination.md` đề xuất chạy thật một plan 3-4 phase qua cả `thieung/herdr-cook-plan` lẫn engine dispatch/coordination riêng của fgOS trên MỘT PROJECT NGOÀI repo này (đúng mission #1/#2, D-ADR0035 (ranh giới sứ mệnh fgOS) trong `docs/platform/platform-foundations.md#d-adr0035-xác-lập-ranh-giới-sứ-mệnh-fgos-phục-vụ-project-khácbusiness-workflow-không-tự-phát-triển-chính-nó-mặc-định` — fgOS tồn tại để phát triển project khác, không phải tự phát triển chính nó), để so sánh throughput/friction thật thay vì chỉ so code tĩnh. Chưa bắt đầu.
> 
> # Done when
> 
> Một plan thật (3-4 phase) chạy xong trọn vẹn một lượt qua `herdr-cook-plan` và một lượt qua chính engine fgOS, trên cùng một project ngoài; có ghi chú so sánh friction/throughput cụ thể, không chỉ lý thuyết
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> (1) Which external project the comparison runs on: both source reports leave it open and name mdview only as a candidate; a later owner answer dropped mdview from a different rollout (HARDEN landing), which does not settle this either way. (2) Which real 3-4 phase plan is run: none is named in the row or the reports read. (3) Whether the comparison is still wanted in its original form: it was proposed to arbitrate keeping or thinning the dispatch/coordination engine, and that engine is now retired. If it is still wanted, the fgOS side would be the current path (fgos-cook, fgos workflow start --units), and the owner should confirm that is the side to measure.

Source: p-36af7086
