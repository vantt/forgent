# Phase 10 worker report (redone from the brief)

refactor(component-authority): retire decision kinds, components carry their own decision scope

The saved patch lived outside the sandbox and could not be read, so the phase was redone from the brief against current main.
`load_dir` refuses a `decision-kinds.yaml` file by name and needs nothing when it is absent. The earlier test
`a_model_without_decision_kinds_loads_with_none` became the refusal test. Nothing is staged or committed.

## Files changed

- Model: `model/decision-kinds.yaml` deleted. `components.yaml` now carries the nine kinds' canonical ids and aliases
  on the owning components, and `decisions:` on `agent-confinement`, `packaging-distribution`, `observe`, `runner`
  and `work-state`. `architecture-map` is an alias of `component-authority`. Rows `enduser-docs-authoring` and
  `enduser-docs-index` are deleted, and their ids and aliases moved onto `learning-docs-registry`.
- `contracts/model.v1.json`: `decisionKind` def removed.
- Rust: `model.rs`, `lib.rs`, `locate.rs`, `declare.rs`, `render.rs` and `tests/model_checks.rs`. `DecisionKind` is gone.
  `declare` lost `--kind decision-kind` and the owner-move path (`move_owner`, `plan`). `declare` accepts `decisions` on
  a component. `governance_holder_body` is one row per live or designed component with three columns:
  Scope, Read first (`spec`), Narrative home (`decisions` or `spec`).
- `apps/fgos/src/wiring/authority.rs` and `apps/fgos/tests/authority.rs`: `--plan` and `--move` flags removed.
  `--kind decision-kind` is refused, naming `component, door or contract`.
- `src/report/decision-index.mjs` and its test: the resolver reads `components` and maps id, canonical and every alias
  to `decisions ?? spec`. A new case resolves an old kind alias.
- `scripts/plan-contract-check.mjs` and its test: `DECLARE_KINDS` is `component|door|contract`, and the model id list drops `decisionKinds`.
- Prose: principle 7 in `design-principles.md`, `ready-plan-runs-unattended.md`, `plan-contract.md`, `fgos-shaping`
  and `fgos-coding-implement` SKILL.md, and `docs/platform/README.md`.
- Rendered blocks, regenerated with `authority render` against this worktree: `README.md`, `architecture-map.md`,
  `component-boundary.md`, `governance.md` and `system-overview/spec.md`.

## Verify

- `cargo test -p fgos-component-authority`: green (55 unit, 28 model checks).
- `cargo test -p fgos --test authority`: green (7 passed).
- `node --test test/report/decision-index.test.mjs test/scripts/plan-contract-check.test.mjs`: green.
- `node --test test/architecture.test.mjs`: **not run to completion**. It needs `FGOS_HOST_BIN` and the sandbox refuses setting it.
  The file has no decision-kind references.
- `authority render --check`: no drift, run through `cargo run -p fgos -- ... --dir <this worktree>` because `npm` needs approval.
- The `rg` check prints only the refusal in `model.rs`, its test, and one assertion in a `declare.rs` test that a new
  model writes no such file.
- Not done: the `fgos decision-index` before/after diff of the scope column, which needs the host binary env.
- `npm run build:skills` was not run (npm blocked). The land regenerates projections.

## Needs writes outside scope

- `src/cli/command-registry.mjs` (lines ~545-590) and `packages/host-runtime/contracts/command-manifest.json`
  (~980-1091): the `authority declare` help still names `decision-kind`, `--plan` and `--move`.
- `docs/platform/component-authority/spec.md`: 16 mentions of decision kinds.
- `test/cli/fgos-decision-kind.test.mjs`, `test/suite-baseline.json`: not inspected.
