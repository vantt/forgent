# Phase 10: Owner-named files the secretary cannot reach

Owner answered A (the cage is unchanged; ask the owner to put the file under the project or paste it) in chat on 2026-12-20 (q-yn3yvgjer4; store answer pending).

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

1. Name the cause from the cage set-up of the secretary and the shaper (private `/tmp` per head, read
   scope, or the shaper running unconfined), with the launch argv or bind list as evidence.
2. Answer A: write the rule in the confinement spec (§13.6): the cage is unchanged; the secretary says so in one line and asks
   the owner to put the file under the project (for example `plans/reports/`) or paste it.
3. Update the secretary skill: what she does when a named file is not reachable (one line to the owner, never a
   guess at the content). Regenerate renders with `npm run build:skills`.

## Verify

`fgos doc locate` names the spec section the edit grows; `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green (it selects
the skill render checks for the changed skill).

## Rollback

Revert the phase commit.
