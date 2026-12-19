# Phase 1: Declare the judged-wake kind and write the measurement door

## Inputs

- `plan.md` of this plan (Outcome items 1-2, criteria 1-3).
- `core/watcher/README.md`: the trigger sections (`session-no-result`, `lead-turn-ended`) and the "Re-measure after
  the release" paragraph with its true/false definition (the last two code blocks and the line under them).
- `packages/supervision/rust/observe-kinds.json`: the `fgos.coordination.act` and
  `fgos.coordination.question-relayed` declarations, which are the shape to copy.
- `packages/run-supervisor/rust/src/head_relay.rs`, `COORDINATION_KIND_PREFIX`: why the kind sits under
  `fgos.coordination.`.
- `apps/fgos/tests/supervision_verbs.rs`: `a_confined_head_sends_the_coordination_verbs_through_the_request_socket`
  (it forwards a `fgos.coordination.act` record) and the helper `observe_records`.
- `docs/platform/observe/spec.md`: the line that lists `fgos.coordination.act`.
- `apps/fgos/src/wiring/supervision.rs`, `impl wake::Telemetry for HostTelemetry`: a wake record's subject is
  `event:<id>` when the wake came from the watcher, else `session:<writer>`. The id is the raised event's subject (a
  lead role, a run id), not the event id, and the trigger is the event's kind (`packages/supervision/rust/src/watcher.rs`,
  `fn wake`) or the caller's trigger (`manual`, ...). A subject can wake twice in a window, which is why the judged
  record carries the wake's own instant.
- The owner's answer to q-2uhe2ybncd (`fgos questions show q-2uhe2ybncd`).

## Files it may write

`packages/supervision/rust/observe-kinds.json`, `packages/session-host/contracts/head-permissions.v1.json` (only on
answer A), `apps/fgos/tests/supervision_verbs.rs`, `core/watcher/README.md`, `docs/platform/observe/spec.md`,
`changelog.d/261219-2355-supervisor-wake-judged-records.md`.

## Steps

1. Declare in `observe-kinds.json` the attrs `fgos.coordination.wakeAt` (string, RFC 3339), `fgos.coordination.verdict` (`values: ["true", "false", "unjudged"]`),
   `fgos.coordination.reason`, `fgos.coordination.window` and `fgos.coordination.release` (strings). Declare the
   kind `fgos.coordination.wake-judged`: subjects `["event", "session"]` (the wake record's own subject kinds), attrs
   `fgos.supervisor.trigger` plus the four above, `measures: []`, `prunable: true`, `retention: "30d"`.
2. Find the owning proof that a supervision-declared kind is accepted by the record door. Search with
   `rg -n "coordination.act|question-relayed" apps/fgos/tests packages/observe/rust/tests`. Extend it, or extend
   the confined-head test named above. It proves three things: a wake-judged record is stored; one with verdict
   `maybe` is refused, counted and not written; and the confined head's socket forwards the kind. The test title
   names the behaviour in plain words. Add no new test file.
3. Rewrite the "Re-measure" paragraph of `core/watcher/README.md` as one section, "Measuring wakes". It holds:
   (a) the count query per trigger and outcome; (b) per trigger, the true and false definition, kept from the
   current text and extended to name the evidence it reads. That evidence is the event (`fgos supervisor events`),
   the head state records, `fgos.run.settled`, and plan and phase status facts (`fgos backlog show`). A wake
   whose evidence is missing is `unjudged`. (c) The one `fgos metrics record --json -` call that writes every verdict
   of a window as an array, with one example record. Its window is `<start>/<end>` in RFC 3339 and its release is the
   activated `artifactDigest`. (d) The read-back query by trigger and verdict. Remove the old paragraph.
4. Add the kind to the `fgos.coordination.act` line of `docs/platform/observe/spec.md`, in one clause.
5. Write `changelog.d/261219-2355-supervisor-wake-judged-records.md` following `changelog.d/README.md`.
6. If q-2uhe2ybncd is answered A, add `{ "prefix": "metrics query", "decision": "allow", "read": true }` to the
   supervisor persona and prove it with the permission table's owning test. Find it with
   `rg -n "metrics prune" packages/session-host/rust`. If the answer is B, or there is no answer yet, add nothing.
   Write which case applied in `reports/phase-01.md`.

## Verify

- `cargo test -p fgos --test supervision_verbs <extended test name>` passes. With answer A,
  `cargo test -p fgos-session-host permissions` also passes.
- `fgos coding test run --base <branch point>` is green on the affected tests.
- `rg -n "wake-judged" core/watcher/README.md docs/platform/observe/spec.md changelog.d/` shows all three, and
  `rg -n "Re-measure after the release" core/watcher/README.md` shows nothing.

## Rollback

Revert the phase commit. The kind, the doc section and the optional permission row go together.
