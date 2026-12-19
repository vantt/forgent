# Phase 2: Moot drain spares a close-acceptance question

Row: p-pklgqkqglz. Capability: `code:implement` (skill text only).

## Inputs

- `plans/backlog/p-pklgqkqglz-*.md`: its Done when. "A test or the skill text names that case" is accepted.
- `core/skills/fgos-supervisor/SKILL.md`, step 2 (the drain) and the paragraph on asking the owner.
- `core/skills/fgos-lead/SKILL.md`: where the lead closes a plan and handles a `[core]` criterion it cannot meet.
- Example question: `fgos questions show q-xi7sw4babg --json`. It asked the owner to accept plan 261208-1033's close
  with core criterion 2 unmet. It was asked with stage `running` and was only meaningful after the plan was done.
- `packages/questions/contracts/questions-input.v1.json`: `stage` is free text (1 to 60 characters), so `close`
  needs no contract change.

## Files it may write

- `core/skills/fgos-supervisor/SKILL.md`
- `core/skills/fgos-lead/SKILL.md`
- Generated, rebuilt with `npm run build:skills`, never hand-edited: `.agents/skills/fgos-supervisor/SKILL.md`,
  `.agents/skills/fgos-lead/SKILL.md`, `plugins/fgOS/skills/fgos-supervisor/SKILL.md`,
  `plugins/fgOS/skills/fgos-lead/SKILL.md`
- `changelog.d/261219-2357-moot-drain-spares-close-acceptance.md`

## Steps

1. In `core/skills/fgos-supervisor/SKILL.md` step 2, add the exception to the sentence "Nothing else is cancelled by
   this step": a question whose `stage` is `close` stays open whatever the plan's status, because it asks the owner
   to accept a close and only makes sense once the plan is `done`.
2. In the same skill, where the supervisor asks the owner (and in `core/skills/fgos-lead/SKILL.md`, where a lead
   meets a `[core]` criterion it cannot meet at close), say that a question asking the owner to accept a done close
   is asked with `stage: close`. Grow the existing sentences; add no new section.
3. Run `npm run build:skills` and confirm only the four render files listed above change.
4. Write `changelog.d/261219-2357-moot-drain-spares-close-acceptance.md` with one `- Fixed:` bullet.

## Verify

- `rg -n "stage: close|stage \`close\`" core/skills/fgos-supervisor/SKILL.md core/skills/fgos-lead/SKILL.md` shows the
  drain exception and the ask rule.
- `npm run build:skills` followed by `git status --porcelain` shows no further change.
- `fgos coding test run --base <branch point>` is green (it covers any skill-render drift check).
- Pass condition: acceptance criterion 4 of `plan.md` holds.

## Rollback

Revert this phase's commit on the plan branch, then run `npm run build:skills`.
