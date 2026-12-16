---
id: p-t5f7xzlpvc
title: Test planner reads its own call through the host argument parser
status: proposed
priority: P3
area: host-runtime
workType: task
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

The door row 'parse CLI arguments' (packages/component-authority/model/doors/parse-cli-arguments.yaml) still allows scripts/test-affected.mjs as a second reader of --flag tokens beside fgos_host_runtime::cli_args. Its retiredBy named no owner; harden-next-round acceptance 10 requires every door row's retiredBy to name an owner id or be lasting.

# Done when

scripts/test-affected.mjs reads its call through the host argument parser (or the planner moves into the host), its allowed entry is removed from parse-cli-arguments.yaml, and test/architecture.test.mjs passes.

# Notes

Opened by the harden-next-round land point 2 integrator, 2026-12-16. Low risk; repository tooling only.
