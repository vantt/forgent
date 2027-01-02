# Phase 9: Skills, persona and rules say how

Capability: `code:implement`. Decisions: D1 to D6, D9 to D11, D18. Criterion: 9.

## Inputs
- §6.1, §6.2, §3 point 10. `core/skills/fgos-shaping/**`, `fgos-coding-shaping`, `fgos-coding-planning`, `core/agents/shaper.yaml`,
  `core/skills/fgos-secretary/**`, `core/skills/fgos-clarifying/**`, `core/instructions/work-item-door.md`. The write door: `core/skills/_shared/doc-writer-door.md`.

## Files
As the phase table. Only what phases 2 to 6 made true is written.

## Steps
1. `fgos-shaping/references/split.md`, new, opened from one line of the skill: who decides (D1); two levels (files in the directory, or a new
   discussion); the five steps of §6.1 with their exact commands, `--status open` for each new
   discussion right after the land (phase 6, step 7); what stays behind (D2, D3: id and new place, one log line, the commit
   before the split); shared content in one place (D4); never when a plan is running (D5); what to do when it stops halfway.
2. `fgos-shaping`: the directory is the discussion's and `DISCUSSION.md` its main file; correct the lines that forbid more files. The decision table and
   the log are append-only with this one exception (D6). Making a discussion from a row: mint, directory, `source`. What save answers when
   behind or in conflict, and that the shaper solves it. Pre-filling is optional and never settles anything (D11).
3. `fgos-coding-shaping`: the split-list pointer goes to the new reference. Correct the same pointer in the knowledge document under
   `docs/knowledge/how-to-hold-an-open-ended-design-brainstorm-with-fgos-coding/`.
4. `fgos-coding-planning`: a settled discussion that is too large. Settled parts get a row and a plan each, written by the same planner in one
   turn, all pointing at the old discussion; a part that still needs talk becomes a new discussion. Only with the owner's yes.
5. Persona `shaper`: may make and split discussions; the split needs the owner.
6. Secretary and clarifying: hear the owner's intent, write it with `backlog set --intent`, open the shaper on the row. An agent never
   writes an intent the owner did not say. No intent is written while a fresh machine still runs a release without it: its keeper would
   discover the item. `work-item-door.md`: one line for the flag.
7. `npm run build:skills` and `verify.regenerate.run`; never edit a generated copy.

## Verify
`npm run build:skills` twice, the second changes nothing; `node --test test/skills/`; `git grep -n split-list -- core domains docs/knowledge` finds nothing; `fgos coding test run
--base shaper-self-serve-and-intent-router/plan`. A fresh reader splits a sample discussion on paper from the skill alone and lists every
command; each one exists and is allowed (`fgos can-i`).

## Rollback
Revert and rebuild.
