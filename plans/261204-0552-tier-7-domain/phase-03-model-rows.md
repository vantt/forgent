# Phase 3: The T7 model rows say what the code is

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-6 phase 4 (`261204-0149`, "The workflow model row says what the code is") has landed; it shares `components.yaml`, `layers.yaml` and `docs/platform/component-boundary.md`.

Capability: `code:implement`. Wave 2, after phases 1 and 2. The lead lifts it, with a land that sets the row to
`ready`, once tier-6 phase 4 has landed. Scan `scan-tier-7.md` "Model gaps".

## Inputs

- `plan.md` Outcome 4, criterion 5; phases 1-2 reports.
- `packages/component-authority/model/components.yaml`: `domain-components` (near 1569, `domains/`),
  `domain-registry-loader` (near 1589, `paths: []`, hexagon `infra`), `coding-domain` (near 1613, `domains/coding/`),
  `group-thinking` (near 1639, `.agents/skills/fgos-group-thinking/`); work-state's exception for
  `src/state/domain-registry.mjs` (near 682: hexagon `kernel`, ring none, stack `T7-domain`).
- Ownership is longest path prefix (`test/architecture.test.mjs:40-56`); coverage roots (`layers.yaml` near 132)
  exclude `core/` and `.agents/`.
- `layers.yaml:48-49` `T7-domain` meaning.
- `contracts.yaml:1716` `domain-registry/definition-load` (provider `domain-registry-loader`, consumers runner,
  workflow, coding-domain, domain-components; status planned).
- `docs/platform/component-boundary.md` §10 (near 629) and §14 (near 874), the text the T7 rows cite.
- `scripts/build-domain-registry.mjs` (writes the compiled registry; in no component's paths today).

## Files it may write

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/layers.yaml`,
`packages/component-authority/model/contracts.yaml`, `test/architecture.test.mjs`,
`docs/platform/component-boundary.md`, and its report.

## Steps

1. Give `domain-registry-loader` the paths `src/state/domain-registry.mjs` and `scripts/build-domain-registry.mjs`;
   remove work-state's exception for `domain-registry.mjs`; set the row's hexagon to what the files are (the module
   reads compiled files: settle `kernel` vs `infra` against the hexagon rule and record why). Use `fgos authority
   declare update` where it serves.
2. Point `group-thinking` at `core/skills/fgos-group-thinking/` (the source); if the coverage roots must name `core/`
   for that path to count, say so in the report instead of widening the roots silently.
3. Give `coding-domain` `parent: domain-components`.
4. In `definition-load`, make each consumer edge true: `workflow` (T6) and `runner` (T8) read the registry, so either
   the edge is legal (a lower tier consuming a T7 provider is upward and needs the reason recorded) or the consumer
   reads through the T0 domain door (`src/util/domain-dirs.mjs`) and the row says so. Record evidence paths.
5. Name the four components in `T7-domain`'s meaning; make §10 and §14 of `component-boundary.md` match.
6. Change `test/architecture.test.mjs` only where a fixture names the old paths.

## Verify

`node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
