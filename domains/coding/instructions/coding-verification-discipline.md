---
id: coding-verification-discipline
kind: procedure
owner: coding
scope: domain
mode: append
specificity: 30
title: Coding Verification Discipline
description: Verification discipline for coding-domain agents — targeted proof per unit, full suite only at declared gates
lifecycle: live
valid_from: 2026-09-15
when:
  domain:
    - coding
---

# Coding Verification Discipline

A coding worker runs the verification its unit declares (a Work item's `verify`, a cell's phase `## Verification`) and reports the real outcome. A unit's default `verify` is its own tests plus the project's affected-test command (`fgos coding test run`, which reads the project's `verify.tests`). The full test suite belongs to declared gates — release, a declared full-suite gate phase — never to a unit's verify/reverify or to any implement or fix round. A reviewer or red-team who believes the declared verification is insufficient reports a coverage finding as an advisory; it never expands its own run. The Lead holds sole escalation authority: an accepted finding upgrades the proof requirement for the current cell only (`Proof: escalated-to-full`), or the Lead provides an evidence-backed rejection.

When the unit's diff touches a coverage root of a project with a component authority model, also run `fgos coding authority check --diff <base>` in the unit's worktree before claiming done (`<base>` is the commit the unit's branch started from). A refused edge is fixed, or gets an `exceptions` line with a `reason` and the backlog row that removes it. Where the project answers `authority: inactive`, skip the check and say so in the return note.

**Compile loop: check while editing, test once when done.** While editing, climb this ladder from cheap to costly, and enter each rung only after the one above is green: check after each edit, lint once before handing over, run the behaviour's own tests in the unit that owns the behaviour, then the affected set (`fgos coding test run --base <branch point>`) and, before a land, the one command `fgos coding verify`; both go through the machine-wide build queue. Its checks come from the project's `verify.checks` and `verify.moments` or the coding pack's defaults, never from a list copied into a plan or skill; it checks one moment (`after-unit`, `after-phase`, `before-land`, the default, whose old name is `land`, or `before-release`), and a red the branch point does not have with the same failing tests is the branch author's to fix; language-specific commands live in language units. To run working-tree code use `npm run fgos:dev -- <verb>`.
