# Phase 8 — Integration, release and live check

Parked: live widen passed (reports/lead-261130-1340-live-check.md); the mail half needs this lead rotated onto the activated release (its gate and run supervisor still run sha256:02d807bba6f5). After rotation: read that report, ask the supervisor to send the live-check mail, read it with `fgos mailbox inbox`, write the closing report; lifts: supervisor (session rotate)

Criterion 8 and the full gate. Capability: `code:test`.

## Inputs

The branches of phases 1-7 (7 only if it ran). This plan's `## Unattended run` host steps.

## Footprint

`plans/261130-0840-confined-heads-use-write-doors/reports/**`.

## Steps

1. Merge the phase branches in an integration worktree; run `npm test` and `cargo test --workspace`.
2. `fgos release check --worktree <integration worktree>` (lead); fix in the owning phase on red.
3. `fgos land --branch <integration branch>` (lead).
4. Ask the supervisor to activate (`fgos supervisor raise --kind coordination-help ...`); it runs `fgos release run`.
   Confirm the activated release carries the landed commit.
5. Live widen: from this lead (a real confined lead head) run the two-path widen of the host step table; record
   the reply and the single commit that carries both paths.
6. Live mail: the supervisor sends the mail of the host step table; the lead reads it with `fgos mailbox inbox`.
   Record both.
7. Write the closing report `reports/lead-<yymmdd-hhmm>-closing.md` (name from `fgos convention name`): evidence of
   criteria 1-8, and criterion 9 done or named debt.

## Verify

Both live calls succeed and the closing report holds their output; `npm test` and `cargo test --workspace` green on
the landed tree.

## Rollback

`fgos release run --rollback` (supervisor) and revert the land commit.
