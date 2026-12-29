---
id: ds-kkeqzs3ra4
title: "Discovery: Đo các tín hiệu mở lại ở workflow.md mục 14 chưa có số: số lần từ chối `playbook-case-admits-via-pro"
status: open
source:
  - p-ajh6wqjubq
created: 2026-12-25
case: wf-run-1798161827629-b32fa259
---

# Discovery: Đo các tín hiệu mở lại ở workflow.md mục 14 chưa có số: số lần từ chối `playbook-case-admits-via-pro

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> playbook-case-admits-via-proposer-only: .fgos/runtime/keeper/runs.log holds 607 lines with this refusal, naming 8 Playbook cases (3 of them account for about 585). These are the keeper's own automatic starts, a bug addressed by plan 261222-1351, so they do not show a third party needing admission (the N17 signal). All sit at or above line 609, before the first timestamp in the log (line 614, 2026-12-23T22:22Z); none appear after it. nested-write-from-confined-worker and seat-launch-ceiling: no real refusal identified. consent-stale: name matches exist in captured stderr and tool results; the one sample opened was test source text, the rest were not opened. No count here is enough to decide Shape C or F16.

**Open: the missing point**

> How the three names without a usable count are to be measured. Either the owner accepts 'no refusal found in this checkout's retained records' as the answer (not a proven zero), or refusals must first be recorded and counted over a stated window, which is a code change. It is also open whether real runs on other machines or other projects using fgOS count.

**Evidence**

> docs/platform/workflow/spec.md:719 - R1/F16 reopens on the number of named refusals of nested writes, or on the owner choosing F16
> docs/platform/workflow/spec.md:727 - N17/Shape C reopens on a third party needing admission, measured by refusal count or real waiting
> .fgos/runtime/keeper/runs.log:609 - last playbook-case-admits-via-proposer-only line; line 614 is the first generated_at (2026-12-23T22:22:08Z)
> plans/261222-1351-keeper-holds-driven-and-failed-cases/plan.md:44 - the keeper started Playbook case steps that admission always refuses
> plans/261222-1351-keeper-holds-driven-and-failed-cases/plan.md:49 - 96 refused starts over 8 cases measured on fg-server on 2026-12-22; the gap to 607 today was not explained
> packages/run-result/rust/tests/unit_summary.rs:366 - the sampled consent-stale stderr match is this test fixture line

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Đo các tín hiệu mở lại ở workflow.md mục 14 chưa có số: số lần từ chối `playbook-case-admits-via-pro
> 
> 
> # Why
> 
> Đo các tín hiệu mở lại ở workflow.md mục 14 chưa có số: số lần từ chối `playbook-case-admits-via-proposer-only` (N17), số lần từ chối `nested-write-from-confined-worker` (R1/F16), số lần `consent-stale` và `seat-launch-ceiling`
> 
> # Done when
> 
> Có số theo tên từ run thật đủ để owner quyết giữ hay mở lại Shape C và relay F16
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> Re-minted 2026-12-15 from the hand-written id `wf-reopen-watch-measurements` (never minted, broke the backlog-item naming rule); same text, history stays on `wf-reopen-watch-measurements`, now dropped.

**Open point**

> How the three names without a usable count are to be measured. Either the owner accepts 'no refusal found in this checkout's retained records' as the answer (not a proven zero), or refusals must first be recorded and counted over a stated window, which is a code change. It is also open whether real runs on other machines or other projects using fgOS count.

Source: p-ajh6wqjubq
