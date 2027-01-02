---
id: p-ebe6voxj72
title: Every key and value of the workflow files has one machine-checked definition that the validator and the agent's vocabulary both come from
status: proposed
area: workflow
workType: task
created: 2026-12-28
createdBy: agent:claude-o66y@fg-server2
---

# Why

The loader is hand-written code that refuses unknown keys in places, and the syntax an agent reads is a hand-written reference (fgos-workflow, references/definition-syntax.md). Nothing ties the two, so a new key such as onIntent can ship in the loader while an agent that writes a workflow never learns it, or learns it wrongly. packages/workflow/contracts/definition/validate.v1.json records test cases, it is not a schema.

# Done when

(1) Every file of the workflow family (workflow YAML, the domain registry with its route table and intent routes, and any other file the loader reads) is validated against one declared definition of its keys, types and allowed values, and an unknown key or value is refused at every level with the place and the allowed set. (2) The vocabulary an agent reads when it writes or changes a workflow comes from that same definition, or a check fails when the two differ; each key says what it does and when to use it. (3) The skill that authors workflows points the agent at it. (4) Adding a key without its meaning fails a check, proven for onIntent.

# Notes

Owner request 2026-12-29. Look first at what exists before designing: the validator in packages/workflow/rust/src/definition/validate.rs, the reference above, and plan 261228-2356-shaper-self-serve-and-intent-router, which adds onIntent. RUL104 (better, not bigger): replace the hand-kept copy, do not add a third one.
