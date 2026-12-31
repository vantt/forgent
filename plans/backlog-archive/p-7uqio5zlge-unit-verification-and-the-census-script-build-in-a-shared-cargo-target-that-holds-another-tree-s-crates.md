---
id: p-7uqio5zlge
title: Unit verification and the census script build in a shared Cargo target that holds another tree's crates
status: done
statusC: done
area: execution
workType: bug
source:
  - discussion:ds-bdhpy2vkim
ceiling: execute
created: 2026-12-23
createdBy: supervisor:fgos-tzo5@fg-server2
---

# Why

The harness verification and the Git mutation census script build in a Cargo target shared between checkouts, which can hold crates of another tree, so a check can fail or pass on code that is not the branch's. Friction signature: stale-shared-cargo-target.

# Done when

A unit's verification and the census script build only from the crates of the tree they check, shown by a run with a target that another tree filled first.

# Notes

Reported by the lead of plan 261223-0017; the supervisor did not reproduce it. Source: plans/261223-0017-reboot-keeps-repository-identity/reports/lead-261223-2013-reboot-identity-closing.md

2026-12-26, lead of plan 261226-1233: this now reddens `fgos coding verify`. Ticket c-46258-1798296855449 at 26066108ae failed the citations check with E0061 in fgos-node-addon, because the shared Cargo directory held fgos-git compiled from another worktree and cargo took it as fresh by file time. The same source compiles clean. Verify called the red introduced and never started the tests. It works both ways: a branch that changes a public signature can redden the next verify of another branch. The lead asks for a higher priority.

2026-12-29, plan 261228-2356-shaper-self-serve-and-intent-router, fg-server2: a false red of the host pre-land verify, ticket c-34227-1798508642751 on the phase 1 worktree (head c6538115d2), RED after 54m39s. The shared release Cargo target (`.fgos/runtime/release/cargo-target`) held fgos-work-item, fgos-git and fgos-workflow built from the phase 2 worktree, newer than phase 1's files, so Cargo took them as fresh. The `fgos` crate then failed to compile in 38 s on symbols phase 1 does not have (missing field `intent`, no method `delete_claim_ref`, unresolved `definition::laws`); no phase 1 test ran. The 8978 tests in the log are the branch point's. The lead reports phase 4's verify had compiled against phase 2's crate the same way, and decided to run Rust phases one at a time from then on, which also removes the parallelism the plan was split for. Lead notes: `reports/lead-notes.md` of that plan. Seat runs share `.fgos/runtime/seat/cargo-target` the same way (p-7eksvudkbk).
