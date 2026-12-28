# Phase 1: Workflow declares approver, land scope and intent routes

Capability: `code:implement`. Decisions: D12, D13, D14, D15. Criteria: 4 and 6, the engine's half.

## Inputs
- The discussion, §6.3 and §6.4. `packages/workflow/rust/src/definition/{validate,guide,catalog,compile}.rs`, `src/records.rs`.
- `domains/coding/registry.yaml` (`workflowFor`), `domains/coding/workflows/{shape,plan,discover}.yaml`.

## Files
As the phase table. One new source file, `definition/laws.rs`. `compiled.json` is written by `fgos workflow compile` only.

## Steps
1. `land: { scope: [...] }`, a top-level workflow key. Entries: `own`, or `new:<plain relative directory>`. Refuse any other word, an
   absolute path, `..`, an empty list, and `.fgos`. Keep an absent key absent.
2. `laws.rs`, pure: `needs_owner(catalog, persona)` (rule in `plan.md`, Approach) and `land_scope(catalog, persona)`. `acceptedBy` is
   read as words joined by `and`, each a choice joined by `or`; the owner is needed when some `and` part is `owner` alone. Text
   that does not parse needs the owner. Neither function names a persona.
3. `verified_unit(...)` in `compile.rs`: the existing check mode for one unit, in memory. It answers whether the compiled file is what
   its source gives. It writes nothing.
4. `loosenings`: add `approver-lost` (the owner was needed and no longer is, also when the milestone or the workflow's end-state
   output is gone) and `land-widened` (a scope entry the old form lacks). Extend `still_holds` for both. The existing owner answer
   at compile then covers them.
5. `onIntent: { <word>: <workflow> }` in a route row, beside `should`. Each target is a workflow of the domain. A guide's own decisions
   do not take the key.
6. `ItemFacts` gets `intent: Option<Intent>` with the word and whether the owner said it. In `records_of_item`: ceiling, then the
   owner's intent when the row lists its word, then the row as today. An intent past the ceiling is `StoppedAtCeiling`. A word the
   row does not list changes nothing. An intent not from the owner is ignored. Every record says `via` (`intent`, `should`) and the
   reason. `phase_of` and `Roads` follow the same choice. `Default` keeps present callers compiling.
7. `registry.yaml`: `onIntent: { discuss: coding/shape, investigate: coding/investigate, plan: coding/plan }` on `item:init` of `*`; the
   `bug` row replaces the `*` row, so it gets the same key. `shape.yaml`: `land: { scope: [own, "new:plans/discussions"] }`, and an
   optional activity over task-spec `judge-ambiguity` that produces no milestone and is listed under `mayInstead`: its result goes back
   to the shaper. Compile.
8. Spec: the keys, the order of the router, the two loosenings.

## Verify
`cargo test -p fgos-workflow`, then `fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases that must exist: every row of
the present table with no intent answers as before; owner's `discuss` answers `coding/shape` with role `shaper`; the same word from an
agent answers `coding/discover`; each `acceptedBy` form; both loosenings refused without a question; a hand-edited compiled file is not
verified.

## Rollback
Revert the phase commits; nothing outside the branch has read the new keys.
