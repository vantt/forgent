# Phase 3: Gate log, frame, projection and ops in the crate

The door gets its log and its operations as a domain crate with ports, the shape `fgos-questions` already has. No
verb and no caller yet (phase 4 wires them). All Rust.

## Inputs (read first)

- `plan.md` sections Outcome, Data flow, Authority map.
- `docs/platform/questions/spec.md` sections 2-5 (question shape, store, verbs, who may answer, `via`, the owner
  rule) and `packages/questions/rust/src/{usecase.rs, store.rs, caller.rs}` (ports `QuestionLog`, `CallerSource`,
  `Facts`; `Questions::ask`, `answer`, `show`, `list`).
- `docs/platform/event-store/spec.md` section 7 (types, scopes, `sealOnWrite`, unregistered types refused);
  `packages/event-store/contracts/consumers.v1.json`; `packages/questions/contracts/question-event-streams.v1.json`
  and `question-event-payloads.v1.json` (the contract shape to copy).
- `packages/questions/rust/tests/store_real_event_store.rs` and `store_support.rs` (how a crate test runs against a
  real store through a test-only adapter).
- `core/skills/_shared/decision-question.md` and `core/skills/_shared/owner-communication.md#decision-question`
  (the frame vocabulary: scope, budget, what the answer allows and forbids).
- `src/workflow/case-admission.mjs` `guardMustRows` (`human-consent`: the three refusal names and texts).

## Footprint

Create: `packages/human-gate/rust/src/{log.rs, frame.rs, project.rs, ops.rs, channel.rs}`,
`packages/human-gate/rust/tests/{frame.rs, require.rs, cross_store.rs}`,
`packages/human-gate/contracts/human-gate-event-streams.v1.json`, `packages/human-gate/contracts/human-gate-event-payloads.v1.json`,
`packages/human-gate/contracts/refusals.v1.json`.
Modify: `packages/human-gate/rust/src/lib.rs`, `packages/human-gate/rust/src/subject.rs` (widened subject),
`packages/human-gate/rust/Cargo.toml` (`fgos-write-scope`; dev-dependencies `fgos-event-store`, `fgos-holder-lock`, `fgos-git` and `fgos-questions` for the real-store test, as `fgos-questions` has its own),
`packages/event-store/contracts/consumers.v1.json` (consumer `human-gate`, no cache), `Cargo.lock`.

## Requirements

1. **Types.** Contract `human-gate-event-streams.v1.json`: `human-gate.asked` and `human-gate.auto`, domain
   `human-gate`, `schemaVersion: 1`, `scope: project`, `sealOnWrite: true`. Payloads deny unknown fields.
   `asked {askId, subject, frame, approveOption, askedAt}`; `auto {subject, frame, reasons, at}`.
2. **Subject.** `{kind: context|plan|merge|workflow-step, ref: "work:<id>" | "case:<run>#<step>", facts: {writes[],
   deletes[], capabilities[], outsideReach[], sizeLines?}, digest?, hint?, raise[]}`. Phase 2's fields move under
   `facts` and `hint`; `decide_v0` keeps its behaviour.
3. **Frame and coverage** (`frame.rs`). `Frame {paths[], capabilities[], riskClass, budget?}`; `digest` for kind
   `merge`. A grant covers a subject when both carry a digest and they are equal; else (non-merge) when every written
   and deleted path matches a frame path glob, every capability is in the frame, and the subject's risk class is not
   above the frame's. A merge subject is covered only by digest equality. Glob matching here is literal-prefix plus
   `**`/`*` as `fgos-write-scope` matches them (phase 4 moves `risk` onto the same matcher; take the dependency now).
4. **Ports.** `GateLog` (append an event of the two types; read the stream as ordered events), `Asker` (`ask(input) ->
   q-id`, `answer_as_owner(q-id, option) -> Result` passing the questions refusals through, `answers(q-ids) ->
   [(q-id, option?, via?, answerer?)]`), `Clock`. The crate writes no adapter (questions precedent).
5. **Human channels** (`channel.rs`). An answer is a grant when its option equals the ask's `approveOption` and its
   route is human: `via` absent (terminal, owner check passed), `gateway:*` (dashboard), `hook:claude` (phase 5).
   Not human: `secretary`, `shaper`, any answer with an `answerer` (external, untrusted). One more rule: when the
   environment of the calling process has `FGOS_CALLER_CHANNEL=mcp` (set by the gateway on every verb it runs for
   MCP, phase 5), `grant` refuses `agent-channel-cannot-grant` and writes nothing. This env value only lowers
   privilege, so a caller gains nothing by setting it.
6. **Projection** (`project.rs`). Pure fold of the gate stream plus the answers of its own asks, rebuilt on demand
   (no cache file). For a subject key (`ref` plus kind) it yields: pending asks, grants (auto or human answer, each with
   frame or digest, `via`, writer `src`, machine `origin`), declines.
