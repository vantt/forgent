# task-spec: fgos-routing

domain: core | role: session | scope: lifecycle-entry | requires-skill: fgos-routing

## Input
- Workspace context and state view (`fgos backlog query ready|order|top-unblock|stale-blocked|goal`, `fgos backlog show <id>`).
- The plan or discussion that carries the item's work (`plan:<dir>`, `discussion:<ds-id>`).
- The domain's workflow, as `fgos workflow show <domain>/<workflow>` prints it (each step's `skill`).

## Output
- Active claim held on the item's plan or discussion (`fgos backlog claim plan:<dir>|discussion:<ds-id> --holder <role>`).
- Resolved item `domain` and `stage`.
- Mode/lane classification (`tiny`, `small`, `standard`, `high-risk`, `spike`) for `planning`-stage items based on mechanical flag counting.
- Resolution of the next skill to load (the step's `skill` in the domain's workflow).
- Or item parked in `awaiting-human` on an owner question (`fgos questions ask`, then `fgos backlog set <id> --status awaiting-human --waiting-on <q-id>`).

## Gates
- Soft: Mode gate — decide plan lane (`tiny`/`small`/`standard`/`high-risk`/`spike`) before routing to `fgos-coding-planning`.
- Hard: The stage is derived by the work-item door and a Workflow run advances its own steps; the door always overrides session judgment. Verified work lands with `fgos land <branch>` and is recorded with `fgos backlog set <id> --status delivered`.

## Verify-template
- N/A — entry and routing coordination task, produces no code artifact directly.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A decision genuinely requires human input | ask (async) | human | ask | the owner's answer (`fgos questions show <q-id>`) |
| Claimed item stage resolved | route (sync) | stage-skill | route | next stage execution |
| No trigger matches | — proceed to resolved stage skill — | | | |
