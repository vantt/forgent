# Phase 2: Places for the new pages and the component list

Capability: `code:implement`. Decisions: KD-D22, D24, D25. Criteria 1, 13.

## Inputs

- `packages/convention/contracts/convention.rules.v1.json` (rules `doc-spec-1`, `doc-spec-2`, `forbidden-areas`) and `packages/convention/rust/tests/golden.rs`.
- `docs/platform/governance.md` §2, §3, §5, §9; the sentence "no `areas` layer".
- `domains/coding/pack.yaml` (`planModel`), `packages/host-runtime/contracts/domain-pack.v1.json`, `packages/host-runtime/rust/src/packs.rs`.
- `domains/coding/rust/src/authority/verb.rs` and `model.rs`.

## Files

The footprint of row 2. `governance.md` has a generated block: edit outside it only.

## Steps

1. Convention: replace `forbidden-areas` by a rule that admits `docs/platform/areas/<area>.md`, one level, kind `spec-area`; add `docs/platform/<area>/topics/<topic>.md`, kind `spec-topic`; and `docs/views/<name>.md`, kind `view`, for views that do not ship. Anything
   deeper in either folder stays refused: there is no fourth layer (KD-D24). `areas` is never read as a component folder by the other rules.
2. `fgos coding authority model --components` prints the shape of `component-list.v1.json` (agree the shape with phase 1 before coding: id, parent, spec, paths). In a project with no model it answers an
   empty list and exit 0.
3. Pack file: new optional field `componentList`, the verb that prints the list. Add it to the contract, the reader and the coding pack. A pack without it offers none.
4. Governance: the four page kinds and their places; the `areas` sentence; §5 says a page with the `page` key is judged by its kind and every other platform page keeps the 12-field
   header; §9 says a subcomponent is a topic page of its parent.
5. Update the two component specs named in the footprint where they state these facts.

## Verification

`cargo test -p fgos-convention`, `cargo test -p fgos-host-runtime`, `cargo test -p fgos-coding authority`, `fgos doc check` on the three documents, then `fgos coding test run --base <branch point>`.
Pass: `fgos convention check` (from the working tree) admits `docs/platform/areas/work.md` and refuses `docs/platform/areas/work/x.md`.

## Rollback

Revert the phase commit. No page uses the new places yet.
