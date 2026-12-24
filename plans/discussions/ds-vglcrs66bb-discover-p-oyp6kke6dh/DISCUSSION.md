---
id: ds-vglcrs66bb
title: "Discovery: F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã lan"
status: open
source:
  - p-oyp6kke6dh
created: 2026-12-24
case: wf-run-1798152840845-f65ecb00
---

# Discovery: F13: đổi tên vật lý theo một bước L10 riêng (`fgos-runner`, `src/runner/**`) sau khi lõi case đã lan

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> D-ADR0073 specifies the id and directory renames, which are still pending: `wf-run-` to `case-`, `.fgos/workflow-runs/` to `.fgos/cases/`, `unit-run-` to `unit-`, and 'attempt' to 'run' in Run Supervisor, with commands unchanged and a migration. The 'runner' half is stale: `bin/fgos-runner.mjs`, `src/runner/**` and `src/workflow/runner.mjs` are retired, while 'runner' still names other things such as the config namespace `runner.*` and `docs/platform/runner/`. The done-when ('runner' alone no longer means three things) refers to the three retired Node things, so it does not say what work is left.

**Open: the missing point**

> Scope of the 'runner' rename now that its named targets are retired: either drop that clause and keep only the D-ADR0073 renames, or also rename living names (config `runner.*`, `docs/platform/runner/`, the lock row `runner` the spec lists, `fgos-runner` text in refusal messages), and if so to what. The Workflow spec keeps these names until an owner-approved L10 step. To settle in the same pass: whether the 'unit-run' and 'attempt' renames also cover record field names and file names (`unitRunId`, `workflowRunId`, `attempt-intent.json`, `settle-attempt`), and whether migration rewrites ids already in append-only history or old ids stay readable.

**Evidence**

> docs/platform/workflow/spec.md:102 - 'runner' meant three things: the Work frontier loop (retired), `src/runner/**` (Execution Core and dispatch) and `src/workflow/runner.mjs` (retired at 3fda0e6433)
> docs/platform/workflow/spec.md:104 - living physical identifiers, including lock row `runner` and config `runner.*`, stay until a separate owner-approved L10 step
> apps/fgos/src/wiring/unit_run_host/host.rs:3 - `src/runner/execution/run.mjs` is a retired Node module, last at 85760c6f2; no `src/` directory is tracked
> apps/fgos/src/wiring/dispatch_decide.rs:273 - refusal text still says 'fgos-runner'
> core/config-standard/runner.yaml:4 - the config namespace is still `runner:`
> docs/platform/workflow/spec.md:845 - D-ADR0073 assigns the id, directory and 'attempt' renames to this backlog item, with migration
> packages/execution/rust/src/case_paths/mod.rs:38 - the case root is still `workflow-runs`
> packages/execution/engine/src/confinement/policy/roots.rs:22 - confinement roots name `{fgosDir}/workflow-runs`
> packages/distribution/contracts/doctor-registry.v1.json:235 - doctor row id `run-attempts-stuck` is still present
> plans/261024-2008-pattern-catalog-part-a/plan.md:4 - the Part A plan is `withdrawn`, and its line 20 excludes these id renames; whether the loop/pattern renames landed by another route was only spot-checked (no `PRESETS`, `defaultRule` or `research-fan-out-gated` hit in Rust sources or config-standard)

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

> Scope of the 'runner' rename now that its named targets are retired: either drop that clause and keep only the D-ADR0073 renames, or also rename living names (config `runner.*`, `docs/platform/runner/`, the lock row `runner` the spec lists, `fgos-runner` text in refusal messages), and if so to what. The Workflow spec keeps these names until an owner-approved L10 step. To settle in the same pass: whether the 'unit-run' and 'attempt' renames also cover record field names and file names (`unitRunId`, `workflowRunId`, `attempt-intent.json`, `settle-attempt`), and whether migration rewrites ids already in append-only history or old ids stay readable.

Source: p-oyp6kke6dh
