# Choice Component Specification

```txt
Document type: BA-grade area specification
Audience: Owner, maintainer, implementation agent
Purpose: One authority for judgments that pick one option from a small closed set: how a question is asked, answered by a model through one port, thresholded, logged and later measured against the caller's final pick
Design status: Settled in plans/discussions/ds-hdz2aqwonh-one-decision-component/DISCUSSION.md (ODC-D1..D7, 2026-12-20); planned in plans/261220-2314-one-decision-component-choose
Implementation: Built in three phases: the core and the decision log (`packages/choice/rust`, crate fgos-choice), the Clef adapter (`packages/choice/clef`, crate fgos-choice-clef), the host verb and callers (`apps/fgos/src/wiring/choose.rs`)
Canonical: Yes for the scope below, from the day the plan lands
Owner: Choice component
Source: packages/choice/rust (crate fgos-choice)
Contracts: packages/choice/contracts/ and core/choice/kinds.yaml
Provenance: plans/discussions/ds-hdz2aqwonh-one-decision-component/DISCUSSION.md and plans/261220-2314-one-decision-component-choose/plan.md
Writer type: Agent draft writer
Canonical for: The `choose` use case, the `ChoiceModel` and `DecisionLog` ports, kinds and their option builders, the two decision event types, the model adapter's wire and safety rules, the `choose` verbs and the doctor row `choice-model-configured`
Use this when: Adding a fixed-option judgment (a kind), writing an adapter behind the port, or measuring whether the model can be trusted further
Do not use this for: Deterministic choices already in code (`bind`, risk and slice-kind path rules), judgments that need investigation or design, which stay with a session; where a secret lives (docs/platform/secrets/spec.md)
Last reviewed: 2026-12-21
Related:
- plans/discussions/ds-hdz2aqwonh-one-decision-component/DISCUSSION.md
- plans/261220-2314-one-decision-component-choose/plan.md
- docs/platform/event-store/spec.md
- docs/platform/secrets/spec.md
- docs/platform/config/spec.md
```

## 1. Purpose and owned decisions

Some judgments in fgOS are a pick of one option out of a few, made from a short text: which domain a submission
belongs to, whether its intent is clear. A live session answers them slowly and at a cost; a fast decision model
answers in under a second. This component owns **how such a pick is asked, checked, thresholded and recorded**, and
nothing about what the pick is used for.

| Decision | Owner here |
|---|---|
| The request and answer types, short keys, clipping | section 2 |
| Answer validation, `p_top`, `margin`, the threshold | section 3 |
| The `ChoiceModel` and `DecisionLog` ports | section 4 |
| Kinds and option builders | section 5 |
| The decision record (`choice.answered`, `choice.settled`) | section 6 |
| The Clef adapter, its safety rules and the live eval | section 7 |
| Verbs, config keys, doctor row | section 8 |

Out of scope: the `judge-ambiguity` pre-screen, a workflow-choice kind and a Jev adapter (later topics); a live
session as an adapter behind the port (it stays on the caller's side, settled in the shaping discussion: an unsure or failed call keeps the caller's behaviour); judgments that need investigation or
design (R7); any change to the secrets resolver order or a secrets command.

## 2. Request, answer and the one rule of failure

A call is `{job, state, questions}`: `job` names the caller in the record, `state` is the JSON every question
reads, `questions` maps a question id to `{kind, instructions?, options?}`. `instructions` default to the kind's;
`options` (option id to meaning) default to the kind's builder's (section 5), and a kind without one must be asked with them. 2 to 255 options per
question.

The model never sees an option id: each question's options get the keys `k1..kn` in option-id order, and a validated
answer maps back. Before the model sees them, every option meaning is clipped to 300 characters, instructions to
1000, and every string anywhere in `state` to 2000.

Each question answers one of:

- `Chose{choice, pTop, margin, probabilities, source}`: valid and `pTop` at or above the kind's `threshold`;
- `Unsure{best, runnerUp, pTop, margin, probabilities, source}`: valid and below the threshold;
- `NoDecision{reason}` with `reason` one of `off` (no model), `timeout`, `unreachable`, `http-<status>`, `malformed`,
  `options-missing`, `kind-disabled`, `kind-unknown`. `options-missing` is a question that ends with no options
  (none passed and no builder, or an empty set); `malformed` also covers an option count out of range and a builder
  that fails.

Every failure is a `NoDecision`, never an error: a caller keeps today's behaviour on `Unsure` and `NoDecision`
(an unsure or failed call keeps the caller's behaviour). The only error `choose` returns is a decision log that cannot be written (no answer without its record).

## 3. Validation and the threshold

An answer is malformed, and its question answers `NoDecision{malformed}`, when: the choice is not an offered key;
there are no probabilities; a probability is over a key not offered; a value is outside 0..1 or NaN; the sum is off 1
by more than 0.1; or the choice is not the most likely key. `pTop` is the chosen key's probability, `margin` its lead
over the runner-up. The threshold is the kind's own (default 0.6, the value at which the first bench found answers
right 92 to 99% of the time).

