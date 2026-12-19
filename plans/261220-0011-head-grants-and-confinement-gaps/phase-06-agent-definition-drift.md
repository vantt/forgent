# Phase 06: Agent definitions match their generator

Row: p-bazzipipk5. Capability: `code:implement`.

## Inputs

- `scripts/project-agents.mjs` (`projectAll`; refuses `.claude/agents/*.md` it did not generate).
- `test/scripts/project-agents.test.mjs`.
- `.claude/agents/council-*.md`, `.claude/agents/fgos-placeholder.md`.

## Footprint

`scripts/project-agents.mjs`, `test/scripts/project-agents.test.mjs`, `.claude/agents/**`.

## Steps

1. Decided here (capability-routing-rules, never pin a model): the generator writes no `model:` line; the seat's
   model is Seat Binding's answer.
2. Add a check in the owning test: for every agent file the generator owns, the committed bytes equal the generator's
   output; files it does not own are skipped, not refused, by the check.
3. Regenerate the owned files if they drifted since 2026-11-17.

## Verify

`npm test -- test/scripts/project-agents.test.mjs` passes; it fails when one owned file is edited by hand (try it
once, then restore). `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.
