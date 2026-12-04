# Phase 1: Agent hooks run from any cwd and none bypasses the guard

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Rows: `p-ato5756utm`, `p-c7e90b52`.

## Inputs

- `plan.md` Outcome 1, criterion 1.
- `packages/distribution/rust/src/agent_hooks.rs`: guarded Claude rows near 345; bare `shim_command` Codex and agy rows
  near 712, 719, 762, 771; the OMP/Pi extension body near 1219-1268 and 1376-1388 (builds the shim from the session
  cwd and blocks only on exit 2, so a missing shim skips the guard silently).
- `packages/component-authority/model/doors/agent-hook-table.yaml`.
- The rows' files under `plans/backlog/` (p-ato5756utm cites the deleted `src/setup/agent-hooks.mjs`; the fix site is
  `agent_hooks.rs`).

## Files it may write

`packages/distribution/rust/src/agent_hooks.rs`, `packages/component-authority/model/doors/agent-hook-table.yaml`, and
its report under `plans/261204-0915-tier-9-surface/reports/`.

## Steps

1. Build the Codex and agy rows through the same guarded builder the Claude rows use. Test: every row of every agent
   carries the guard.
2. Write the OMP and Pi extension with the absolute shim path, and make a missing or failing shim fail the hook
   (not only exit 2). Test: run the rendered hook from an unrelated cwd; it reaches the shim; with the shim removed it
   fails by name.
3. Update the door row's callers or reason if the builder changed name.

## Verify

`cargo test -p fgos-distribution agent_hooks`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
