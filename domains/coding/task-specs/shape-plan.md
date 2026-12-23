# task-spec: shape-plan

domain: coding | stage: planning | role: implementer | requires-skill: fgos-coding-planning

## Input
- The settled discussion (its decisions table is the only source of truth this task may assume), or the bound backlog
  row or shaping report it names.
- The lane `fgos-routing`'s Mode-gate step already decided (tiny/small/standard/high-risk/spike), if any.

## Output
- `plans/<dir>/plan.md` and its phase files per `core/skills/_shared/plan-contract.md`, with the literal token
  `Mode: <lane>` (later readers look for this exact string, so it is never renamed to `Lane:`): approach, risk map,
  concrete cases worth proving, and phases each with one canonical capability, its files, its decisions and its verify.

- A discussion that carries a cause report (a bug's) gives the plan one acceptance criterion made of its reproduction:
  the failure shows before the fix and is gone after it.

## Gates
- None owned here. A normal plan becomes `ready` only on the owner's `Approve`.

## Verify-template
- Each phase's verify command is real and runnable, never a placeholder.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A named library/pattern/precedent the session cannot resolve from context | consult (sync) | researcher | consult | finding |
| No trigger matches | — write the plan, hand it to a fresh reader — | | | |

A gap the discussion left open goes back to the discussion: the repair of `fgos-shaping` decides whether the owner is
asked (`fgos questions ask`). This task has no `advise` call of its own.
