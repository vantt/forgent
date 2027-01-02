---
id: p-iumxmviudu
title: "Component platform-foundations has no covered file left: decide its model shape"
status: proposed
priority: P3
area: component-authority
workType: task
source:
  - discussion:ds-kfkfpfxwt3
parent: p-imqzfvepfo
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

harden-next-round land point 2 deleted src/util/unique-tmp-tag.mjs, the last covered file under platform-foundations' paths. The model now carries platform-foundations as `designed` with no paths and a reason that names this row, and `fgos coding authority check --all` reports 0 violations and 0 problems (checked 2026-12-19), so the status-without-code problem is gone. What stays open is the named debt: the shared helpers the component describes (path and text helpers) have no Rust home, while the laws L1-L10 stay in docs/platform/platform-foundations.md.

# Done when

The shared helpers have a covered Rust home (a path, an owned door or a provided contract) and the component's paths and reason say so, or the owner retires the row and aliases it to its successor through fgos authority declare. `fgos coding authority check --all` stays at 0 problems.

# Notes

Opened by the harden-next-round land point 2 integrator, 2026-12-16. Rewritten 2026-12-19: the check-failure part of the original Done when is already met.
