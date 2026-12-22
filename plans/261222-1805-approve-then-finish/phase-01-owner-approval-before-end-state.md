# Owner approval before the end state

## Inputs

- `apps/fgos/src/wiring/backlog_host.rs`: `check_ready`, `serve_call`.
- `apps/fgos/src/wiring/backlog_checkpoint.rs`: where a landed file's changed status reaches `set_artifact`.
- `apps/fgos/src/wiring/portfolio.rs`: `AddCaller`, `resolve_caller`, `held_persona`.
- `packages/questions/rust/src/record.rs` and `usecase.rs`: the folded question, `shown_label`, the `via` values.
- `apps/fgos/src/wiring/questions.rs`: how the host opens the question log.
- `plans/261222-1805-approve-then-finish/plan.md`: outcome and criterion 1.

## Files it may write

`apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/tests/backlog_door.rs`,
`apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/tests/backlog_checkpoint.rs`,
`packages/work-item/contracts/backlog-door.v1.json`, `docs/platform/work-state/spec.md`.

## The rule

An **approval question** is an ordinary owner question whose `stage` is `approve-end-state` and whose `ref` names the
artifact: `plan:<dir>`, or `discussion:<id>#Q<n>` (the store requires the `#Q<n>`; compare only the part before `#`, and
accept the short id and the full directory name). Only the newest one that is not cancelled counts. It approves when it is
answered (acked or not) by the owner, the chosen option's label without its letter is exactly `Approve`, and `via` is
neither `agent` nor `shaper`. Free text, any other option, or a default does not approve. The question must have been asked
after the artifact last left an end state, so a reopened plan needs a new approval; read that instant from the record's
events, because the folded view keeps no history.

The check applies to a caller whose persona is `planner` or `shaper`, for a plan going `ready` and a discussion going
`settled`. A call forwarded from a head whose persona does not resolve (it falls back to `agent`) is refused too. A phase address (`plan:<dir>#phase-<id>`) is not checked.

## Steps

1. Add the check next to `check_ready`, reading the question store in process. Run it before the write lock and before
   the plan contract check, so a missing approval is reported first.
2. Refuse with `end-state-not-approved`. The detail names the artifact and gives the stage, ref and option label the
   approval question needs. A question store that cannot be read refuses too, naming that cause.
3. In the checkpoint's reverse load, refuse a landed file that would move a plan to `ready` or a discussion to `settled`,
   whoever landed it. The warning names `fgos backlog set`; the next render restores the file from the record.
4. Declare the refusal in `backlog-door.v1.json` for `set`.
5. Tests in `apps/fgos/tests/backlog_door.rs`: refused with no question, an open one, another option, free text, another
   artifact's approval, and an approval older than a reopening; an `Approve` followed by a newer question answered
   otherwise, `via: shaper`, and an unresolved persona; accepted after `Approve`; a supervisor caller unchanged. In
   `backlog_checkpoint.rs`: a landed `settled` and a landed `ready` do not reach the record. Assert that a refusal appends no event.
6. Record the rule and its reason in the work-state spec, with its decision history line.

## Verify

`cargo test -p fgos --test backlog_door --test backlog_checkpoint`, then `fgos coding test run --base <branch point>`. Pass: both green, except drift of generated files (mutation census), which phase 5 clears.

## Rollback

Revert the phase commit. No stored data changes shape.
