---
id: p-g4wltf3zwd
title: Confinement policy, driver and request vectors do not run on Windows
status: proposed
priority: P3
area: execution
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

The execution engine's confinement vectors (packages/execution/engine/tests/all.rs: confinement_policy, confinement_driver, confinement_request) hold the bwrap cage: POSIX roots, owner modes, symlinks and /usr/bin/bwrap. They are gated to Unix, like confinement_cleanup. A Windows seat that needs confinement is refused by name (posture-unavailable, docs/platform/git/spec.md), so there is no Windows cage to prove; the gate hides about 34 vectors from the Windows leg.

# Done when

A Windows confinement backend exists and the three modules run on Windows with their cases, or the refusal by name is the only Windows behaviour and one Windows test proves that refusal for each module's entry point and the gates are removed.

# Notes

Named gap of the Windows CI plan (phase 7). Test files: packages/execution/engine/tests/all.rs cfg(unix) on confinement_driver, confinement_policy, confinement_request; src/confinement/policy/resolver.rs seat_target_tests.
