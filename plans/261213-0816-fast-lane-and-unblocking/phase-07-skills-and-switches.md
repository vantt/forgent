# Phase 7: Skills, switches and changelog

Waits on owner questions 1 and 3 for the fast-lane text and the switches, and on question 2 for the default text.
Serves acceptance criterion 14 and turns on what criteria 11-13 built. Starts after phases 1-5 have landed (the
config keys must exist before `.fgos/config.yaml` sets them).

## Inputs

- `plan.md`; the landed phases 1-5 (verb names, refusal codes, event kinds, switches).
- Sources (never the generated copies): `core/skills/fgos-lead/SKILL.md`, `core/skills/fgos-secretary/SKILL.md`,
  `core/skills/fgos-supervisor/SKILL.md`; the tests that read them: `test/skills/fgos-supervisor-idle-lead.test.mjs`,
  `test/skills/fgos-mirror.test.mjs`.
- `changelog.d/README.md`.

## Files this phase may write

`core/skills/fgos-lead/SKILL.md`, `core/skills/fgos-secretary/SKILL.md`, `core/skills/fgos-supervisor/SKILL.md`,
`.fgos/config.yaml`, `changelog.d/261213-0816-fast-lane-and-unblocking.md`. The copies under `plugins/fgOS/skills/`,
`.agents/skills/` and `.claude/skills/` are regenerated (by `npm run build:skills` in the phase worktree, else at land).

## Steps

1. `fgos-lead`: a new section "Fast lane (`lane: fast`)": read the row (`fgos backlog show <id>`) and the generated
   phase file; widen once with `fgos supervisor widen <dir> --phase 1 --path <p>... --criterion 1`; one unit; one
   review; at most one fix unit for blocking findings; the closing gate is `fgos land <branch> --test <path>` (no
   `fgos release check`); set the plan `done` (the land closes the row). Escalate when the widen answers
   `fast-lane-not-small`, the change needs an owner question, a new contract or component, or a blocking finding remains
   after the fix unit: set the plan `withdrawn` with `fgos land --paths`, raise
   `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "fast-lane-escalated <row>: <rule>; worktree <path>"`,
   keep the worktree. Add the `fast-lane-not-small` row to the Land refusals table. Do not touch Per wave step 3 (the
   `request result` polling paragraph is sibling `land-and-run-fail-early-visible`'s).
2. `fgos-lead`, two rules: a question you asked that is `defaulted` means go on with its stated default and say
   "provisional on <q-id> default" in the phase report; a later different answer becomes a fix unit. Read
   `selfWidened` in a run result and treat a path of another phase of the same wave as a land-conflict risk.
3. `fgos-secretary`: a request that yields one row naming one behaviour, with no new verb, contract, config key, grant,
   law or owner decision pending, goes to `fgos supervisor fast-lane <row>` instead of a shaper or planner; the door and
   the lead judge smallness mechanically, so a refusal is routine, not an error.
4. `fgos-supervisor`: `fast-lane-escalated` routes the row to the full path (planner input) and names the kept
   worktree; `lead-turn-ended` reads the lead (`fgos session read`) and types the same wait check as for `session-idle`
   or restarts it; `question-defaulted` resumes the asker as for `question-answered`. Keep the sections the idle-lead
   test reads byte-compatible.
5. `.fgos/config.yaml`: `runner.confinement.regenerateChain: true` and `runner.confinement.planFootprintWrites: true`,
   each with an `@fgos:why` naming owner question 3 (fill the answered q- id).
6. Changelog fragment: `- Added:` lines for the fast lane, question defaults, worker regenerate and footprint writes,
   the turn-end event; `- Changed:` for the idle limit.
7. `npm run build:skills` in the phase worktree (where it works after phase 4); commit.

## Verify

`node --test test/skills/fgos-supervisor-idle-lead.test.mjs test/skills/fgos-mirror.test.mjs
test/config/committed-config-render.test.mjs` pass; after `npm run build:skills`, `git status --porcelain` is empty.
Land with `fgos land <branch> --test test/skills/fgos-supervisor-idle-lead.test.mjs --test test/skills/fgos-mirror.test.mjs`.

## Rollback

Revert the land commit. The switches alone revert by setting them `false`.
