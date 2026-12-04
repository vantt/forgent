---
id: p-abazvjazgt
title: doctor --fix never converges on an unactivated project (packaging, priority low; found by the S4 facts phase)
status: done
priority: P3
area: packaging-distribution
created: 2026-11-21
---

# Why

The WAL fix refuses with git-fence-missing and the hook rows stay shim-missing, so next stays ["fgos doctor --fix"] after any number of runs on a project that is not activated.

# Done when

A run of doctor --fix on an unactivated project either converges or says plainly that activation comes first, and stops suggesting itself.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 5, landed at fe2d6f13e1 (2026-12-04). Doctor now says plainly that activation comes first and points at `fgctl init`, so `next` no longer repeats `fgos doctor --fix`: the Git fence row names `fgctl init` on an unactivated project and `fgctl upgrade` where a release is already active, and the Rust doctor reads the activation path through the host-runtime door (`activation_record_path`, `ready_activation`) as the git row does. Proof `doctor_without_node_fails_each_bridged_row_naming_node_once_and_the_host_rows` asserts the advice the fixture is given.
