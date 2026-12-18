# Phase 14: Lead runs phases inside cases; one harness

Decision: OS-D21 (2) and (4): each phase is mapped at execution into one or more guide cases through
`fgos workflow propose`, the owner approves the mapping and frame once, cases inherit the plan approval
(`--inherit`); the lead is the case's judge and does not run phases outside a case. Waits on the owner's grant of the
lead's new workflow rows, `q-x6m4ptz4po` (approved A in chat 2026-12-18, to be recorded by the owner on that id).

## Inputs

- `packages/run-supervisor/rust/src/head_relay.rs`: `RELAY_VERBS`, `run` (a lead's run: keys `prompt`, `provider`,
  `capability`, `writes`, `worktree` plus `RUN_PASSTHROUGH_KEYS`; `--writes` checked against the plan footprint;
  `COORDINATORS` run through `coordinator_run_argv`).
- `packages/run-supervisor/contracts/head-request.v1.json`, `head-request-refusals.v1.json`.
- `packages/session-host/contracts/head-permissions.v1.json` (persona `lead`: `run`, `land`, `worktree create`, ...;
  no `workflow` row).
- `core/skills/fgos-lead/SKILL.md` step 2 (a bare `fgos run ... --writes ... --plan --phase`) and
  `core/skills/fgos-cook/SKILL.md` (the conductor sequence: propose, start with the frame, one run per slice with
  `--case --activity`, gate).
- `fgos run --help` (`--case`, `--activity`, `--route`; "a writing run needs a worktree no case owns").

## Footprint

`packages/run-supervisor/rust/src/head_relay.rs`, `packages/run-supervisor/rust/tests/head_relay.rs`,
`packages/run-supervisor/contracts/head-request.v1.json`,
`packages/run-supervisor/contracts/head-request-refusals.v1.json`,
`packages/session-host/contracts/head-permissions.v1.json`, `core/skills/fgos-lead/SKILL.md`.

## Steps

1. Relay `run` for persona `lead`: accept `case`, `activity` and `route` and pass them as `--case`, `--activity`,
   `--route`. A request that writes and names no case is refused `lead-run-outside-case`, naming
   `fgos workflow propose` and `--case`; a read-only run stays allowed. Coordinators are unchanged.
2. Lead workflow verbs, as granted on `q-x6m4ptz4po`: `workflow propose` and `workflow status` as `read: true` rows;
   `workflow start` and `workflow gate` as relay verbs limited to the lead's own plan worktree.
3. Lead skill step 2: per wave, write the slice list for its phases, `fgos workflow propose --slices <file> --plan
   plans/<dir>/plan.md`, ask the approval question it returns (one per plan), run its `commands` (start with the
   frame, `--inherit` when offered), then each slice with `fgos run ... --case <id> --activity <a>`; on a deviation
   past the frame, stop and raise (no self-widening). Cases are machine-local and do not travel with a plan claim
   advanced to another machine (`fgos backlog claim --advance`): a successor lead proposes its own cases there. Land
   and phase-table updates stay as today.

## Verify

`cargo test -p fgos-run-supervisor --test head_relay`, plus `fgos coding test run --base <branch point>`. Pass: a
lead's writing run without a case is refused `lead-run-outside-case`; the same request with `case` and `activity`
reaches the run door with both flags; a lead's read-only run and a coordinator's writing run are unchanged.

## Rollback

Revert the phase commit; the skill, the permission rows and the refusal change together.
