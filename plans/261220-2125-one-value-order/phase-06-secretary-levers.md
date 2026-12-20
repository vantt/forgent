# Phase 06: Secretary maps owner words onto levers

Capability: `docs:write`. Criterion 11. Decision: VO-D11 (seven existing levers; no push-up field; the secretary maps
the owner's plain words by intent, asks one question if unclear, and says which lever it used).

## Inputs

- `DISCUSSION.md` §6 table "Ý người nói | Gạt" and §3 point 21 (feedback loop: many out-of-goal orders mean the goal set
  is short; many tier corrections mean the judge rubric is wrong).
- `core/skills/fgos-secretary/SKILL.md` (source); generated copies under `.agents/skills/` and `plugins/fgOS/skills/`.

## Footprint

`core/skills/fgos-secretary/SKILL.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`.

## Steps

1. Add a short section to the secretary skill: when the owner asks to move work up, map the words to exactly one lever
   by intent, using the table (do now before everything: P0, one at a time; important for goal Y: attach to goal Y or
   change goal rank; the system judged wrong: correct the mission, tier or effort fact with `--evidence`; do this next:
   set `ceiling` and take it through fast lane or claim, recording the deviation with why "owner order"; sooner, not
   urgent, no goal fits: propose a goal, and correct tier if the owner declines). Ask one question only when the intent
   is unclear; report the lever used in one line.
2. Add the two feedback signals as things the secretary reports, not acts on.
3. `npm run build:skills`.

## Verify

`npm run build:skills` exits clean and `git diff --stat` shows only the skill source and its generated copies; the
section contains all five rows of the table.

## Rollback

Revert the phase commit.
