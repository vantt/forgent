---
id: p-7uqio5zlge
title: Unit verification and the census script build in a shared Cargo target that holds another tree's crates
status: proposed
area: execution
workType: bug
source:
  - discussion:ds-bdhpy2vkim
created: 2026-12-23
createdBy: supervisor:fgos-tzo5@fg-server2
---

# Why

The harness verification and the Git mutation census script build in a Cargo target shared between checkouts, which can hold crates of another tree, so a check can fail or pass on code that is not the branch's. Friction signature: stale-shared-cargo-target.

# Done when

A unit's verification and the census script build only from the crates of the tree they check, shown by a run with a target that another tree filled first.

# Notes

Reported by the lead of plan 261223-0017; the supervisor did not reproduce it. Source: plans/261223-0017-reboot-keeps-repository-identity/reports/lead-261223-2013-reboot-identity-closing.md
