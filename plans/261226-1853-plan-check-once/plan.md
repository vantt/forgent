---
contract: plan-v1
title: "A plan is checked once, not once per workflow case"
status: draft
base: 5a63981c05c3937523ffbac8f7ba95944392a3b4
---

# A plan is checked once, not once per workflow case

## Outcome

The plan check runs when the lead receives a plan. Later cases of that plan take it over; a new check is asked for only
when the plan's authored content changes or main changes a file the plan names (owner, 2026-12-25/26).

## What was reused

`inherits` on `case.opened` (RUL-WF-31) and its projection, the pinned subject of a milestone (RUL-WF-44), the
work-item door's phase table and frontmatter keys. New: activity key `scope: plan`, `plan` on `case.opened`, and the
plan-content digest (RUL-WF-46).

## Acceptance criteria

1. [core] A second case of an unchanged plan, opened with `--plan`, starts with `plan-validated` achieved.
2. [core] A change of the plan's content, or of a named file on main, leaves it unreached; the door's status writes do
   not count as a change.
3. [core] A confined lead's `workflow start` is always given its own plan.

## Left open

RUL-WF-44's `plan.md` pin of a `gate-verdict` or `plan-check` without `scope: plan` builds `plans/plans/<name>/plan.md`
from a Unit record that names `plans/<name>`, so it never pins, and the medium-risk rows of RUL-WF-43 are never asked
for. Fixing it newly refuses validations, so it is its own item.
