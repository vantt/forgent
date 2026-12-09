# Phase 5 report: declare rules and field procedure

## Reproduction (backlog p-5t2dc4k7va)
The row's Notes command needs a JSON request on stdin (`{"root":"<worktree>"}`). With the activated host (`.fgos/installation/bin/fgos`), `internal context-engine check --protocol 1 --paths core/instructions/design-principles.md` answers `ok` on the branch model. Adding one line `surprise: x` to a `components.yaml` row makes the same call fail: `model file invalid: ... component "packaging-distribution": unknown field "surprise" (not a declared layering)`. So the real cause is the activated host's strict parser reading a model that carries a field it does not know; the two-step order (parser, release and activate, then rows and rule units) is the real fix. The change was reverted (`git checkout`), nothing left in the tree.

## Changes
- `model.rs`: `check_exceptions_off_subcomponent_paths` (refuses, covers both directions: exception on the parent over a subcomponent's paths, and a new subcomponent over the parent's exception), `split_candidate_warnings`; unknown-field message now names `docs/platform/component-authority/spec.md` section 3.3; `an_unknown_field_is_refused` extended to assert the pointer.
- `declare.rs`: `check_component` calls the refusal and returns the warnings; `Declared.warnings`; two tests beside `owns-nothing` (refusal in both orders; warning, and no warning for an exception holding no contract path).
- `apps/fgos/src/wiring/authority.rs` (one line, outside the file list but needed for "in the declare answer"): `declared.warnings` in the answer.
- Spec: section 2.2 paragraph, section 3.2 check bullet, new section 3.3 (two-step order and reproduction), decision-history entry. Changelog `changelog.d/component-authority-declare-rules.md`.
- Model rows: none broke the refusal; `components.yaml` untouched; `authority render --check` reports no drift.

## Measures
`cargo test -p fgos-component-authority` green; `cargo test -p fgos --test authority_check` green (6); `authority check --all --json`: ok, 588 violations, 0 problems; `authority render --check`: no drift.

## Proposed backlog rows (not run)
1. Title: Split the work-state mutation door from the rest of work-state. Problem: `work-state` keeps `src/state/store.mjs` as a path exception though it provides contract CTR002 there; the declare door now flags it `split-candidate`. Benefit: the part that owns a contract becomes a subcomponent with its own layering values, and the exception line goes away.
2. Title: Split the runner loop from the runner component. Problem: `runner` keeps `src/runner/loop.mjs` as a path exception while providing CTR003 there (flagged `split-candidate`). Benefit: loop gets its own row (orchestrator ring) instead of a departure on a mixed component.
