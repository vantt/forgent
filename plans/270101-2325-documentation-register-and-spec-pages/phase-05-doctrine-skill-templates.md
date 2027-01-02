# Phase 5: Doctrine, skill and templates owned by the component

Capability: `code:implement`. Decisions: KD-D7, D10, D19, D20, D24. Criteria 5, 12.

## Inputs

- The discussion §3, rounds 35 to 38, 41, 42, 52; §6 "Cách viết".
- `core/skills/_shared/doc-writer-door.md`, `core/instructions/doc-writer-door.md`, `core/instructions/documentation-door.md`.
- `scripts/lib/skill-wrappers.mjs` (`skillSourceRoots`), `scripts/lib/instruction-projections.mjs` (`writeShippedRules`), `packages/distribution/rust/src/skill_stamp.rs` (`owned_skill_names`),
  `packages/agent-start-context/rust/src/ace.rs` (`with_shipped`), `package.json` `files`.

## Files

The footprint of row 5. `.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`, `AGENTS.md`, `rules.json` and `core-rules.json` are generated: `npm run build:skills` writes them.

## Steps

1. Third skill source `packages/documentation/skills/`, in the assembler, the owned-name reader, its contract and the payload list. The assembled paths do not change, so no reader of
   `../_shared/doc-writer-door.md` is edited.
2. Move the fragment there (git move, no copy). Rewrite it in this order: the eight moments; the steps of a write; what the door cannot catch. Each moment says what is true, what to do and the
   command. Name no process: "a change is approved to start", not a workflow or a skill. The eight: a change is written and approved (name its pages; a new Area goes into that approval);
   it starts (the catalog shows it); before it closes (update the pages or say "none" and why); a page changed (views are marked by the catalog); a marked View is needed (redo it, keep its
   requirements); a new document (search, then the page above it); a lesson is learned (into a Spec page or `decisions/`, never the old registry); Areas or components are rearranged.
3. The moment before closing also says: replace the old sentence instead of adding beside it, with history in `decisions/` (KD-D8); judge against the code and name a gap (KD-D2, D3); edit an
   existing page first, and open a topic page only for a question no page answers, never one per change (KD-D27). Say there that a catalog that fails or is slow is reported and never waited for.
4. Move the two rule units to `components/documentation/instructions/`, owner `documentation`. Ship rules of the owners `core` and `documentation`, from one list that `writeShippedRules` writes into the
   shipped file and `with_shipped` reads, so a project's own copy replaces a shipped rule only under the same owner as before. `packaging-distribution` units still do not ship.
5. Skill `fgos-documenting`: when to write a Spec page or a View (the test of KD-D19), how to start a View from a copy of a Spec, how to redo one from its requirements, and that an owner's direct edit is
   read back as a requirement, and that what helps every reader goes from the View back into the Spec (KD-D19). Templates in `references/templates/`: area, component, topic, and one View, "understand one Area".
6. Correct the two readers of the old fragment path: `test/skills/fgos-coding-knowledge.test.mjs` and `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`. Add
   `packages/documentation/skills/` to the `doc-writer-door` row of `components.yaml`.
7. A test reads each template through the page-kind contract of phase 1, so a template can never be refused by the check.

## Verification

`node scripts/run-tests.mjs test/setup/skill-wrappers.test.mjs test/setup/instruction-projections.test.mjs`, `cargo test -p fgos-distribution skill_stamp`, `cargo test -p fgos-agent-start-context`,
`cargo test -p fgos-documentation`, then `fgos coding test run --base <branch point>`.
Pass also needs: `npm run build:skills` twice gives no second change; in a scratch project the composed start text holds the documentation rule.

## Rollback

Revert the phase commit and run `npm run build:skills`.
