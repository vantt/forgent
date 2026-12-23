---
framework: diataxis
mode: how-to
---
# How to write a task-spec

Task-specs live at `domains/<domain>/task-specs/<id>.md` for a
domain-specific spec, or `core/task-specs/<id>.md` for a domain-agnostic
one (D7/D27). They are the
**contract** half of D6's task/skill split (tsk-2t9c) — what a piece of
work is, not how to do it. A-lite (D6): read-first material a soul reads
via `refs`, not yet enforced by the engine.

## Litmus test: where does a sentence belong?

Ask of each sentence about how work is done, from the top, and stop at the first
yes.

| Is the sentence about | Its home |
|---|---|
| 1. a boundary that must never be wrong: permission, an irreversible act, deterministic correctness, data safety? | code |
| 2. something true for many kinds of work? | general rule |
| 3. the flow of the work: order, steps, loops, branches? | workflow |
| 4. what one task must produce and the standard it meets (input, output, gates, verify), whoever does it? | task-spec |
| 5. how to do it well: method, experience, knowledge, judgment, so it changes if you swap who does the work? | skill |
| 6. voice and attitude? | persona |

- A sentence in the wrong place is deleted and replaced by a pointer to its home.
- There is no ranking between files. Of two sentences in the same place, the
  later decision wins.
- A fact about this repo, brand or project is not a rule about how work is done:
  it lives in **context** (`refs`/`docs/`), cited from the spec, never copied
  into it.

## Required sections

1. `## Input` — what this task assumes already exists.
2. `## Output` — what "done" produces, concretely.
3. `## Gates` — any checkpoint this task's own output must pass, and
   whether it is hard (D5: side effect crosses the item/worktree
   boundary) or soft (re-crossable, reason recorded).
4. `## Verify-template` — the shape of proof this task's output must
   carry, or `N/A` when the task produces no code artifact.
5. `## Collaboration` (D9, mandatory) — a trigger-prose table: *when* to
   call, *which* reason (`advise`/`assist`/`review`/`consult`), *to which*
   position, *what the returning ball carries*. This is what lets a soul
   know when to hand off instead of guessing — never invent a trigger
   that has no real precedent; migrate it from wherever the behavior
   already lives (a skill's own prose, an existing filter/rule).

## Position header

Every spec names, right under the title, one line of `|`-separated fields: the
domain; either `stage:` (a task a workflow stage owns) or `role:` and `reason:`
(a task reached by a call); and `requires-skill:`. A spec may also carry
`authority: <name>` when only some agent-types/roles may exercise it (e.g.
`hard-gate` for `approve-merge`).

## Registering a new one

1. Write the file at `domains/<domain>/task-specs/<id>.md` (or
   `core/task-specs/<id>.md` for a domain-agnostic spec).
2. Name it from the workflow that uses it: an operation's `taskSpec` in
   `domains/<domain>/workflows/`.
3. Run `npm test`: `test/setup/packaged-definitions.test.mjs` confirms every
   operation's task-spec resolves to a real file and every packaged task-spec
   names agents and skills that exist. In a project, `fgos doctor`'s
   `agent-claims-resolve` judges the task-specs that project supplies.

## What NOT to do

- Don't copy prose from the skill that executes it — migrate, don't
  duplicate; a spec and its skill drifting apart is worse than neither
  existing.
- Don't invent a policy nobody has agreed to just to fill a section —
  stop and raise it instead (same discipline `fgos-coding-planning`
  applies to its own plan.md).
- Don't build engine enforcement (schema validation, verify-template
  matching) speculatively — climb that ladder only on its own real
  symptom (see `docs/history/fgos-marketing-domain-foundation/plan.md`'s
  own Assumptions section for the concrete signals).
