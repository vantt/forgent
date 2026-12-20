# Phase 3: Host verb, the two callers and the doctor row

Capability: `code:implement`. Acceptance criteria 3 (settle wiring), 4 and 5 of `plan.md`.

## Inputs

- `plan.md` Outcome table and Authority map; phases 1 and 2 (`fgos-choice`, `fgos-choice-clef`).
- Wiring set of a native verb: commits `febe22b011` and `21690ed6e9` (`apps/fgos/src/main.rs`, `routing.rs`,
  `cli_projector.rs`, `wiring/mod.rs`, `packages/host-runtime/contracts/command-manifest.json`,
  `command-routes.json`, `packages/host-runtime/rust/src/catalog.rs`, a test under `apps/fgos/tests/`).
- Adapter selection: `apps/fgos/src/wiring/dispatch_decide.rs` and `packages/execution/rust/src/bind.rs` (what
  `fgos dispatch decide --for <capability>` answers for a tool executor).
- Head start: `apps/fgos/src/wiring/head_session/start.rs` (`StartPorts`, `head_start_request`, the domain fact near
  line 126, `HostStart`), `apps/fgos/src/wiring/head_session/vectors.rs`, `apps/fgos/src/wiring/head_relay.rs` (`Task`).
- Caller skill: `core/skills/fgos-clarifying/SKILL.md` (the domain and intent rules, lines 60-90).
- Head grants: `packages/session-host/contracts/head-permissions.v1.json` (the secretary persona's rules).
- Doctor: `packages/distribution/contracts/doctor-registry.v1.json` and `apps/fgos/src/wiring/doctor/`;
  `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` §3 (warn, never fail).

## Files this phase may write

`apps/fgos/**` (the files listed in plan.md's footprint), `packages/host-runtime/contracts/command-manifest.json`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/rust/src/catalog.rs`,
`packages/session-host/contracts/head-permissions.v1.json`, `packages/distribution/contracts/doctor-registry.v1.json`,
`core/skills/fgos-clarifying/SKILL.md`, `changelog.d/261220-2314-choose-one-decision-component.md`, `Cargo.lock`,
`docs/platform/choice/spec.md` (verbs section only). Generated skill renders are rebuilt by `npm run build:skills`,
never hand-edited.

## Steps

1. Composition root `apps/fgos/src/wiring/choose.rs`: resolve the adapter by asking the bind door for capability
   `choice-model` (the same function `fgos dispatch decide --for` calls); executor `clef` maps to
   `fgos_choice_clef::Clef::from_project(root)`, no executor or an unknown one gives no model (`NoDecision{off}`);
   build the event-log adapter; call `fgos_choice::choose`.
2. Verbs: `fgos choose --input <file|->` (one `ChooseRequest` JSON; prints `{decisionId, answers}` in the `fgos.v1`
   envelope) and `fgos choose settle <decisionId> --question <id> --pick <option id> --by <role>`. Wire them through
   `main.rs`, `routing.rs`, `cli_projector.rs`, `wiring/mod.rs`, the command manifest and routes, and help.
   Test `apps/fgos/tests/choose_verb.rs` with the fake model: answer, then settle, and the two records are read back.
3. Grant: in `head-permissions.v1.json`, the secretary persona allows `choose` and `choose settle`. Check with
   `fgos can-i choose` under the secretary persona; a network refusal inside the cage is a fail-open
   `NoDecision{unreachable}`, recorded as friction (`fgos friction record`), never a blocker.
4. Head start: add a `StartPorts` method `choose_domain(task) -> Option<String>`; `HostStart` asks `domain` with
   state `{title, description}` read from the bound item (data, never instructions) and returns the choice only on
   `Chose`, settling nothing (no caller pick exists); `place_head` uses it when `task.domain` is `None`.
   Extend the head-start vectors (`vectors.rs` `World`) with sure, unsure and off answers: only sure sets the fact.
5. Skill: in `core/skills/fgos-clarifying/SKILL.md`, the domain and intent rules start with one call,
   `fgos choose --input -` with job `secretary-intake`, state `{text}` and questions `domain` and `intent` (options
   left to the builders). A `Chose` answer is used as the verdict field; `Unsure` or `NoDecision` keeps today's prose
   judgment (and today's `domain: null` + `domainUnsure` path); either way the final pick is settled with
   `fgos choose settle`. The rewrite and question writing stay with the session. Run `npm run build:skills`.
6. Doctor row `choice-model-configured` (owner `rust:choice`, scope the project): warns when capability
   `choice-model` has no executor or either Clef secret resolves from no source, naming the places searched and
   never a value; never fails. Judge it in the host doctor wiring.
7. `changelog.d/261220-2314-choose-one-decision-component.md`: one `- Added:` bullet for `fgos choose` and the Clef
   adapter (off until the two secrets are set). Add the verbs section to `docs/platform/choice/spec.md`.

## Verify

`cargo test -p fgos` (the `choose_verb` and head-start tests) green, `npm run build:skills` leaves no diff after
commit, then `fgos coding test run --base <plan slug>/plan` green. Before land, the lead runs the plan's host steps:
`fgos coding verify --base main` and `fgos release check --worktree <plan worktree>` with `noNewRed`.

## Rollback

Reset the plan branch to the commit phase 2 ended on; nothing outside the worktree was touched.
