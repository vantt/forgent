# Phase 8: Model: exceptions removed, herdr-transport row corrected

Parked: waits for plan 261201-1206 (decision kinds retired) to be done, because it rewrites components.yaml and test/architecture.test.mjs; lifts: 261201-1206-component-authority-decision-kinds-and-rendered-prose

Capability: `code:implement`. Wave 3, after phases 1-7. Rows: `p-5tpnkvzorq`, the exception parts of
`p-fzuhplcgan`, `p-4vrkzdsrop`, `p-mlfz6seyx3`, `p-n22bigucgp`; scan defect D-T1-2.

## Inputs

- `plan.md` Outcome 8, criterion 9.
- The phase reports of phases 1-5 (whether the config provider module and the identity directory module still call
  Git).
- `packages/component-authority/model/components.yaml` as `261201-1206` left it: the config, identity, holder-lock and
  herdr-transport rows and their exceptions.
- `packages/component-authority/model/doors/global-fgos-directory.yaml` (the debt line for the losing home rule).
- `test/architecture.test.mjs` (the held-file list and the report-only hexagon output) as 1206 left it.
- `docs/platform/herdr-web-dashboard/spec.md` (retired), `packages/herdr-fgos-common/rust/`, and its users
  `herdr-dashboard/` and `apps/fgos-gateway`; `docs/platform/component-authority/spec.md` (how `declare update` works).

## Files it may write

`packages/component-authority/model/components.yaml`,
`packages/component-authority/model/doors/global-fgos-directory.yaml`, `test/architecture.test.mjs`, and its report.

## Steps

1. Remove the `T2-workspace` exceptions on the config, identity and herdr crate roots. Where a phase report says a
   module still calls Git, give that module (not the root) a named exception with its reason.
2. Remove the held exceptions of `src/config/facade.mjs`, `src/identity/directory-store.mjs` and
   `src/holder-lock/hot-guard.mjs`, and their held entries in `test/architecture.test.mjs`.
3. Drop the losing home rule's debt from `global-fgos-directory.yaml`.
4. Correct the `herdr-transport` row through `fgos authority declare` (update): its meaning, `owns`, summary and
   `spec` say what the crate does (a work-dashboard reader over `fgos` JSON verbs, used by `herdr-dashboard` and the
   gateway). Point `spec` at a live document; if none exists, point at the gateway spec section that covers it and
   say so in the report. Folding the row away is out of scope; open a row through the secretary if it should go.
5. Run `node --test test/architecture.test.mjs` and record the hexagon report for the four components.

## Verify

`node --test test/architecture.test.mjs` and `cargo test -p fgos-component-authority` pass; `cargo test -p fgos
--test authority` passes. Pass condition: criterion 9.

## Rollback

Revert the phase's merge commit; the exceptions come back and the code still satisfies them.
