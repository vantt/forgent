# Phase 3d: Node and Rust answers of the four Workflow doctor rows

Recorded 2026-12-15 before the Node bodies were deleted. Node: the bodies in `src/setup/{registrations,seat-binding-checks,blind-steps-proven-pools}.mjs` at `d73097b10a`, called through `DOCTOR_CHECKS` under `scripts/run-tests.mjs`. Rust: `npm run fgos:dev -- doctor --json` with the four rows listed `inRust`. Same machine, same HOME and PATH.

| Project | Row | passed equal | message equal |
|---|---|---|---|
| this repo (main checkout as project root) | runner-patterns-config | yes | yes |
| this repo | workflow-capabilities-configured | yes | yes |
| this repo | seat-binding-dry-bind | yes | yes (62 seats of 27 units, posture coverage, 10 info lines) |
| this repo | blind-steps-use-proven-pools | yes | yes (7 blind units) |
| fixture (two identical custom patterns, `code:fix` minCheckers without red-team, a project blind unit and an activity naming an unknown pattern) | runner-patterns-config | yes | yes (info + three hints) |
| fixture | workflow-capabilities-configured | yes | yes |
| fixture | seat-binding-dry-bind | yes | yes (fails on the unknown activity pattern) |
| fixture | blind-steps-use-proven-pools | yes | yes (8 blind units) |

Differences by design, not seen on either project: a dry bind the route refuses is worded `seat-binding dry-bind: <reason>` (Node put the host binary path in front); the blind row's fix names `BLIND_PROVEN_PAIRS` in `apps/fgos/src/wiring/doctor/workflow.rs`; a blind candidate with no provider family reads as unproven with family `undefined` (Node threw on `toLowerCase` and said "could not be evaluated").

Retired Node tests and their owners (one proof):

- `test/setup/seat-binding-dry-bind.test.mjs` -> `apps/fgos/src/wiring/doctor/workflow.rs` tests (the row's cases); the two cases that asked the route directly (`simulateUnitBindings` pool order, a given collaboration) -> `packages/execution/engine/tests/planning.rs` dryBind vectors and `seat_binding::tests::a_dry_bind_takes_a_collaboration_given_or_resolves_a_project_declared_pattern_from_the_unit`; the registry case is the registry check in `doctor/mod.rs`.
- `test/setup/blind-steps-proven-pools-check.test.mjs` -> `workflow.rs` blind tests.
- `test/setup/yaml-parse-failures.test.mjs` (all but the CLI case) -> `workflow.rs` `an_unparsable_definition_...` and `a_self_referencing_definition_...`.
- `test/setup/registrations.test.mjs` runner-patterns cases -> `apps/fgos/src/wiring/doctor/execution.rs` `patterns::tests`. The case that removed origins from the config door by monkeypatching is not ported: attribution without an origin is `attributed_message`'s answer (`None`), owned by the execution crate; the malformed legacy JSON case had injected a finding the config check never gives, and the Rust test asserts the real answer (the door's `config-parse ... (syntax-error)` refusal).
- `test/setup/checks-doctor-config.test.mjs` capability cases -> `workflow.rs` `a_capability_is_a_label_unless_...`.

Left for the Execution seam shrink (3k): `detectRetiredPatternKeys`, `formatRetiredKeySentence`, `checkCatalog`, `validateRunnerLoopsShape`, `attributeRunnerConfigError` in `src/native/execution-door.mjs` and their addon entries have no production Node caller left.
