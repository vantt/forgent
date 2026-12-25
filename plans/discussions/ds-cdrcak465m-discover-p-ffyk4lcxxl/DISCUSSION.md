---
id: ds-cdrcak465m
title: "Discovery: A shell hook warns or blocks cargo build|test --workspace and cargo build --release in agent shells"
status: settled
source:
  - p-ffyk4lcxxl
created: 2026-12-24
case: wf-run-1798113416410-693f26ce
---

# Discovery: A shell hook warns or blocks cargo build|test --workspace and cargo build --release in agent shells

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The change is well scoped: a PreToolUse rule on agent shell calls that warns (later blocks) on 'cargo build|test --workspace' and 'cargo build --release' and names 'cargo check -p', 'fgos coding test run' and 'fgos release check'. It can follow the existing delete-guard hook. The one open choice (block, warn only, or doctrine only; recommended: warn first, then block) is an owner approval item rather than missing information: planning must ask it and hold an answered q- id before the plan is ready, so a 'lane: fast' plan would need that batched question too. No answered question for this row was confirmed.

## 4. Quyết định đã chốt

**D1**

> The mode is not decided by the owner yet. The row's recommendation (warn first, then block) is the default to put in the question; a 'doctrine only' answer would end the item with no hook.

**D2**

> The closing-gate and release exemption is mostly structural: the hook sees only the command an agent types, not cargo started as a child of 'fgos release check', 'fgos coding test run' or the staging scripts. Planning decides whether a hand-typed release build still needs an exemption.

**D3**

> For planning: how Codex, agy, OMP and Pi can show a warning without refusing was not verified.

**D4**

> For planning: choose the crate that owns the verdict. The delete verdict belongs to the git crate, which is not the place for a cargo rule.

## Hand-off

**Outcome (the item as written)**

> A shell hook warns or blocks cargo build|test --workspace and cargo build --release in agent shells
> 
> 
> # Why
> 
> Plan 261218-2353 phase 9 put the compile-loop rule (check while editing, test once when done) into domains/coding/instructions/coding-verification-discipline.md, but it is advice only. Full workspace builds from many agents at once are the measured bottleneck (phase 8); one workspace build is about 300 CPU-s and about 18 GB written (phase 1). A hook changes shared agent-shell configuration, a trust-boundary change, so it needs an owner question first (block, warn only, or doctrine only; recommended: warn first, then block).
> 
> # Done when
> 
> An agent shell refuses or warns on those commands and names the allowed alternative (cargo check -p, fgos coding test run, fgos release check); agents on the closing-gate and release path are exempt; one test proves the refusal; the owner question has an answered q- id.
> 
> # Notes
> 
> Debt-ok criterion 3 of phase 9. Source: plans/261218-2353-rust-test-run-faster/reports/compile-loop.md.

**Verify command**

> cargo test -p fgos --test cargo_command_guard_hook

**Evidence**

> domains/coding/instructions/coding-rust-compile-loop.md:27 - the rule already forbids typing 'cargo build --release' and any '--workspace' cargo command; lines 23-26 name the allowed ladder
> plans/261218-2353-rust-test-run-faster/plan.md:67 - criterion 11: raw cargo outside fgOS doors stays uncontrolled and the options get their own row
> plans/261218-2353-rust-test-run-faster/plan.md:69 - criterion 13: the hook is one backlog row with its owner question (shared configuration, trust boundary)
> packages/distribution/contracts/agent-hooks.v1.json:39-45 - existing Bash PreToolUse row whose shell prefilter calls 'fgos hook main-checkout-delete-guard'
> apps/fgos/src/wiring/delete_guard_hook.rs:1-12 - that hook reads each CLI's payload, refuses with exit 2 or a deny answer, and fails open
> apps/fgos/src/routing.rs:152-166 - closed list of hook kinds where a new kind registers
> packages/distribution/rust/src/agent_hooks.rs:753-757 - hook rows are rendered from one table
> scripts/build-rust-distribution.mjs:35-47 - the staging script runs the release build itself, so a hook on the typed command does not see it
> docs/how-to/measure-a-real-case.md:117 - a how-to tells the reader to type 'cargo build --release --workspace', which the hook would hit

Source: p-ffyk4lcxxl

discussion: settled
