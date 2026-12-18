# Phase 2: The lead records when a phase starts

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: Fact 4 and acceptance criterion 6.
- `core/skills/fgos-lead/SKILL.md`, step 6 (around line 120), and the parking lines near line 23.
- `packages/supervision/contracts/plan-vocabulary.v1.json`: `phaseStatuses` admits `running`.

## Footprint

`core/skills/fgos-lead/SKILL.md`, `.agents/skills/fgos-lead/**`, `plugins/fgOS/skills/fgos-lead/**`.

## Steps

1. In step 6 of `core/skills/fgos-lead/SKILL.md`, add before the `done` sentence: when a phase's work starts (inline in
   the lead's session, or as a unit), record `fgos backlog set plan:<dir>#phase-<id> --status running`. Its `done` is
   then the phase's end, and the pair is how phase time is read (`phase-time`). Add a phase lifted from `parked` back
   to `ready` that starts again: it records `running` again. Keep the step's other text as is.
2. Run `npm run build:skills` to regenerate `.agents/skills/fgos-lead/SKILL.md` and
   `plugins/fgOS/skills/fgos-lead/SKILL.md`, then run it again and check that the second run leaves no diff.

## Verify

```bash
npm run build:skills && git diff --exit-code -- .agents/skills/fgos-lead plugins/fgOS/skills/fgos-lead
rg -n 'status running' core/skills/fgos-lead/SKILL.md .agents/skills/fgos-lead/SKILL.md plugins/fgOS/skills/fgos-lead/SKILL.md
fgos coding test run --base <branch point>
```

Pass: the second build leaves no diff; the `rg` finds the new line in all three files; the affected tests are green.

## Rollback

Revert the phase's commit on the plan branch and run `npm run build:skills` again.
