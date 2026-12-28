# Phase 1: Workflow declares approver, land scope and intent routes

Capability: `code:implement`. Decisions: D12, D13, D14, D15. Criteria: 4 and 6, the engine's half.

## Inputs
- The discussion, §6.3 and §6.4. `packages/workflow/rust/src/definition/{validate,guide,catalog,compile}.rs`, `src/records.rs`.
- `domains/coding/registry.yaml` (`workflowFor`), `domains/coding/workflows/{shape,plan,discover}.yaml`.

## Files
As the phase table. One new source file, `definition/laws.rs`. `compiled.json` is written by the compile only, run with the
working-tree host: `npm run fgos:dev -- workflow compile` (or the built `fgos` of the unit's target directory). `supervision.rs` and
`allocator/phases.rs` are touched only where they build `ItemFacts` field by field.

## Steps
1. `land: { scope: [...] }`, a top-level workflow key. Entries: `own`, or `new:<plain relative directory>`. Refuse any other word, an
   absolute path, `..`, an empty list, and `.fgos`. Keep an absent key absent.
2. `laws.rs`, pure: `needs_owner(project, shipped, persona, approved)` (rule in `plan.md`, Approach) and `land_scope(catalog, persona)`. The owner is
   needed when the project's form **or** the shipped form says so; only a recorded loosening whose question the owner answered
   `Approve` (`approved`, asked by the host) lets the project's weaker form count. `acceptedBy` is
   read as words joined by `and`, each a choice joined by `or`; the owner is needed when some `and` part is `owner` alone. Text
   that does not parse needs the owner. Neither function names a persona.
3. `verified_unit(...)` in `compile.rs`: the existing check mode for one unit, in memory. It answers whether the compiled file is what
   its source gives. It writes nothing.
4. `loosenings`: add `approver-lost`, judged per persona: a persona that needed the owner in the old form and does not in the new one, whatever
   changed (approver, milestone, output, or the workflow's `runner`). Extend `still_holds`. Check mode also fails on a loosening against the
   main checkout's form that no record covers; today it returns before looking. A wider `land` scope is no loosening: the ceiling holds it.
5. `onIntent`, a **top-level** table of `registry.yaml`, keyed like `workflowFor`: work type, then `<artifact>:<status>`, then `{ <word>: <workflow> }`. Not
   inside a route row: the active release refuses the whole table for an unknown key there. Checked on 2026-12-29 with the active
   release on a scratch copy: it compiles and reads a registry and a `shape.yaml` that carry the new top-level keys. Each target is a
   workflow of the domain. A work type without its own row takes the `*` row.
6. `ItemFacts` gets `intent` (the word, and whether the owner said it) and `missing_input` (why the item cannot enter the intent's workflow, filled by
   the host from the claim's own check). In `records_of_item`, in this order: the fences (ceiling; missing input: left to judgement, with
   the reason), the owner's intent, the row as today. Where the state has an `onIntent` row that lacks the word: judgement, never a guess.
   Where it has none (an open discussion, say): the row as today. An intent not from the owner is ignored. The choice and its reason come
   back beside the record, not in it: the keeper's `Record` refuses unknown fields until phase 7. `phase_of` and `Roads` follow the same choice.
7. `registry.yaml`: `onIntent` for `*`, `item:init`: `discuss` to `coding/shape`, `investigate` to `coding/investigate`, `plan` to `coding/plan`. `shape.yaml`: `land: { scope: [own, "new:plans/discussions"] }`, and an
   optional activity over task-spec `judge-ambiguity` that produces no milestone and is listed under `mayInstead`: its result goes back
   to the shaper. Compile.
8. Spec: the keys, the order of the router, the loosening.

## Verify
`cargo test -p fgos-workflow`, then `fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases that must exist: every row of
the present table with no intent answers as before; owner's `discuss` answers `coding/shape` with role `shaper`; the same word from an
agent answers `coding/discover`; each `acceptedBy` form; `approver-lost` refused without a question for a changed approver,
a removed milestone and a changed `runner`, at compile and in check mode; a project form weaker than the shipped one with no record still
needs the owner; a hand-edited compiled file is not verified.

## Rollback
Revert the phase commits; nothing outside the branch has read the new keys.
