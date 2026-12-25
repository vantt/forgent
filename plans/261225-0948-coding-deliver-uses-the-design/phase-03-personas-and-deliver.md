# Phase 3: personas and the deliver workflow

Capability: code:implement.

**Read:** `plans/reports/draft-261225-0850-lead-skills-and-personas.md` (persona table and the two definitions),
`domains/coding/workflows/deliver.yaml`.

## Steps
1. Add `core/agents/investigator.yaml` and `core/agents/red-team.yaml` from the draft.
2. In `deliver.yaml` give each dispatching activity `unit.persona`: check-plan and review-item code-reviewer,
   implement-item and scoped-subtask fullstack-developer, fix-verify-red debugger, scout and resolve researcher.
3. Writing activities get `unit.verify: fgos coding test run`.
4. Add the activity `red-team-slice` (operation review-item, pattern solo, persona red-team, proof review-verdict),
   routed for a high or critical slice.
5. `fgos workflow compile`; a loosening refusal stops the phase and goes to the lead.

**Verify:** `fgos workflow compile --check` and `node --test test/setup/packaged-definitions.test.mjs`.

**Rollback:** revert the phase branch.
