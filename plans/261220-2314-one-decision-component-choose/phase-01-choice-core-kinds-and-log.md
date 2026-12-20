# Phase 1: Choice core, kinds and decision log

Capability: `code:implement`. Acceptance criteria 1, 3 (record half) and 6 of `plan.md`.

## Inputs

- `plans/discussions/ds-hdz2aqwonh-one-decision-component/DISCUSSION.md` §4 (ODC-D1, D2, D3, D6) and §6.
- `plans/261220-2314-one-decision-component-choose/plan.md` (Outcome table: log stream, kinds location).
- Port source (owner's own code): `/home/vantt/project/multica/vantt/patches/0007-triage-suggest.patch`, files
  `server/internal/triage/clef.go` (`validate`, `stateHash`, constants) and `clef_test.go` (malformed classes).
- Event Store registration pattern: commit `89743bb9e9` (mailbox stream contract) and
  `packages/event-store/contracts/consumers.v1.json`; append API `packages/event-store/rust/src/append.rs` (`append`,
  which masks declared secrets).
- Event Store spec `docs/platform/event-store/spec.md` §7 (scope rules).
- Component authority model `packages/component-authority/model/components.yaml` (row shape) and the row file
  `plans/261220-2314-one-decision-component-choose/authority-row.json`.
- `docs/platform/secrets/spec.md` (structure of a component spec to mirror).

## Files this phase may write

`packages/choice/rust/**`, `packages/choice/contracts/**`, `core/choice/**`, `packages/event-store/contracts/consumers.v1.json`,
`package.json` (the `files` list), `Cargo.toml` (workspace member), `Cargo.lock`, `packages/component-authority/model/**`
(through the declare verb only), `docs/platform/choice/**`, `docs/reading-map.md`.

## Steps

1. Write `docs/platform/choice/spec.md` first (a new area gets a spec before code): purpose, ODC-D1..D7 as the decision
   history, the request/answer types, the port, the kinds file shape, the two event types and their payloads, the
   config keys and doctor row of `plan.md`'s Outcome table, out of scope (R7). Follow the documentation write door
   (`fgos doc locate "fixed-option choice component"`, then request admission for the new spec as the door's fragment says).
   Add one line for it to `docs/reading-map.md`.
2. Create crate `packages/choice/rust` (package `fgos-choice`), add it to the root `Cargo.toml` members.
   Domain module: `ChooseRequest {job, state: serde_json::Value, questions: BTreeMap<id, Question{kind, instructions, options: BTreeMap<option id, meaning>}>}`;
   short keys `k1..kn` per question and the mapping back; clipping of each meaning and of every string in `state` to a
   fixed cap (name the cap in the spec); `validate` (the five malformed classes of criterion 1, sum tolerance 0.1,
   2..255 options); `p_top`, `margin`; `Outcome = Chose{choice, p_top, margin, probabilities, source} | Unsure{best, p_top, margin, probabilities, source} | NoDecision{reason}`
   with `reason` one of `off`, `timeout`, `unreachable`, `http-<status>`, `malformed`, `kind-disabled`, `kind-unknown`.
3. Ports: `ChoiceModel` (one method: keyed state and questions in, `{question id: {key: probability}}` or a
   `ModelError` with one of the reasons above out; plus `fn id(&self) -> &str` for `source`), and `DecisionLog`
   (`answered(record) -> decision id`, `settled(decision id, question id, pick, by)`).
   A fake `ChoiceModel` and an in-memory `DecisionLog` for tests live under `src/testing.rs` behind a `testing` feature.
4. Use case `choose(request, kinds, model: Option<&dyn ChoiceModel>, log: &dyn DecisionLog) -> Answered {decision_id, outcomes}`:
   unknown or disabled kind gives `NoDecision` for that question without calling the model; no model gives `off`;
   the threshold is the kind's `threshold`; exactly one `answered` record per call, whatever the outcome.
5. Kinds: `core/choice/kinds.yaml` declares `domain` and `intent` (name, instructions, threshold 0.6, enabled true);
   the loader merges it with `choiceKinds:` of every `domains/<name>/registry.yaml` (a domain kind name colliding with a
   shared one is refused, named). Option builders beside the kinds: `domain` reads every `domains/<name>/` directory and
   uses the first `# ` heading line of its `AGENTS.md` as the meaning (the directory name when it has none); `intent`
   returns `clear` and `unclear` with their meanings from `core/skills/fgos-clarifying/SKILL.md`'s intent rule.
   A question naming a kind with a builder may omit `options`; one naming a kind without a builder must carry them.
6. Event log adapter (hexagon infra inside the crate, `src/event_log.rs`): contract
   `packages/choice/contracts/event-streams.v1.json` with `choice.answered` and `choice.settled`, scope `project`,
   `sealOnWrite: false`; register consumer `choice` in `packages/event-store/contracts/consumers.v1.json`; add the
   contract to `package.json` `files`. The `answered` payload: `job`, `adapter`, `latencyMs`, `stateHash` (sha256 of the
   canonical state, first 16 hex), and per question `kind`, `outcome`, `choice` (option id), `pTop`, `margin`; never
   the state, an option meaning or a secret. Append through `fgos_event_store::append` (masked).
7. Declare the component: `fgos coding authority declare --kind component --row plans/261220-2314-one-decision-component-choose/authority-row.json --approved-by discussion:ds-hdz2aqwonh#ODC-D2`
   (the lead runs it; it checks the paths, so it runs after step 2 created them). Add the `infra` hexagon exceptions for
   `packages/choice/rust/src/event_log.rs` (and, in phase 2, `packages/choice/clef/`) with `--update` as the model asks.
8. Tests in `packages/choice/rust/tests/`: one file for validation and threshold over the fake (criterion 1), one for
   the record shape (an answered record carries no state text, no meaning, a fixed hash; one record per call,
   including on `NoDecision`), one for kinds (shared kinds load; a fixture domain registry under
   `tests/fixtures/domains/demo/registry.yaml` with `choiceKinds:` declares a kind that `choose` answers with
   caller-passed options; a collision is refused).

## Verify

`cargo test -p fgos-choice` green, then `fgos coding test run --base <plan slug>/plan` green, and
`fgos coding authority check --diff <plan slug>/plan` adds no violation.

## Rollback

Reset the plan branch to the commit before this phase (`git -C <plan worktree> reset --hard <commit before>`) and
re-run the declare only if the phase is redone; nothing outside the worktree was touched.
