# A waiting planner stays open and blocks no other planning

## Inputs

- `packages/supervision/rust/src/wake.rs`: `close_finished`.
- `apps/fgos/src/wiring/supervision.rs`: `live_or_started_planners` and its two callers.
- `packages/supervision/rust/src/standing_order_source.rs`: how the cap uses that number.
- Plan `261222-1321-free-agent-slots-per-machine`, as landed: it changes this code first.

## Files it may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`, `docs/platform/supervision/spec.md`.

## Steps

1. Remove the planner branch from `close_finished`. A planner now ends through `session finish`, or is stopped by a
   coordinator. Update the wake tests: a planner whose plan landed as `draft` or `ready` is left alone.
2. In `live_or_started_planners`, leave out a planner that has an open approval question (stage `approve-end-state`, asked
   by its role). A question store that cannot be read counts every planner, so the cap never grows by mistake.
3. Leave the machine-wide seat count alone: the process is still there.
4. Test in `supervision_verbs.rs`: with one lead and one waiting planner, another planner may start; once the question is
   answered, that planner counts again.
5. Update the wake close step and the cap in the supervision spec, with the decision history.

## Verify

`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`, then
`fgos coding test run --base <branch point>`. Pass: all green except drift of generated files.

## Rollback

Revert the phase commit; the earlier close step returns with it.
