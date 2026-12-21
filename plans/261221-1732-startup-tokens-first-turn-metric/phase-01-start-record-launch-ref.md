# Phase 01: Head start record names its launch

Discussion `ds-43hlqp2ymv` ST-D1 and ST-D4. Criterion 2 (start-record side) and part of criterion 5.

## Inputs

- `plan.md` § Outcome: the verified facts F5 to F7 and "The design that follows from them" (rule 1, `ref`).
- `apps/fgos/src/wiring/start_context.rs` (`ObserveSink::append`, lines ~336-455: the subject is
  `resolve_current()`, refs are empty).
- `packages/agent-start-context/contracts/start-request.v1.json` and `packages/agent-start-context/rust/src/request.rs`
  (`StartRequest::from_json`).
- `apps/fgos/src/wiring/head_session/start.rs` (`head_start_request` ~line 120; `place_head` ~460-530, where `key` =
  `head_key(persona, name, generation)` is known before `ports.opening`).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `StartRequest::from_json`, `ObserveSink::append` and `head_start_request`, and report the
   blast radius in the commit body.
2. Add an optional `launch` string to the compose request (contract `start-request.v1.json`, additive, with its
   description: "the assignment id of the launch this start is composed for"), and parse it in `StartRequest`. It is
   not a fact, so it never reaches rule matching or the composed text.
3. `ObserveSink::append` writes `refs: [{kind: "start", id: <launch>}]` when the request names a launch, and no ref
   otherwise. The subject and every attr stay as they are.
4. `head_start_request` takes the head key and sets `launch` to it. The hand-opened hook and the setup path are not
   changed (plan F6, F7).
5. Tests:
   - In the agent-start-context crate: a request with `launch` parses, and a request without it is unchanged
     (extend the existing request tests or vectors).
   - In `apps/fgos`: extend the test that owns `head_start_request` so it asserts that the compose request carries
     `launch` = the head key, and the test that owns `ObserveSink` so it asserts the `start` ref. Add no new test
     file.
6. `docs/platform/agent-start-context/spec.md`: one sentence in the section on the per-start record, naming the
   `start` ref of a head start.

## Verify

`cargo test -p fgos-agent-start-context`, then the owning `apps/fgos` tests by filter, then
`fgos coding test run --base <branch point>` and `fgos coding authority check --diff <branch point>`. The phase
passes when all of them are green.

## Rollback

Revert the phase commit. The request key and the ref are additive, so a reader that ignores refs is unaffected.