## 4. Ports

- `ChoiceModel`: `id()` and one `ask(state, keyed questions) -> {question id: {choice key, probabilities}}` or a
  `ModelError` (`Off`, `Timeout`, `Unreachable`, `Http(status)`, `Malformed`). One call asks every question at once.
- `DecisionLog`: `answered(record) -> decision id` and `settled(decision id, question id, pick, by)`.

The use case is `choose(request, kinds, model: Option<&dyn ChoiceModel>, log)`. The Event Store adapter of the log is its own crate, `fgos-choice-event-log` (`packages/choice/event-log`), as the
Clef adapter is `fgos-choice-clef`: the core crate depends on no infrastructure. A model is selected by config through the existing
`bind()` door as the tool executor of capability `choice-model` (section 8); this component never selects one.

## 5. Kinds

A kind is data (kinds are data, option builders are code): `instructions`, `threshold` (default 0.6) and `enabled`. Shared kinds `domain`, `intent`,
`row-mission`, `row-tier`, `row-effort` and `row-risk` live in `core/choice/kinds.yaml`; a domain's own kind goes under `choiceKinds:` in `domains/<domain>/registry.yaml`.
A kind name is declared once: a domain kind named like another is refused and named. The caller passes the options
(read fresh per call); a kind may also have one shared builder function in `packages/choice/rust/src/kinds.rs`, used when the question
passes none. `domain` builds one option per `domains/<name>/` directory, with the first `# ` heading of its
`AGENTS.md` as the meaning (the directory name when it has none); `intent` builds `clear` and `unclear` after the
intent rule of `core/skills/fgos-clarifying/SKILL.md`. The four row kinds build the value fact sets of a work item:
`row-mission` `project`, `workflow`, `self`; `row-tier` `ship-faster`, `release-humans`, `dod`, `polish`;
`row-effort` `S`, `M`, `L`; `row-risk` `low`, `medium`, `high`. The component does not depend on the work-item
crate; a test of the host pins these ids to the value model's. A kind without a builder must be asked with options.

## 6. The decision record

Event types `choice.answered` and `choice.settled`, domain `choice`, scope `project`, `sealOnWrite: false`,
registered by the consumer `choice` of `packages/event-store/contracts/consumers.v1.json` with contract
`packages/choice/contracts/event-streams.v1.json`, on the `project` stream. `project` scope because the trust
measurement reads every machine's records. The decision id is `<origin>:<seq>` of the answered event, minted by the
store.

