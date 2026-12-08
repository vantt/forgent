# Planner report: confinement live after-table

Plan: `plans/261208-1813-confinement-live-after-rc/` (`plan.md` plus 4 phase files), status `draft`, no other file touched.

## Outcome
One plan answers both near-duplicate rows (`p-dtvtgigpcf`, `p-mle4cta4rt`, both in `source:`). On an activated rc containing `180703e57d`, it proves live: probe in confined supervisor and secretary, cargo and npm smoke per head (`targets/head-<role>`), friction, mail, `questions answer`, and the two-peer spike on a temporary `CLAUDE_CONFIG_DIR` and `XDG_RUNTIME_DIR`; it fills the after table in `integration.md`.

## Phases
1. Gate: rc activated and ancestry of `180703e57d` (parked; lifts: lead:SUPERVISOR). Wave 1.
2. Live rows in the confined supervisor. Wave 2.
3. Live rows in the confined secretary (parallel with 2, disjoint footprint). Wave 2.
4. Two-peer spike, after table, row close. Wave 3.

## Check
`node scripts/plan-contract-check.mjs --plan plans/261208-1813-confinement-live-after-rc` printed `ok 261208-1813-confinement-live-after-rc` (no errors, no overlap warnings shown).

## Findings and honest limits
- Wait condition (an rc with the commit is activated) is not a plan, so `blockedBy` is `[]`; it is stated in the plan body and enforced by the parked phase 1. Nearest rc is rc1 of the speed-stability umbrella (not yet built). Installed release is `v0.2.0-rc.15`; `activation.json` carries no source sha, so containment is proven from the rc tip the supervisor names.
- Activating the rc (`fgos release activate`) is denied to every head persona; it stays lead:SUPERVISOR's manual route. The plan records this as the step that keeps it from `ready`.
- `fgos can-i` failed here ("operation 'can-i.decide' not found in catalog"), so personas were read from `packages/session-host/contracts/head-permissions.v1.json`. `fgos worktree targets` and `fgos session stop` have no supervisor row (unmatched argv is `ask`); the plan tells the head to confirm with `can-i`, else raise coordination-help.
- Supervisor is denied `questions answer` (inherits head deny); only the secretary runs it, and the supervisor's refusal is recorded as expected.
- Cold cargo build can take about 46 GB; the plan limits the smoke to one narrow test and checks free disk.
- Closing the two backlog rows in the last land relies on the umbrella's close-land fix (phase 7 there, done).

## Unresolved questions
- Does any persona hold `fgos session stop` and `fgos worktree targets` for the supervisor? Unconfirmed until `can-i` runs in a head.
