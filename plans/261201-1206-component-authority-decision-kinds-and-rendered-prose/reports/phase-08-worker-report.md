feat(component-authority): render the four layerings into architecture-map and correct the prose

## Files changed

- `packages/component-authority/rust/src/render.rs`: new view `architecture-map-layerings` (one section per layering: question heading, meaning, Mermaid value-order diagram, values with meaning and up to three live example components with their `summary`, "distinct from" line, one fixed sentence per rule kind); a unit test on the small seed model; the seed now carries the new markers.
- `docs/platform/architecture-map.md`: §3 replaced by a short hand-written head plus the generated block (rendered); §2 "layer" wording changed to "view".
- `docs/platform/component-boundary.md`: §4 states module = packaging unit, component = ownership unit, every module in one component, "layer" never alone; the "component/module" row and the update-rule bullet reworded.
- `docs/platform/vision.md`: §6 Known gaps closes the Work/Domain order gap (stack puts `T8-delivery` above `T7-domain`) and rewords the hexagon `domain` gap; the related-anchors row points at the four layerings.
- `docs/reading-map.md`: reading path `reading-map.md` → `architecture-map.md` → `component-boundary.md` → component spec, and `fgos authority locate` for one file.

## Verify

- `cargo test -p fgos-component-authority`: 57 + 28 passed, 0 failed.
- `cargo run -p fgos -- authority render --check --dir <worktree>` (npm blocked): `drift: []`.
- `node --test test/scripts/check-decision-citation-drift.test.mjs test/scripts/doc-health.test.mjs`: 38 pass, 0 fail.
- `rg -n "\btier [0-9]|\blayer\b"` on the two pages: no `tier N`. Remaining `layer` hits are the retained legacy Advisory text (proper names such as "Domain Components And Extension Layer", the old responsibility chain) plus the quoted word in the new §4 sentence. Cleaning the Advisory text is the separate backlog row for the page cleanup, not this phase.

## Notes

- rustfmt could not run; code was written in rustfmt style by hand.
- The rendered text includes `layers.yaml` sentences as written (for example "ports declared by inner layers" under hexagon `infra`); changing them is a model edit outside this phase's write scope.
