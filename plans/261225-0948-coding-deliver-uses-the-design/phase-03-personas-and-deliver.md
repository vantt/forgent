# Phase 3: personas and the deliver workflow

Capability: code:implement.

**Read:** `plans/reports/draft-261225-0850-lead-skills-and-personas.md` (persona table and the two definitions),
`domains/coding/workflows/deliver.yaml`.

## Steps
1. Add `core/agents/investigator.yaml` and `core/agents/red-team.yaml` from the draft.
2. In `deliver.yaml` give each dispatching activity `unit.persona`: check-plan and review-item code-reviewer,
   implement-item and scoped-subtask fullstack-developer, fix-verify-red debugger, scout and resolve researcher.
3. In `investigate.yaml` and `shape.yaml` give investigate-cause `unit.persona: investigator`.
4. `npm run fgos:dev -- workflow compile` (the installed release lacks the new check); a loosening refusal stops the phase and goes to the lead.

**Verify:** `npm run fgos:dev -- workflow compile --check` and `node --test test/setup/packaged-definitions.test.mjs`.

**Rollback:** revert the phase branch.
