---
contract: plan-v1
title: "One decision component: choose, its ChoiceModel port, the Clef adapter and the first two callers"
status: draft
priority: P2
blockedBy: []
base: 7d1b4e2acc26f6682acdef8c87aa91cc50d77abc
footprint:
  - plans/261220-2314-one-decision-component-choose/**
  - packages/choice/**
  - Cargo.toml
  - Cargo.lock
  - package.json
  - core/choice/**
  - packages/event-store/contracts/consumers.v1.json
  - packages/component-authority/model/**
  - docs/platform/choice/**
  - docs/reading-map.md
  - packages/config/rust/src/secrets_seam.rs
  - packages/config/rust/tests/**
  - core/config-standard/choice.yaml
  - core/config-schema/choice.schema.yaml
  - core/config-standard/secrets.yaml
  - core/config-standard/runner.yaml
  - apps/fgos/**
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/rust/src/catalog.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - core/skills/fgos-clarifying/SKILL.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - packages/git/contracts/mutation-census.v1.json
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - docs/platform/component-boundary.md
  - docs/platform/README.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/architecture-map.md
  - changelog.d/261220-2314-choose-one-decision-component.md
source:
  - plans/discussions/ds-hdz2aqwonh-one-decision-component/DISCUSSION.md
  - p-ufct7fpugf
created: 2026-12-20
---

# One decision component: `choose`, its `ChoiceModel` port, the Clef adapter and the first two callers

Mode: standard (one new component, three sequential phases, no locked law touched).

## Outcome

fgOS has one verb, `choose`, for judgments that pick one option from a small closed set. It is a new Rust component
(`packages/choice/`) with a hexagonal core: request and answer types, short keys, text clipping, answer validation,
`p_top`/`margin`, a per-kind threshold that gives `Chose`, `Unsure` or `NoDecision{reason}`, and one append-only
decision record per call in the Event Store (ODC-D1, ODC-D2). Behind the `ChoiceModel` port sits the Clef adapter
(Cloudflare Workers AI, `clef-flash`), which reads multica's account id and token only through `packages/secrets`
(ODC-D4, ODC-D7) and is selected by config through the existing `bind()` door as the tool executor of capability
`choice-model`. Two callers use it (ODC-D5): `fgos-clarifying` asks `domain` and `intent` in one call at secretary
intake, and a head started for an item with no domain asks `domain` and gets a domain fact only from a sure answer.
Every unsure or failed call keeps today's behaviour (ODC-D3); the caller's final pick is appended against the
model's record, which is what later measures whether the model can be trusted further.

Planner decisions on the five points the discussion left open (§7 "Left to the planner"):

| Point | Decision | Why |
|---|---|---|
| Log stream | Event types `choice.answered` and `choice.settled`, scope `project`, `sealOnWrite: false`, registered by a new consumer `choice` in `packages/event-store/contracts/consumers.v1.json` with contract `packages/choice/contracts/event-streams.v1.json` | L1/L3: a log is JSONL truth in the store, not a file of our own; `project` because the trust measurement reads every machine's records (event-store spec §7 rule 2). Same wiring set as `mailbox` (`89743bb9e9`) |
| Secret install level | No assumption. Two declarations `FGOS_CLEF_ACCOUNT_ID` and `FGOS_CLEF_TOKEN` (consumer `clef` only) ship in `core/config-standard/secrets.yaml`; the value is found by the resolver's existing order, environment, then project file, then global file (`packages/secrets/rust/src/resolver.rs` `Origin::DEFAULT_ORDER`, secrets spec §5.2) | The resolver already serves both levels; the owner puts the values once in the global file (one machine, every project) or in a project file, and fgOS reads whichever holds them. No secrets default is changed (RUL104) |
| Shared kinds location | `core/choice/kinds.yaml` holds the shared kinds `domain` and `intent`; a domain kind goes under `choiceKinds:` in `domains/<domain>/registry.yaml` | ODC-D6 (shared kinds in core, domain kinds in the domain's registry) |
| Config keys | Adapter choice: capability `choice-model` in `runner.capabilities` and a `kind: tool` executor `clef` with `for: [choice-model]` in `core/config-standard/runner.yaml`, resolved by `fgos dispatch decide --for choice-model` (one binder, L10). Adapter tuning: new section `choice` (`choice.clef.model` default `clef-flash`, `choice.clef.timeoutMs` default 1500, `choice.clef.baseUrl` default `https://api.cloudflare.com/client/v4`). Per-kind switch and threshold: the kind's own `enabled` and `threshold` (ODC-D6) | Selection stays in the existing door (ODC-D2 "through `bind()`"); tuning keys register in `core/config-standard` + `core/config-schema` (install gate) |
| Doctor row | `choice-model-configured`, owner `rust:choice`: warns when the capability has no executor, or when either Clef secret resolves from no source (naming the places searched, never a value); never fails | Install gate: a new runtime dependency gets a doctor row; the discussion asked warn-only |

## Acceptance criteria

1. [core] `choose` and the `ChoiceModel` port exist as ODC-D1/D2 specify; `cargo test -p fgos-choice` proves, over
   a fake adapter, that validation rejects each malformed answer class (choice not offered, probability over a key
   not offered, a value outside 0..1 or NaN, sum off 1 by more than 0.1, choice not the top), that the threshold
   gives `Chose` above and `Unsure` (with the runner-up) below, and that every failure (off, timeout, unreachable,
   HTTP error, malformed) gives `NoDecision{reason}`. Phase 1.
2. [core] The Clef adapter calls Workers AI with multica's wire shape (`POST {baseUrl}/accounts/{account}/ai/run/@cf/cloudflare/{model}`,
   body `{model, state, questions{id: {type: "choice", instructions, criteria}}}`), follows no redirect, never reads
   an error body, times out at `choice.clef.timeoutMs`, and reads its two values only through the secrets seam with
   `clef` as the only consumer; `cargo test -p fgos-choice-clef` covers success, timeout, HTTP error and malformed
   answer against a local fake server, and a resolve for another consumer is refused. Phase 2.
3. [core] Every call appends exactly one `choice.answered` record (job, kind per question, adapter, outcome, choice,
   `p_top`, `margin`, latency, state hash) whose payload holds no state text, no option meaning and no secret; a
   `choice.settled` record (decision id, question id, final pick, by whom) can be appended against it with
   `fgos choose settle`. Proved in `packages/choice/rust/tests/` (record shape, no text) and `apps/fgos/tests/choose_verb.rs`
   (settle wiring). Phases 1 and 3.
4. [core] `fgos-clarifying` (`core/skills/fgos-clarifying/SKILL.md`) asks `domain` and `intent` in one
   `fgos choose` call, uses a `Chose` answer, keeps today's prose judgment on `Unsure` or `NoDecision`, and settles
   its final pick; its rewrite of title/description and its question writing stay with the session. Phase 3.
5. [core] A head started for an item with no domain gets a `domain` fact from a `Chose` answer and none otherwise
   (`apps/fgos/src/wiring/head_session/start.rs` near line 126); proved by the head-start vectors with a fake model
   answering sure, unsure and off. Phase 3.
6. [debt-ok] Kinds `domain` and `intent` are declared as data in `core/choice/kinds.yaml` (ODC-D6), and a test
   fixture kind declared under `choiceKinds:` of a fixture domain registry is asked through `choose` with
   caller-passed options and no code change. Phase 1.
7. [core][live-proof: owner] An opt-in live eval, `cargo test -p fgos-choice-clef --test live_eval -- --ignored`,
   runs `domain` over backlog rows whose domain fact is known and reports right / wrong / silent at threshold 0.6;
   it runs only where the owner has put the two values in a secrets source, and fails loudly (never passes empty)
   when they resolve from nowhere. Phase 2 builds it; the owner runs it.

## Non-goals

- The `judge-ambiguity` pre-screen, a workflow-choice kind, a Jev adapter (later topics, discussion hand-off block).
- Deterministic choices already in code (`bind`, risk and slice-kind path rules) and judgments needing investigation
  or design (R7).
- The live session as an adapter behind the port (ODC-D3): it stays on the caller's side.
- Any change to the secrets resolver order, a default `secrets.globalFile`, or a `fgos secrets` verb.
- Using `clef` (careful) for any kind: both first kinds use `clef-flash`; `choice.clef.model` makes it config.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Choice component: `choose` use case, `ChoiceModel` and `DecisionLog` ports, validation, threshold, kinds loader, per-kind option builders | declare: component choice | `fgos coding authority locate` finds no owner (best `agent-context-engine`, score 3, meaning only). Approved by q-3dnydxhnaf (B) and discussion:ds-hdz2aqwonh#ODC-D2. stack=T3-event, hexagon=use-case, orchestration-ring=none, domain-scope=core; paths `packages/choice/`, `core/choice/`; hexagon exception infra for `packages/choice/clef/` and the event-log adapter. uses: packages/event-store/rust, packages/config/rust, packages/secrets/rust |
| Decision log types `choice.answered`, `choice.settled` | event-store | Registered consumer `choice`; the store's existing append (masked) is the writer, no second log mechanism |
| Secret resolve for one named consumer, `resolve_for(root, name, consumer)` | config | Extends `packages/config/rust/src/secrets_seam.rs`, the one seam where Config feeds Secrets; today it only builds the redaction set |
| Adapter selection for capability `choice-model` | execution-core | Reuses `fgos dispatch decide --for` / `bind()` and tool executors (`kind: tool`, `for:`); survivor: execution-core; retired: nothing |
| Verb `fgos choose` and `fgos choose settle` | host-surface | Composition root in `apps/fgos/src/wiring/choose.rs`: binds the adapter, builds the event-log adapter, calls the use case |
| Head-start domain fact from a sure `domain` answer | session-host | A new `StartPorts` method; the head-start code stays the one place that writes the `domain` fact |
| Doctor row `choice-model-configured` | packaging-distribution | One row in `doctor-registry.v1.json`, judged by `rust:choice` |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Choice core, kinds and decision log](phase-01-choice-core-kinds-and-log.md) | - | packages/choice/rust/**, Cargo.toml, Cargo.lock, packages/choice/contracts/**, core/choice/**, packages/event-store/contracts/consumers.v1.json, package.json, packages/component-authority/model/**, docs/platform/choice/**, docs/reading-map.md | draft |
| 2 | [Clef adapter, secrets seam, config and live eval](phase-02-clef-adapter-secrets-config.md) | 1 | packages/choice/clef/**, packages/config/rust/src/secrets_seam.rs, packages/config/rust/tests/**, core/config-standard/choice.yaml, core/config-schema/choice.schema.yaml, core/config-standard/secrets.yaml, core/config-standard/runner.yaml, docs/platform/choice/spec.md | draft |
| 3 | [Host verb, the two callers and the doctor row](phase-03-host-verb-callers-doctor.md) | 2 | apps/fgos/**, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/rust/src/catalog.rs, packages/session-host/contracts/head-permissions.v1.json, packages/distribution/contracts/doctor-registry.v1.json, core/skills/fgos-clarifying/SKILL.md, changelog.d/261220-2314-choose-one-decision-component.md | draft |

`Cargo.toml` and `Cargo.lock` are written by every phase (a new crate or dependency each time); the phases are
sequential, so there is one writer at a time. The generated files of `verify.regenerate` (skills renders, the
authority render, the mutation census) are rebuilt by the pre-land verification, never hand-edited.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| declare the new component (phase 1) | fgos coding authority declare --kind component --row plans/261220-2314-one-decision-component-choose/authority-row.json --approved-by discussion:ds-hdz2aqwonh#ODC-D2 | lead |
| phase verification after each phase | fgos coding test run --base <plan slug>/plan | lead |
| pre-land verification | fgos coding verify --base main | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land 261220-2314-one-decision-component-choose/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| New component `choice` declared in the authority model | q-3dnydxhnaf (answered B: "A plus a model judge now"; its scope allows declaring one new judge component) |
| New outside service and API key path (Clef on Workers AI, two secret declarations with consumer `clef`) | q-3dnydxhnaf (answered B; owner chose Clef and token reuse in the discussion, ODC-D4, ODC-D7) |
| New head grant: the secretary may run `fgos choose` and `fgos choose settle` (the `fgos-clarifying` caller) | q-3dnydxhnaf (answered B), with the caller fixed by owner-approved ODC-D5 |

### Split
Three sequential phases on one plan branch, each building on the crate the one before it adds (core, then the
adapter behind its port, then the host wiring that binds both); no phase can run before the API it calls exists, so
waves would add nothing. The whole change lands once at the end (agent-speed lens): nothing outside the worktree is
touched before land, and the reverse path is reverting the one land commit, after which the unregistered event types
are simply never written again.

## Owner questions

None. All three beyond-the-rule items are covered by the answered q-3dnydxhnaf and the settled discussion's
owner-approved decisions; the five open points are planner decisions recorded under Outcome.

## Outstanding questions

None

## Risks and rollback

| Risk | Level | Proof point (for validating) |
|---|---|---|
| Adding `choiceKinds:` to a domain `registry.yaml` could be refused by the domain registry loader (`npm run build:domains`, `domains/coding/compiled.json`) | medium | Phase 1 proves the fixture kind in a fixture registry only; validating checks whether the loader tolerates an unknown top-level key before any real registry gets one (none does in this plan) |
| `ureq` 3 (already in `Cargo.lock` through `ort`) used directly: redirect and timeout behaviour must match multica's rules | low | Phase 2 fake-server tests: a 302 to another host is not followed and the token is not replayed; a slow server ends at the timeout |
| A `project`-scope event per intake adds push volume to the event refs | low | One record per secretary intake and per domain-less head start; same order as questions |
| The secretary's cage may refuse the outbound HTTPS call from `fgos choose` | medium | Phase 3 runs `fgos can-i choose` for the secretary persona; a sandbox network refusal is a `NoDecision{reason: unreachable}` (fail open), recorded as friction, never a blocker |
| The head-start port calling a model adds up to 1.5 s to a head start without a domain | low | Bounded by `choice.clef.timeoutMs`; only items with no domain pay it |

Rollback: revert the plan's land commit on main. The event types then stop being written; records already appended
stay as inert history (no reader depends on them). The two secret declarations disappear with the revert; the
owner's values in a secrets file are untouched and harmless.
