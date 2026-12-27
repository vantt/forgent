---
phase: 10
title: "The component is named doc-writer-door"
status: draft
dependencies: [5]
---

# Phase 10: the component is named doc-writer-door

WD-D5: one name wherever a name is in force, the old one kept as an alias, history not edited.

## Inputs

- The `write-door` row of `packages/component-authority/model/components.yaml`.
- Precedent: `099a04d71c` renamed a component by editing the model row and moving its files; `declare --update` cannot change an `id`.
- `core/instructions/documentation-door.md`, `core/skills/_shared/write-door.md`.

## Footprint

The row of phase 10 in `plan.md`.

## Steps

1. Model row: `id` and `canonical` become `doc-writer-door`; `write-door` and the old aliases stay as aliases; paths and `spec` follow the
   move. Correct the `reason` of this row and of `documentation`, which call this plan a draft.
2. `git mv` the spec directory to `docs/platform/documentation/subcomponents/doc-writer-door/` and the shared fragment to
   `core/skills/_shared/doc-writer-door.md`. Change the spec's title. The rule unit keeps its id here; only the fragment name in its text changes.
3. Fix every live reference: `rg -n --hidden 'write-door|documentation-door' docs core domains packages scripts test apps .fgos/instructions .githooks`. Read each hit first. Other
   doors carry the same words: the state write door, `single-write-door`, `atomic-write-door`, the session write door, observe's
   `write-door health`. Leave those.
4. Leave alone: `CHANGELOG.md`, `docs/history/`, `docs/distillery/`, `archive/`, verification proofs, other plans, dated decision-history
   entries, and the recorded sentence in `docs/platform/agent-start-context/spec.md`.
5. **Make a rule renamable.** `.fgos/instructions/outside/agentkit/documentation-management.label.json` says it clashes with `documentation-door`, and the
   check refuses every commit of a rule unit while a label names a rule that is not in force. A phase worktree cannot change that label. So
   `outside::check` in `packages/agent-context-engine/rust/src/outside.rs` also accepts a stored label whose target was replaced, when following
   `superseded_by` leads to a rule in force. The label door stays strict for a new label. Correct the sentence on this refusal in
   `packages/agent-context-engine/contracts/refusals.v1.json`. Tests: one step, two steps, a chain that ends outside
   the set in force is refused. The hook runs the activated release, so the rule itself is renamed in phase 14, after the release.
6. Regenerate, never by hand: `fgos coding authority render`, `npm run build:skills`, the compiled rules and `AGENTS.md`, `core-rules.json`.
   Add the changelog fragment.

## Verify

```bash
fgos coding authority render --check
fgos coding authority locate "write-door"
npm run build:skills && git diff --exit-code -- .agents/skills .claude/skills plugins/fgOS/skills
fgos internal context-engine check --protocol 1 --paths core/instructions/documentation-door.md
cargo test -p fgos-agent-context-engine
node scripts/doc-health.mjs
fgos coding test run --base h2-step2-core-write-door/plan
```

Pass: `locate` returns `doc-writer-door` for both names, and every remaining `write-door` hit is listed in the phase report with its reason.

## Rollback

Revert the commit and regenerate.
