# Phase 10: Owner-named files the secretary cannot reach

Parked: sandbox question open; lifts: q-yn3yvgjer4

Row: p-vukyn5cg3p. Capability: `code:implement` (documentation and skill).

## Inputs

- Row p-vukyn5cg3p (a `/tmp/claude-1000/.../scratchpad/...` draft the shaper read and the secretary could not).
- `docs/platform/agent-confinement/spec.md` (each persona's read scope, temp directory and bind mounts).
- `packages/session-host/contracts/head-permissions.v1.json` (`writes`, `transcripts`).
- `core/skills/fgos-secretary/SKILL.md`.

## Footprint

`docs/platform/agent-confinement/spec.md`, `core/skills/fgos-secretary/SKILL.md`, `.agents/skills/**`,
`plugins/fgOS/skills/**` (regenerated).

## Steps

1. Not parked: name the cause from the cage set-up of the secretary and the shaper (private `/tmp` per head, read
   scope, or the shaper running unconfined), with the launch argv or bind list as evidence.
2. Per the answer, write the rule in the confinement spec: (A, recommended) the cage is unchanged; the secretary asks
   the owner to put the file under the project (for example `plans/reports/`) or paste it; or (B) the secretary
   gets read access to the user's Claude scratchpad directories.
3. Update the secretary skill: what she does when a named file is not reachable (one line to the owner, never a
   guess at the content). Regenerate renders with `npm run build:skills`.

## Verify

`fgos doc locate` names the spec section the edit grows; `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green (it selects
the skill render checks for the changed skill).

## Rollback

Revert the phase commit.
