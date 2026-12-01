# Phase 7: First skill suite and mailbox-behaviour onto the engine

Capability: `code:implement`. Wave 4, after phase 4. Acceptance criteria 9, 10 (both `debt-ok`).

## Inputs

- `fgos eval` (phase 4), record kinds and definitions (phase 3).
- Real failures to draw cases from: `fgos friction rank`, `fgos metrics harness` (`exec_failed`, `verify-miss`), finding dispositions in recent plan reports under `plans/*/reports/`.
- `core/skills/fgos-routing/` (the subject skill), the discussion's §5 notes on `should_trigger` and the no-skill baseline.
- `test/live/mailbox-behaviour.live.mjs`, `test/live/mailbox-behaviour/`, `scripts/lib/mailbox-behaviour-*.mjs`.

## Files it may write

`core/eval/suites/fgos-routing-regression/**`, `core/eval/checks/fgos-routing.json`,
`test/live/mailbox-behaviour.live.mjs`, `test/live/mailbox-behaviour/**`, `scripts/lib/mailbox-behaviour-*.mjs`.
It never edits `src/workflow/eval/**` (phase 6 owns it in the next wave); a gap there is a backlog row.

## Steps

1. Write 10-20 cases for `fgos-routing` from real failures (each case cites its source run, friction or finding id in a `source` field), including at least one `shouldTrigger: false`; contract checks are deterministic where possible (`trace`: which skill was loaded), `hardGate` only on deterministic checks.
2. Lead runs the host steps `fgos eval run fgos-routing-regression --k 3 --json` and the `--baseline no-skill` run; the report records pass^k, pass@k and tokens per verified success from `fgos metrics query --def core/eval/observe/definitions`.
3. Move `mailbox-behaviour` onto the engine: its preregistration becomes a frozen suite, its ledger and ceiling become the eval run's frame, its scorer becomes `command` checks. Delete each private piece that moved.
4. Whatever does not move: open one backlog row with `fgos backlog add --input -` naming the remaining private pieces (L10), and record the row id in the phase report.

## Verify

`fgos eval list --json` shows the suite; the two runs' records answer `fgos metrics query --def core/eval/observe/definitions`;
`npm test` stays green (live tests run only by name, as before).

## Rollback

Revert the phase merge; the suite files go and mailbox-behaviour returns to its private machinery. Records of the runs stay as history.