7. **Ops** (`ops.rs`). `decide(subject, policy) -> Decision` (calls the policy function: `decide_v0` until phase 7;
   appends `human-gate.auto` on `auto`); `ask(subject, question_input) -> askId` (refuses `ask-pending` naming the
   open `q-` id when an equal pending ask exists, so one subject never asks twice); `grant(subject_or_askId, option)`
   (answers the pending ask as owner, or, when none exists, asks and answers at once, for a caller at a terminal;
   passes `answer-not-owner` through unchanged); `require(subject) -> Ok(grant) | Refusal` with
   `consent-missing` (no grant; names a pending `q-` id when there is one), `consent-stale` (a grant for an older
   digest), `consent-subject-unknown` (the subject's digest cannot be computed: the caller passes `digest: null` for
   a subject that needs one), `grant-outside-frame` (a grant exists but does not cover); `show(ref) -> state`.

## Steps

1. Contracts and consumer registration; prove append, seal and read through the real store in `cross_store.rs`
   (two stores of one bare remote, as the event-store and questions tests set them up).
2. `subject.rs` widening; keep `tests/decide.rs` green.
3. `frame.rs` with `tests/frame.rs`.
4. `project.rs`, `channel.rs`, `ops.rs` with `tests/require.rs` (fakes for the three ports).
5. `cross_store.rs`: ask on A, answer on B through a real `fgos_questions::Questions` over the same real store (a
   test adapter of the `Asker` port, dev-dependency only), sync, `require` on A passes; a second store that has not synced refuses `consent-missing`
   naming the pending `q-` id.

## Tests

New owning proofs, each because nothing proves it today: `tests/frame.rs` (coverage, digest equality at merge,
higher risk class not covered); `tests/require.rs` (the four refusals, policy grant, human answer grants, secretary
or shaper answer does not, a decline is not a grant, `ask-pending`, the MCP channel refusal, a single-writer check
that greps the workspace for appends of `human-gate.` types outside this crate); `tests/cross_store.rs`.

## Verify

```bash
cargo test -p fgos-human-gate
cargo test -p fgos-event-store
cargo clippy -p fgos-human-gate -- -D warnings
```

Pass: green; `fgos-human-gate` has no dependency on `fgos-questions`, `fgos-work-state` or `fgos-event-store`
outside `[dev-dependencies]` (`cargo tree -p fgos-human-gate -e normal`).

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| Fold cost on every `require` | L x M | Measured in `cross_store.rs` on 1000 events; add a cache only if p95 exceeds 20 ms, as a later item |
| A frame glob dialect drifts from write-scope's | L x M | Phase 4 moves both matches onto `fgos-write-scope`; `tests/frame.rs` keeps the cases |
| Two answers to one ask from two machines | L x L | The questions fold keeps the first in causal order; the projection reads the fold, not raw events |

## Rollback

`git revert` of the phase commit. Nothing writes the new stream until phase 4 wires a verb.

## Deviations (implementation, 2026-12-14)

- `Refusal` lives in `lib.rs` (code, detail, and the `pending` q- id that `consent-missing` and `ask-pending` name);
  the three ports are `log::GateLog`, `ops::Asker` and `ops::Clock`, plus a `ops::Policy` port (decide and risk) so
  phase 4 swaps in `riskPaths` risk and phase 7 the facts policy without touching the ops. `LevelPolicy` is v0:
  `decide_v0` at the level, every subject `low`.
- The subject's `hint` (Work facts, artifact and plan text, children, cost) feeds `decide_v0` only; it is never
  serialized (`#[serde(skip)]`), so the log never records an item's text. `decide_v0` answers `ask`
  (`kind-always-asks`) for `merge` and `workflow-step` subjects, which no Node decider covered.
- Coverage: a `workflow-step` subject is digest-bound like `merge` (only an equal digest covers it). Without that a
  Workflow step, which declares no paths, would be covered by any grant of its ref, and phase 6's `consent-stale`
  could never fire.
- The door's ask sets the question's `ref` to the subject's ref and takes the input's first option as the approving
  one (`approve-option-missing` without options). `grant --subject` with no pending ask asks a fixed default question
  (options `approve`/`decline`) and answers it; if the owner check then refuses, the ask stays pending (it is a valid
  ask). `ask-pending` compares the subject key and the frame.
- Projection: an approving answer through a non-human route or an attested answer is a decline with reason
  `not-human-channel`; a cancelled question is a decline `cancelled`. A human-answer grant carries no writer or origin
  (they belong to the answer event in the questions store, which the door does not read); a policy grant carries the
  `human-gate.auto` envelope's `src` and `origin`.
- Contract `refusals.v1.json` also lists `ask-unknown`, `approve-option-missing` and `subject-invalid`.
- Outside the listed footprint: `package.json` `files` lists the new stream contract (the Node payload registers every
  consumer of `consumers.v1.json` at run time from the packaged files), and `apps/fgos/src/wiring/human_gate.rs`
  builds its subject with the widened shape (`work:<id>` ref, footprint as `facts.writes`).
- Measured (`cross_store.rs`, `require_folds_a_stream_of_a_thousand_events`): p95 of `require` over 1000 events was
  about 98 ms on a machine at load average about 180, above the 20 ms line of the risk table. Per that table a cache is
  a later item, not this phase; the number is recorded for phase 13 to re-measure on a quiet machine.
- `cargo test -p fgos-event-store` passed in full after a disk-full rerun (the first run's link step crashed `rust-lld`
  when the disk hit 100%, environmental).
