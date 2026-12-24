---
id: ds-r7cpx24x45
title: "Discovery: Trunk red is detected and owned: a trunk verifier runs after code lands, and a red GitHub CI run on main is raised instead of staying silent"
status: settled
source:
  - p-ch3ylgdvwj
created: 2026-12-24
case: wf-run-1798097619582-92158c49
---

# Discovery: Trunk red is detected and owned: a trunk verifier runs after code lands, and a red GitHub CI run on main is raised instead of staying silent

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The outcome, triggers, attribution target, raise recipient and no-auto-revert rule are all stated; what is left (who triggers the verifier, how a batch is attributed, how CI results are read) is design for planning.

## 4. Quyết định đã chốt

**D1**

> Tests leave the land door first; trunk detection is this follow-up (owner 2026-12-15, brainstorm-261215-1137)

**D2**

> The verifier runs outside the land slot, once per batch of lands, over the affected tests on the new main tip; docs and marketing lands never trigger it

**D3**

> A red result names the landed commit and plan or branch and is raised to the supervisor with that owner; a failed GitHub CI run on main is raised the same way

**D4**

> No auto-revert (owner default A, revisit when attribution is measured)

**D5**

> Owned by the coding domain; the verifier belongs in the coding pack

## Hand-off

**Outcome (the item as written)**

> Trunk red is detected and owned: a trunk verifier runs after code lands, and a red GitHub CI run on main is raised instead of staying silent
> 
> 
> # Why
> 
> Owner decision 2026-12-15: tests leave the land door first (speed), and trunk detection follows as named work so it is not forgotten. Today nobody detects trunk red systematically: every GitHub CI run on main from 2026-12-14 17:28Z through 2026-12-15 04:43Z failed (more than 12 hours) and no component reads CI results (supervisor and watcher do not); the Windows build break was found by chance. Once the land door stops running tests under its slot, two individually green branches can make main red with no gate to catch it.
> 
> # Done when
> 
> After a land that touches code, a verifier outside the land slot runs the affected tests on the new main tip (once per batch of lands), names the landed commit and plan or branch that turned it red, and raises it to the supervisor with that owner; a failed GitHub CI run on main is raised the same way; no auto-revert (owner default A, revisit when attribution is measured).
> 
> # Notes
> 
> Follow-up of plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md (approach A: tests leave the land slot, overlap check under the slot). Owned by the coding domain; docs and marketing lands never trigger it.

**Verify command**

> fgos coding verify --base main

**Evidence**

> plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md:110 - owner decisions 2026-12-15 record p-ch3ylgdvwj as the follow-up: check trunk after each code land, attribute red to the landed commit and plan, raise red CI on main; line 211 places the verifier in the coding pack
> apps/fgos/src/wiring/land.rs:6 - land is a trunk transaction only and runs no command
> apps/fgos/src/wiring/land.rs:363 - the land answer carries mainSha and landedPaths
> apps/fgos/src/wiring/land.rs:636 - the land attempt record holds outcome, branch and plan ref, not the landed commit
> apps/fgos/src/wiring/land.rs:579 - land_plan() maps a land's branch or paths to the plan it serves
> domains/coding/pack.yaml - `fgos coding test run --base <ref>` runs the tests a change can reach
> domains/coding/rust/src/verify.rs:9 - verify evidence is kept per tree under .fgos/runtime/coding/verify/
> packages/supervision/rust/src/queue.rs:37 - callers may raise only coordination-handoff, coordination-chore and coordination-help
> packages/supervision/rust/src/watcher.rs:603 - the watcher tick fetches trunk and runs configured detection definitions, a possible trigger seam
> apps/fgos/src/wiring/scheduler.rs:195 - the scheduler starts configured job argv detached, outside any land
> .github/workflows/ci.yml:5 - CI runs on push to main with plans/** ignored; a grep for gh calls in apps/fgos/src, the supervision crate and the git crate found no CI result reader

Source: p-ch3ylgdvwj

discussion: settled
