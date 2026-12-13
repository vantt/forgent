---
id: p-pif5xjrocn
title: "A stale `prefer` entry in a test config fails three test files away from its cause (test helpers, priority low; source: main red on 2026-11-17 in the workflow seats and CLI tests, fixed in `fix/workflow-red-after-p15`)"
status: done
priority: P3
area: unplaced
created: 2026-11-17
---

# Why

`useDistinctFamilies` replaced the executors but left `runner.roles` and `runner.personas` naming `test-node`, so the failure surfaced in the seats and CLI tests, not at the helper that built the config.

# Done when

The config fixture helpers check once that every `prefer` entry (capability, role, persona) names a registered executor and fail at the helper, naming the entry, when it does not; no test file repeats the check.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-1134-tiers-0-8-late-rows phase 10, landed at f18c35ede6 (2026-12-05). `assertPreferNamesRegisteredExecutors` runs once inside `useDistinctFamilies` before it writes the config and checks every `prefer` pool in `capabilities`, `roles` and `personas` against `runner.executors`, failing at the helper and naming the entry, so no test file repeats the check. Proof `the workflow fixture refuses a prefer entry that names no registered executor, naming the entry, and accepts a pool of registered ones`.
