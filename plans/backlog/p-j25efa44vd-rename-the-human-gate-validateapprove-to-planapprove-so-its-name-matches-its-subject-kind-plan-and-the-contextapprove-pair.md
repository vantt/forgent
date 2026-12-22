---
id: p-j25efa44vd
title: Rename the human gate validateApprove to planApprove so its name matches its subject kind Plan and the contextApprove pair
status: proposed
area: human-gate
workType: task
created: 2026-12-22
createdBy: agent:claude-xpvr@fg-server
---

# Why

Owner suggestion 2026-12-22: the gate at the end of planning, before a plan's children are created, is called `validateApprove`, which reads as if it belonged to the validating step rather than being the plan gate.

Prior art: the name `planApprove` already existed. The redesign in docs/history/coding-planning-validating-gate-redesign merged `planApprove` (planning skill) and `validateApprove` (validating skill) into one gate placed in `fgos-coding-validating`, and left the record name of the merged gate as an open question (`planApprove` / `validateApprove` / a new name). `packages/human-gate/rust/src/subject.rs` already names the subject kind `Plan` (and `Context` for `contextApprove`), so `planApprove` is the symmetric name.

Measured 2026-12-22: about 177 lines name `validateApprove` outside plans/. Live code and contracts: packages/human-gate/rust/src/subject.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/src/wiring/metrics_sources.rs, apps/fgos/tests/cli_tests.rs, packages/workflow/contracts/definition/catalog.v1.json, definition/validate.v1.json, propose/propose.v1.json, packages/host-runtime/contracts/command-manifest.json, .agents/skills/fgos-coding-validating/references/gate-auto-approve-mechanics.md, docs/reading-map.md. The rest is history (docs/history, archive, plans), which is never rewritten.

The real cost is stored data: gate subjects are recorded as `work:<id>#validateApprove` in the event store, and events are immutable (law L3), so the old name must stay readable.

# Done when

`planApprove` is the only name written by the gate, the skills, the workflow contracts and the help text; the old name `validateApprove` is accepted only where a stored record carries it, in one named place, with one test that reads an old record; `rg -n validateApprove` finds nothing outside that place, history and archive; the owner has decided whether the skill and the workflow operation `validate-plan` keep their names.

# Notes

Cost to weigh: the skill `fgos-coding-validating` and the operation `validate-plan` keep the word validate, so after the rename the gate name and its owning skill differ; that moves an inconsistency instead of removing it unless they are renamed too. Out of scope of the plan for value facts (plan 261222-1138-value-facts-intake-discover, decision D8). Also separate: how far a fully specified item may run unattended (merge consent stays human, law L9).
