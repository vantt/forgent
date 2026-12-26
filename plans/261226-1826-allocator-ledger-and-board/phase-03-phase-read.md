# Phase 3: A phase says when it needs a person

Capability: `code:implement`. Decisions: D19. Criteria 29, 25 (declaration).

## Inputs
- `packages/workflow/rust/src/{records.rs,definition/{validate,catalog,show}.rs}`; `domains/coding/registry.yaml` (`workflowFor`);
  `docs/platform/workflow/spec.md` 10.2; `packages/workflow/rust/tests/fixtures/domains/sample/`.

## Files
`packages/workflow/**`, `domains/coding/workflows/{shape,plan}.yaml`, `domains/coding/compiled.json`,
`core/skills/fgos-workflow/references/definition-syntax.md`.

## Steps
1. Accept one optional top-level key, `person: during` (worked on together with a person) or `person: after` (its result
   waits for a person). Refuse any other value. A workflow that says nothing uses only the machine.
2. Keep it at the top level: the active release ignores an unknown key there and refuses one inside `runner`. Prove it with
   the previous release's binary reading the changed domain.
3. Declare `during` for `coding/shape` and `after` for `coding/plan`; compile with `fgos workflow compile`.
4. Add one read, `phase_of(facts, routes, catalog)`: the phase an item stands in front of, its runner, its `person`, how many
   hops remain, the possible next phases, and whether a result may go to a person (it is `after`, or an output routes to a
   phase that is `during`). It builds on `records_of_item` and changes none of its answers.
5. Extend the sample domain with a second chain unlike coding's: five phases, two of them `during`, one route by work type.
6. Show the key in `fgos workflow show` and in the syntax reference.

## Verify
`cargo test -p fgos-workflow`, `fgos workflow compile --check`, then `fgos coding test run --base allocator-ledger-and-board/plan`.
Pass: `phase_of` answers both sample chains; every existing seam vector is unchanged.

## Rollback
Revert and compile again.
