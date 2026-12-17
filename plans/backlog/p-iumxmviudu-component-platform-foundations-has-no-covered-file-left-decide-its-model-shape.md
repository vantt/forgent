---
id: p-iumxmviudu
title: "Component platform-foundations has no covered file left: decide its model shape"
status: proposed
priority: P3
area: component-authority
workType: task
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

harden-next-round land point 2 deleted src/util/unique-tmp-tag.mjs, the last covered file under platform-foundations' paths (its copy lives in scripts/lib/fs-safe.mjs, repository tooling outside the coverage roots). fgos authority check --all now reports status-without-code for platform-foundations (problems 3 -> 4). The component holds the locked laws L1-L10 in docs/platform/platform-foundations.md, so it is not plainly retired; making it designed, giving it a door or contract, or folding it into another component is a model decision.

# Done when

platform-foundations has an honest model shape (a covered path, an owned door or provided contract, or a retired row aliased to its successor through fgos authority declare), and fgos authority check --all reports no status-without-code problem.

# Notes

Opened by the harden-next-round land point 2 integrator, 2026-12-16.
