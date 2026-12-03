# Phase 4: The workflow model row says what the code is

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-5 phase 8 (`261204-0028`) has landed; it shares `packages/component-authority/model/components.yaml` and `packages/component-authority/model/layers.yaml`.

Capability: `code:implement`. Wave 2, after phases 1-3. The lead lifts it, with a land that sets the row to `ready`,
once tier-5 phase 8 has landed. Row: `p-5w4uk2axh5` (model part); scan defect D3 (text).

## Inputs

- `plan.md` Outcome 4, criterion 5; phases 1-3 reports.
- `components.yaml` workflow row (near 546): `paths` is only `src/workflow/`; the held exception for
  `src/workflow/admission-peer.mjs` (near 573, "held at use-case … under owner answer q-rvwbfgqkyh (A)"). The file is
  29 lines: it serves the case admission port over the native execution door and process streams, "no logic of its
  own", which is the component's default `infra`.
- `layers.yaml:50-51` `T6-workflow` meaning is "Workflow".
- `docs/platform/component-boundary.md:1093` calls `src/runner/dispatch/operation-choice.mjs` retired and deleted;
  `:1145` says it lives under dispatch. It is live at `src/runner/operation-choice.mjs`.
- `docs/platform/workflow/spec.md:10` Implementation line (still true; add the tested-digest change of phase 2).

## Files it may write

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/layers.yaml`,
`docs/platform/component-boundary.md`, `docs/platform/workflow/spec.md`, and its report.

## Steps

1. Remove the `admission-peer.mjs` exception (it is an adapter, `infra` by default) and add `docs/platform/workflow/`
   to workflow's paths. Use `fgos authority declare update` where it serves.
2. Name the component in `T6-workflow`'s meaning.
3. Fix the two `component-boundary.md` lines to the live path; note in the workflow spec that the receipt copies the
   tested digest.

## Verify

`node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
