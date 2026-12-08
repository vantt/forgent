# Phase 7: A lead start refuses a plan held elsewhere

Capability: `code:implement`. Row: `p-yold5al67r`. Acceptance criterion 11.

## Inputs

- `src/session-host/head-start.mjs`: the head start path; `defaultClaimPlanner` (the planner claim already refuses
  `held-other-machine:<host>` through `fgos internal claim-planner`) shows the shape of a refusal by code.
- `packages/supervision/rust/src/portfolio.rs` lines 482-500 (`admission_hold`, `held-other-machine:<host>`) and the
  admission publish in `apps/fgos/src/wiring/supervision.rs` (`admit`): an automated admission already writes
  `status: running`, `lead` and `host` to origin and a second machine sees `Placement::Elsewhere`.
- `src/session-host/head-plan.mjs`: resolves a lead head's name to its plan, read at the trunk tip.
- The incident: plan `261205-1709` (host `fg-server2`) was run on `fg-server` as two branches because a lead was
  started by hand, which checks nothing.

## Footprint

`src/session-host/head-start.mjs`, `test/session-host/head-start.test.mjs`,
`changelog.d/261208-1153-land-gate-blockers-lead-start.md`.

## Steps

1. Prior art: `git log -S'held-other-machine'`; locate the one door that starts a head with persona `lead` for a plan
   (`rg 'persona.*lead' src/session-host/head-start.mjs`); if the Rust host owns it, stop and raise `fgos supervisor
   widen` for the Rust file instead of adding a second check in Node.
2. At that door, after the head name resolves to a plan, read the plan's `plan.md` from the origin tip (fetch through
   the existing git port; no new fetch code) and refuse in these cases, naming each: `host` names another machine
   than this one: `held-other-machine:<host>`; `status: running` with a `lead` whose host is another machine:
   `held-lead:<role>@<host>`.
3. A plan that is `ready` with no `host`, or whose `host` is this machine, starts as today; an origin that cannot be
   read is a named warning in the result and never a refusal (a start must not depend on the network being up).
4. Changelog fragment: a lead start for a plan held by another machine is refused by name.

Not done here, because the branch name of a phase worktree is not derivable from the plan (`stabilize-install/a3` is
the lead's own choice): refusing on an origin branch of the same plan. Named debt in the closing report.

## Verify

Owning proof: `test/session-host/head-start.test.mjs`, cases "a lead start for a plan whose origin host is another
machine is refused held-other-machine" and "...whose origin lead runs on another machine is refused held-lead", and one
case that an unreadable origin starts with a warning. Why no existing test proves it: the file's planner-claim cases
cover only the planner. `node --test test/session-host/head-start.test.mjs`.

## Rollback

Revert the commit.
