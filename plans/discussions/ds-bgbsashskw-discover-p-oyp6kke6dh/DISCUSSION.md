---
id: ds-bgbsashskw
title: "Discovery: F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã lan"
status: open
source:
  - p-oyp6kke6dh
created: 2026-12-24
case: wf-run-1798152953975-0fa931ba
---

# Discovery: F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã lan

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The D-ADR0073 half is settled and still open in code: case ids are minted as wf-run-, unit ids as unit-run-, and the Run Supervisor still uses 'attempt'. The other half targets `fgos-runner` and `src/runner/**`, which are retired. The workflow spec also lists the lock row `runner` and the config branch `runner.*` as live names held for an owner-approved L10 step, and no new name for either was found. The row's done-when speaks only about 'runner', so it cannot judge the remaining work.

**Open: the missing point**

> Owner scope for the 'runner' half. (A) Recommended: treat it as met by the deletion of the three Node meanings, keep the lock row `runner` and `runner.*`, narrow this row to the D-ADR0073 id, directory and 'attempt' renames with their migration, and rewrite the done-when to match. (B) Also rename the lock row and/or `runner.*` (and possibly docs/platform/runner and the `assignment_runner` module), in which case the new names must be chosen and `runner.*` needs a config conversion in every project.

**Evidence**

> plans/backlog/p-oyp6kke6dh-f13-i-t-n-v-t-l-theo-m-t-b-c-l10-ri-ng-fgos-runner-src-runner-sau-khi-l-i-case-lan.md:16 - the row names `fgos-runner` and `src/runner/**`, plus the D-ADR0073 id, directory and 'attempt' renames with migration and no command change
> plans/backlog/p-oyp6kke6dh-f13-i-t-n-v-t-l-theo-m-t-b-c-l10-ri-ng-fgos-runner-src-runner-sau-khi-l-i-case-lan.md:20 - done-when is only that 'runner' alone no longer means three things, and all callers move in one change
> docs/platform/workflow/spec.md:102 - the three meanings are the Work frontier loop, Execution Core plus dispatch (`src/runner/**`), and the workflow scheduler (`src/workflow/runner.mjs`)
> docs/platform/workflow/spec.md:104 - lists `src/runner/**`, the lock row `runner` and the config branch `runner.*` among names kept until an owner-approved L10 step
> src - `git ls-files src bin` returns nothing; commits 6943966d04 and bebe5a70f5 (and others) deleted the Node runner code
> packages/holder-lock/contracts/lock-registry.v1.json:32 - a lock row named `runner` is still live
> packages/execution/rust/src/runner_config/mod.rs:33 - the `runner.*` config branch is still live
> docs/platform/workflow/spec.md:845 - D-ADR0073 assigns the wf-run- to case-, .fgos/workflow-runs/ to .fgos/cases/, unit-run- to unit- and 'attempt' to 'run' renames to this item, with migration
> apps/fgos/src/wiring/workflow_start.rs:447 - new case ids are still minted as `wf-run-{}-{}`
> packages/execution/engine/src/unit_run/start.rs:512 - new unit ids are still minted as `unit-run-{}-{}`
> apps/fgos/src/wiring/doctor/run_supervisor.rs:43 - the doctor check is still `run-attempts-stuck`
> packages/execution/engine/src/steps/mod.rs:174 - the `settle-attempt` step name is still live
> plans/261024-2008-pattern-catalog-part-a/plan.md:4 - the Part A plan is `withdrawn`, although `runner.loops` (core/config-schema/runner.schema.yaml:220) and packages/execution/rust/src/loops/ exist, so the loop/pattern rename needs no work here

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã lan
> 
> 
> # Why
> 
> F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã land; cùng đợt, theo D-ADR0073 (owner 2026-10-24): đổi id và thư mục cho một chữ một tầng — `wf-run-…`→`case-…`, `.fgos/workflow-runs/`→`.fgos/cases/`, `unit-run-…`→`unit-…`, chữ "attempt" trong Run Supervisor (`attempt.lock`, `settle-attempt`, `run-attempts-stuck`…)→"run"; **không đổi lệnh nào** (`fgos run`, `fgos workflow …` giữ nguyên); có migration cho sổ case và record của mọi project; phần loop/pattern đổi trong Phần A của `plans/261023-1619-collaboration-degree-spec/`
> 
> # Done when
> 
> Tên "runner" đứng một mình không còn chỉ ba thứ khác nhau; mọi caller chuyển trong một đợt
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> Re-minted 2026-12-15 from the hand-written id `wf-physical-rename` (never minted, broke the backlog-item naming rule); same text, history stays on `wf-physical-rename`, now dropped.

**Open point**

> Owner scope for the 'runner' half. (A) Recommended: treat it as met by the deletion of the three Node meanings, keep the lock row `runner` and `runner.*`, narrow this row to the D-ADR0073 id, directory and 'attempt' renames with their migration, and rewrite the done-when to match. (B) Also rename the lock row and/or `runner.*` (and possibly docs/platform/runner and the `assignment_runner` module), in which case the new names must be chosen and `runner.*` needs a config conversion in every project.

Source: p-oyp6kke6dh
