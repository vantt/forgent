# Phase 5: Skills own their facts

Decision D10 (owner, 2026-12-22, q-lq3qxp5gkp, option C) governs this phase: the session that dispatches discover writes effort and risk with `fgos backlog set`, exploring writes them in its own session, neither asks the decision model, and no grant changes. It replaces D9, and D5 for effort and risk. Full text: `reports/decision-d10-dispatcher-writes.md`.

Give each stage skill its duty for value facts, citing the shared fragment (decisions D1, D2, D3).

## Inputs

- `core/skills/_shared/value-facts.md` (phase 4) and the `value` block of `fgos backlog add` (phase 2).
- `core/skills/fgos-clarifying/SKILL.md` (hard rule "verdict-only", steps 3 and 4), `core/task-specs/fgos-clarifying.md`, `core/skills/fgos-secretary/SKILL.md` (procedure steps 1 and 2).
- `domains/coding/skills/fgos-coding-discovering/SKILL.md` (steps 2 to 5, red flags), `domains/coding/task-specs/judge-ambiguity.md`.
- `domains/coding/skills/fgos-coding-exploring/SKILL.md` (hard rule "do not decide how big or risky").

## Files this phase may write

`core/skills/fgos-clarifying/SKILL.md`, `core/skills/fgos-secretary/SKILL.md`, `core/task-specs/fgos-clarifying.md`, `domains/coding/skills/fgos-coding-discovering/SKILL.md`, `domains/coding/skills/fgos-coding-exploring/SKILL.md`, `domains/coding/task-specs/judge-ambiguity.md`, `test/skills/fgos-clarifying.test.mjs`, and the regenerated copies under `.agents/skills/`, `.claude/skills/` and `plugins/fgOS/skills/` (output of `npm run build:skills`, never hand-edited, including the copy of the new fragment)

## Steps

1. Clarifying: on a clear intent, after the rewrite, also ask the model for mission and tier in the same `fgos choose` call as domain and intent, confirm by judgment, and open the row with one `fgos backlog add` carrying the `value` block; on an unclear intent ask the person and open nothing. Replace the hard rule "never calls any `fgos` verb" by the narrower truth: no row is opened and no verb is called until the intent is clear. Cite the fragment; do not copy it.
2. Secretary: steps 1 and 2 become one call of `fgos-clarifying`, which returns the row id; keep the near-duplicate and `lock-busy` handling where they are, since they concern the add.
3. Discover: always runs; it decides how much of steps 2 and 3 it needs, but always runs the standing footprint question through `fgos-researching` and ends on a clear verdict with effort and risk and their evidence by the fragment's rules (none on an unclear one): returned in the result when it runs as a dispatched worker, written with `fgos backlog set` when it runs in a session that can write. State the dispatcher's duty in the task spec's output and collaboration table, where every dispatcher reads it, and in each skill that dispatches or loads discover: search for all callers (`rg -l "judge-ambiguity|fgos-coding-discovering|fgos-coding-exploring" core domains`), `fgos-lead` and `fgos-routing` included (reports/phase-01-review-dispositions.md). Change the line of the skill about "no new research round" (about line 116) and the red flag that forbids judging without research to say that the footprint question is what supplies the evidence. Update its task spec's output and collaboration table.
3b. Permissions: none. `packages/session-host/contracts/head-permissions.v1.json` is not changed in this phase (D10 drops the grant of q-oiodg6j3qv).
4. Exploring: at its end, on every path (shaper, planner re-entry, shaping handoff, routing), apply the shared evaluation and write a changed effort or risk with `fgos backlog set`, without `fgos choose`; replace "do not decide how big or risky" by "do not shape, split or research implementation; refreshing the size and risk labels is the shared evaluation's job".
5. Rebuild the generated skill copies with the repository's skill build (`npm run build:skills`) and keep the generated files out of hand edits.
6. Search for any remaining text that tells the secretary to carry a verdict (`rg -n "verdict" core/skills/fgos-secretary`) and remove it.

## Verify

`npm run build:skills` leaves no diff beyond the regenerated copies; `node --test test/skills/fgos-clarifying.test.mjs` passes (keep the sentences it pins); `fgos coding test run --base <branch point>` green; `rg -n "value-facts-mapping" core domains` finds only the fragment.

## Rollback

`git revert` of the phase commit and rebuild the generated copies.
