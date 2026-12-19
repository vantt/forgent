---
id: p-bii76twi4s
title: Declare the integration gate command on the integrate activity of the coding/deliver workflow, not on a capability
status: proposed
priority: P3
area: workflow
workType: task
created: 2026-12-19
createdBy: agent:claude-oc4v@fg-server2
---

# Why

fgos workflow gate and the propose check read the whole-worktree gate command from capabilities.<capability>.verify (RUL-WF-32, RUL-WF-35; apps/fgos/src/wiring/workflow.rs, packages/workflow/rust/src/propose/mod.rs gate-command-missing). A capability is a routing signal (which seat does the work), while the gate proves the integrated tree, which is the integrate activity of domains/coding/workflows/deliver.yaml (unit kind integrate, guard integration-receipt needing a verify-receipt). The spec already admits the mismatch: the integrate activity carries no capability, so a caller must pass --capability only to pick a command. Declaring the command in the workflow would keep it with the guide it belongs to, let each workflow (deliver, cleanup) carry its own gate, and drop the --capability argument that has no meaning for integrate. Raised by the owner on 2026-12-19 while diagnosing a lead that could not open a case; that blocker turned out not to need this change (.fgos/config.yaml already declares capabilities.code:implement.verify since 3d6ae1289a, and propose accepts the plan on the current release).

# Done when

A workflow definition can declare the gate command on its integrate activity; the gate and the propose check read it from there and no longer from capabilities.<cap>.verify; the --capability argument of fgos workflow gate is gone or no longer selects the command; the command is read only from a trusted source (the registered definition, never the branch worktree), preserving the rule in core/config-schema/verify.schema.yaml that a branch never chooses its own checks; RUL-WF-32 and RUL-WF-35 in docs/platform/workflow/spec.md are superseded with a decision entry; every caller moves and the old capability path is deleted in the same change (one door, L10); the owning tests are the gate and propose tests in packages/workflow/rust and apps/fgos/tests.

# Notes

Design questions to settle first: where the gate reads the definition from (main checkout or registered pack, never the worktree); whether the coding pack declares fgos coding verify (generic, reads the project's verify.checks) so the project keeps deciding what verify means; how a project overrides the pack default; migration of the existing capabilities.code:implement.verify declaration. This changes a locked workflow rule and a trust line, so it needs an owner decision before ready (beyond-the-rule item). Not urgent: nothing is blocked by it. Unverified: whether the unit schema already has room for a verify key on an activity.
