# Phase 2: Supervisor skill: drain moot questions, mail refused work to lead:SUPERVISOR

Decisions: HR-D2 and HR-D3 of `plans/discussions/ds-5uimz4g5yu-head-rights-small-fixes/DISCUSSION.md`. Acceptance
criteria 3 and 4.

## Inputs

- `core/skills/fgos-supervisor/SKILL.md`: "One wake" (the drain steps) and "On site and the drone" (the bullet that
  sends refused work to `lead:SUPERVISOR` by SendMessage).
- `core/skills/_shared/head-mail.md` (the mailbox route a head already uses).
- `packages/session-host/contracts/head-permissions.v1.json`: the supervisor persona allows `mailbox send` with no
  `--to` limit and inherits `questions cancel`.
- `fgos questions --json` (each question's `ref`, e.g. `plan:<dir>`) and `fgos supervisor plans --json` / plan
  frontmatter `status`.

## Footprint

`core/skills/fgos-supervisor/SKILL.md`, `plans/261129-0800-head-rights-small-fixes/reports/live-mail-check.md`.

## Steps

1. Add one wake-drain step: read `fgos questions --json`; for each open question whose `ref` is `plan:<dir>` (with or
   without a `#phase` suffix) and whose plan's `status` is `done`, run
   `fgos questions cancel <id> --reason "plan <dir> is done"`. A refusal is read and recorded in the wake report, never
   retried blind. Nothing else is cancelled by this step.
2. Replace the SendMessage route in the refused-work bullet: send one `fgos mailbox send --to lead:SUPERVISOR "<event,
   exact command, where to put the result>"`; record the delivery answer in the wake report; leave the event open until
   the result is back. When the send is refused or `lead:SUPERVISOR` is not live, ask the owner once with
   `fgos questions ask` (the existing fallback). Leave the "Reach a session" line's SendMessage for peers untouched.
3. Live check: the lead raises `fgos supervisor raise --kind coordination-help --ref
   plan:261129-0800-head-rights-small-fixes --reason "<argv>"` asking the supervisor to run
   `fgos mailbox send --to lead:SUPERVISOR "head-rights live mail check, plan 261129-0800; no action needed"`. Record in
   `reports/live-mail-check.md`: the argv, the time, the delivery answer (`recorded <id> for <name>` or the refusal) and,
   when available, `fgos mailbox status` or the recipient's inbox claim showing receipt.
4. If the send is refused or never received: apply the settled fallback instead of step 2 (the skill names the owner
   question as the only route for refused work and stops trying the others), and say so in the report.

## Verify

`rg -n "mailbox send --to lead:SUPERVISOR" core/skills/fgos-supervisor/SKILL.md` finds the route (or, on the fallback
branch, `rg -n "SendMessage" core/skills/fgos-supervisor/SKILL.md` no longer finds it in the refused-work bullet);
`rg -n "questions cancel" core/skills/fgos-supervisor/SKILL.md` finds the drain step;
`reports/live-mail-check.md` exists and names which branch was taken with its evidence.

## Rollback

Revert the phase commit; the skill returns to the SendMessage route and has no drain step.