- `choice.answered`, exactly one per call, whatever the outcomes: `job`, `adapter`, `latencyMs`, `stateHash` (the
  first 16 hex digits of the SHA-256 of the clipped state's JSON), and per question id `kind`, `outcome`
  (`chose`, `unsure`, `no-decision`), `choice` (option id), `pTop`, `margin`, `reason`. It never holds the state, an
  option meaning, an instruction or a secret.
- `choice.settled`: `decisionId`, `questionId`, `pick` (the caller's final pick), `by`. Refused unless the answered
  record and that question exist. Comparing the final pick with the model's choice is what later measures trust.

## 7. The Clef adapter

Crate `fgos-choice-clef` (`packages/choice/clef`), the first `ChoiceModel`: Cloudflare Workers AI, model `clef-flash`
(`clef` is the careful one, a config value), in the wire shape of the owner's multica patch 0007.

**Wire.** `POST {baseUrl}/accounts/{account}/ai/run/@cf/cloudflare/{model}` with `Authorization: Bearer <token>` and body
`{model, state, questions: {id: {type: "choice", instructions, criteria: {key: meaning}}}}`. The answer is
`{success, result: {answers: {id: {type, choice, probabilities}}}}`; the use case validates it (section 3).

**Safety rules.**

- Off unless both values resolve and the account id is 32 hex digits (lower-cased for the URL) and the token is not empty.
- No redirect is followed: a 3xx is `http-3xx` and the token is never replayed elsewhere.
- A status other than 200 is `http-<status>` and the body is never read (an error body can echo the request).
- The call ends at `choice.clef.timeoutMs` (`timeout`); any other transport failure is `unreachable`; an answer that
  is not the wire shape, or has `success: false`, is `malformed`.
- Neither value reaches a log, an error or `Debug`.

**Secrets.** The two values are declared in `core/config-standard/secrets.yaml` as `FGOS_CLEF_ACCOUNT_ID` and
`FGOS_CLEF_TOKEN`, `source: file`, `consumers: [clef]`, `redact: true`. The adapter reads them only through
`fgos_config::secrets_seam::resolve_for(root, name, "clef")`, the one seam where Config feeds Secrets, so the
resolver's own order applies unchanged (environment, project file, global file) and a resolve for any other consumer is
refused. No install level is assumed: the owner puts the values once in the global file or in a project file.

**Selection.** Capability `choice-model` and executor `clef` (`kind: tool`, `for: [choice-model]`, one `builtin` invocation, which the tool probe counts as always present) ship in
`core/config-standard/runner.yaml`; `fgos dispatch decide --for choice-model` names `clef`. Tuning keys:
`choice.clef.model` (`clef-flash`), `choice.clef.timeoutMs` (1500), `choice.clef.baseUrl`
(`https://api.cloudflare.com/client/v4`; global-only, a local address is for tests). The host reads them and passes
them in; the adapter reads no config.

**Live eval.** `cargo test -p fgos-choice-clef --test live_eval -- --ignored --nocapture`, run where the two values are
in a secrets source. It reads backlog rows whose `domain` fact is set through `fgos backlog` (`FGOS_BIN` names the
binary, `FGOS_CHOICE_EVAL_LIMIT` caps the rows, default 40), asks `domain` of each title at threshold 0.6 and prints
right, wrong and silent counts. With either value found nowhere it panics naming the places searched and no value.

## 8. Verbs, config keys and doctor row

**Verbs** (`apps/fgos/src/wiring/choose.rs`, the composition root; the use case and both adapters know nothing of
the host):

- `choose --job <name> --text <text> --kind <kind>... [--json]` asks each kind about the text (the question id
  is the kind) and prints the answered record: `{decisionId, answers: {<kind>: outcome}}`. The text and the
  state sent to the model are clipped; the log record holds no question text. With no model configured it still
  appends one record, every kind `no-decision (off)`.
- `choose settle <decisionId> --question <kind> --pick <option id> --by <role>` appends `choice.settled`.
- Neither verb takes a file or stdin. A forwarded head argv carries no stdin, and a path a head names is the head's
  own, so the host must not open it (the text would reach the model provider).
- The adapter is the executor `fgos dispatch decide --for choice-model` names (`clef`); no executor, an unknown one,
  or a missing secret gives `off`.
- The secretary persona holds `choose` and `choose settle` as allowed rows of
  `packages/session-host/contracts/head-permissions.v1.json`. Other personas have no row and are asked.
- `session start` of a head whose item names no domain asks `domain` of the item's title and text, and sets the
  domain fact only on a `chose` answer; any other answer leaves the item as it was (an unsure or failed call keeps the caller's behaviour).

**Config keys.** `choice.clef.model`, `choice.clef.timeoutMs`, `choice.clef.baseUrl` (section 7); no other.

**Doctor row.** `choice-model-configured` (owner `rust:choice`, pointer): ok when both secrets resolve, a
`warning:` naming the unresolved declared secrets otherwise; it never fails because the model is off by default.

## 9. Decision history

Settled in `plans/discussions/ds-hdz2aqwonh-one-decision-component/DISCUSSION.md` and recorded here:

- **One verb.** One verb, `choose`, for fixed-option judgments; a new Rust component.
- **Hexagonal core.** A hexagonal core with a `ChoiceModel` port; the adapter is selected by config through `bind()`; one
  append-only record per call in the Event Store.
- **Unsure keeps behaviour.** Every unsure or failed call keeps the caller's present behaviour; the live session is not an adapter.
- **First adapter.** The first adapter is Clef on Workers AI, `clef-flash`.
- **First callers.** The first two callers are `fgos-clarifying` (`domain` and `intent`) and the head start for an item with
  no domain.
- **Kinds are data.** Kinds are data: shared kinds in core, a domain's kinds in its registry.
- **Secrets.** The adapter reads its two values only through the secrets component, with one named consumer.

Planner decisions of the plan (log stream, secret install level, kinds location, config keys, doctor row) are in
`plans/261220-2314-one-decision-component-choose/plan.md` Outcome table.

Settled in plan `261222-1138-value-facts-intake-discover` (2026-12-22):

- **Built-in options.** The four row kinds own their options (section 5), so `choose --kind row-mission` and the
  others ask them directly. No caller has to build the options itself.
- **`options-missing`.** A question that ends with no options answers `NoDecision{options-missing}`, not `malformed`,
  so a caller can tell a missing option set from a bad model answer.
- **Settle measure.** The model is a prior and the skill's own judgment is final. At intake, when the judgment differs
  from the model's pick, or is made after `unsure`, the skill records it with `choose settle`. These records, set
  against the answered records, measure the model. An agreement leaves no settle record.
- **No caller for `row-effort` and `row-risk`.** For now nothing asks them: effort and risk are judged from discover's
  evidence and the model is not asked (`docs/platform/work-state/spec.md`, decision history). The two kinds and their
  options stay.
