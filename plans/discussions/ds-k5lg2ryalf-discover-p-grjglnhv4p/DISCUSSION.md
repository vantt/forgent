---
id: ds-k5lg2ryalf
title: "Discovery: Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class"
status: open
source:
  - p-grjglnhv4p
created: 2026-12-24
case: wf-run-1798101415079-5fbc934c
---

# Discovery: Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Existing cover is partial and is not a gate. The plan check's rules read no phase verify command, the validating skill is told not to re-design it, and a writing slice only has to carry a verify string. Failing-test-first is written practice for the implementer, and a bug-reproduction criterion is shown before and after. No code found by name search runs a verify on the base.

**Open: the missing point**

> What must be shown red, when, and for which phases. At `ready` the phase's tests are not written yet, so a base run is either red only because the target is missing or selects nothing; a move or refactor has no failing test by the repository's own practice. So the row's 'cannot go ready, or a phase cannot start' needs a choice. (A, recommended) The check sits at slice or phase start in the run harness, not at ready admission: the new or extended test is run on the base code and must fail for the named reason, and behaviour-preserving, docs-only and similar phases declare an exemption; cost: a new harness step and a way to run new tests against old code. (B) The check sits at `ready` and requires every verify command to exit non-zero on the base; cost: cheap, but a missing target passes it, so it does not catch a vacuous pass, and move phases are refused. (C) No gate: the owner records that failing-test-first practice and the bug-reproduction criterion are enough and closes the row; cost: nothing mechanical enforces it.

**Evidence**

> domains/coding/rust/src/plan/rules.rs:582 - a search of this file for 'verify' and 'base' found the verify.regenerate read and the plan's base-sha rules, and no rule that reads or runs a phase's verify command
> core/skills/_shared/plan-contract.md:199-204 - a phase file states a verify command and pass condition (its own tests plus the affected-test command); nothing asks for it to be red first
> domains/coding/skills/fgos-coding-validating/SKILL.md:22-23 - the validator does not plan or re-design the implementation's verify
> packages/workflow/rust/src/propose/mod.rs:1299-1300 - a writing slice is refused only when it has no verify string (slice-verify-missing)
> domains/coding/skills/fgos-coding-implement/references/implement-and-collaboration.md:41-43 - failing test first: see it fail before the change; prose practice for the implementer
> domains/coding/skills/fgos-coding-implement/references/implement-and-collaboration.md:45-47 - a move or refactor that changes no behaviour has no failing test
> domains/coding/task-specs/implement-item.md:18-19 - an acceptance criterion that reproduces a failure is run before and after
> domains/coding/skills/fgos-coding-implement/SKILL.md:117-118 - a missing target or a run of 0 tests is to be treated as red, so a bare non-zero exit on the base proves little
> plans/discussions/ds-5i3t6na4ym-gate-question-quality-and-routing/DISCUSSION.md:721 - Q19 records the red-check as work to do, before `executing`
> plans/discussions/ds-5i3t6na4ym-gate-question-quality-and-routing/DISCUSSION.md:761-763 - the origin case is a verify that exited 0 although its check had failed, proven in both directions before use
> apps/fgos/src/wiring/backlog_host.rs:272 - the one door that asks a pack's plan check already exists, if the choice is a check at `ready`

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Verify must run and be red before a plan reaches executing, and verify-miss stays the top friction class
> 
> 
> # Why
> 
> Left open by discussion ds-5i3t6na4ym (round 11, Q19, reconciled 2026-12-18). The friction class verify-miss still counts 31 records on 27 refs since 2026-08-04 (fgos friction rank). fgos coding test run --base already selects the affected tests from the diff, but nothing found on main checks that a plan's verify command runs and fails before the code is written, which is the check the discussion named (a verify that has never been red is not a verify; a vacuous pass is the failure it caught in round 8).
> 
> # Done when
> 
> A plan cannot go ready, or a phase cannot start, while its verify command has not been shown to run and to fail on the base; or the owner records that the existing plan-lint and validator already cover this and the row closes with that evidence. The verify-miss count is read again after the check has run for a week.
> 
> # Notes
> 
> Check first whether plan-lint, the validating skill or the plan contract already carry this; the discussion predates them. Near plan-contract rows p-swtkbr2abm and p-kf4qq3kn5x: the ready admission check may be the one place for it, so read their plans before designing a second door.

**Open point**

> What must be shown red, when, and for which phases. At `ready` the phase's tests are not written yet, so a base run is either red only because the target is missing or selects nothing; a move or refactor has no failing test by the repository's own practice. So the row's 'cannot go ready, or a phase cannot start' needs a choice. (A, recommended) The check sits at slice or phase start in the run harness, not at ready admission: the new or extended test is run on the base code and must fail for the named reason, and behaviour-preserving, docs-only and similar phases declare an exemption; cost: a new harness step and a way to run new tests against old code. (B) The check sits at `ready` and requires every verify command to exit non-zero on the base; cost: cheap, but a missing target passes it, so it does not catch a vacuous pass, and move phases are refused. (C) No gate: the owner records that failing-test-first practice and the bug-reproduction criterion are enough and closes the row; cost: nothing mechanical enforces it.

Source: p-grjglnhv4p
