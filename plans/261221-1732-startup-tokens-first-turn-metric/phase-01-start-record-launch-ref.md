# Phase 01: Start record names its launch

Discussion `ds-43hlqp2ymv` ST-D1 and ST-D4. Criterion 2 (start-record side) and part of criterion 5.

## Inputs

- `plan.md` § Outcome, "What the planner verified" and "The join, decided here" (the `start` ref rule).
- `apps/fgos/src/wiring/start_context.rs` (`ObserveSink::append`, lines ~336-455: the record's subject is
  `resolve_current()`, refs are empty).
- `packages/agent-start-context/contracts/start-request.v1.json` and `packages/agent-start-context/rust/src/request.rs`
  (`StartRequest::from_json`).
- `apps/fgos/src/wiring/head_session/start.rs` (`head_start_request` ~line 120; `place_head` ~460-530, where `key` =
  `head_key(persona, name, generation)` is known before `ports.opening`).
- `apps/fgos/src/wiring/session_rotation_hook.rs` (~line 380, the hand-opened `hook-context` request).
- `docs/platform/identity/spec.md` § the Identity record (`ids.cliSession`).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `StartRequest::from_json`, `ObserveSink::append` and `head_start_request`, and report the
   blast radius in the commit body.
2. Add an optional `launch` string to the compose request (contract `start-request.v1.json`, additive, with its
   description), and parse it in `StartRequest`. The value is not a fact: it never reaches rule matching or the
   composed text.
3. `ObserveSink::append` writes `refs: [{kind: "start", id: <launch>}]` when the request names a launch. With no
   launch, it writes the ref from the caller's Identity CLI session id (`ids.cliSession.id`) when Identity resolves
   one, and otherwise no ref. The subject stays as it is.
4. `head_start_request` takes the head key and sets `launch` to it. The hand-opened hook request sets no launch, so
   step 3 takes the CLI session id in the hook's own process. If the worker compose path
   (`apps/fgos/src/wiring/unit_run_host/session_attempt.rs`) already knows its unit run id, note it in the commit as
   a follow-up; that file is outside this phase's footprint.
5. Tests: in the agent-start-context crate, a request with `launch` parses and a request without it is unchanged
   (vectors untouched or extended). In `apps/fgos`, the head-start test asserts that the compose request carries
   `launch` = the head key, and the sink writes the `start` ref (extend the test that owns `ObserveSink` or
   `head_start_request`; add none beside it).
6. `docs/platform/agent-start-context/spec.md`: one sentence in the section on the per-start record, naming the
   `start` ref and its two sources.

## Verify

`cargo test -p fgos-agent-start-context`, then the owning `apps/fgos` test by filter, then
`fgos coding test run --base <branch point>`, and `fgos coding authority check --diff <branch point>`. The phase
passes when all of them are green.

## Rollback

Revert the phase commit. The request key and the ref are additive, so readers that ignore refs are unaffected.
