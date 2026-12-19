# Phase 5: Language-free verification rule and the Rust compile-loop unit

Capability: `code:implement`. Decision: D-ADR0100 (Q3 A + B); absorbs discussion §3 row 13 (plan 261218-2353 phase 9
text).

## Inputs

- `domains/coding/instructions/coding-verification-discipline.md` (the "Compile loop for Rust" paragraph and its
  numbers paragraph), `domains/coding/skills/fgos-coding-implement/SKILL.md` ("Compile loop" paragraph, about line 123).
- The `language` key from phase 2; the default ladder from phase 4.
- `plans/261218-2353-rust-test-run-faster/reports/compile-loop.md` (the numbers' source, cited, not copied).

## Footprint

domains/coding/instructions/coding-verification-discipline.md, domains/coding/instructions/coding-rust-compile-loop.md,
domains/coding/skills/fgos-coding-implement/SKILL.md

## Steps

1. New unit `coding-rust-compile-loop.md` (kind procedure, owner coding, scope domain, `when: {domain: [coding],
   language: [rust]}`): move the Rust ladder and its numbers paragraph there word for word, then reword only what
   names its old home.
2. In `coding-verification-discipline.md` replace the moved text with the ladder in general words: check while
   editing, lint once before hand-over, run the behaviour's own tests, then the affected set and the closing gate;
   the commands come from the project's `verify.checks` or, when empty, its toolchain defaults (`fgos coding verify`);
   language-specific commands live in language units. No `cargo`, `clippy` or `Rust` word.
3. `fgos-coding-implement/SKILL.md`: the "Compile loop" paragraph says the same in general words and points at both
   rules; no cargo command.
4. Run `npm run build:skills` and the rule compile the land regenerates (`verify.regenerate.run`), and check the
   compiled set accepts the new unit (no `rule-when-key-unknown`, no near-duplicate refusal).

## Verification

- `rg -n -i 'cargo|clippy|rust' domains/coding/instructions/coding-verification-discipline.md` is empty;
  `rg -n 'cargo ' domains/coding/skills/fgos-coding-implement/SKILL.md` is empty.
- `npm run fgos:dev -- start-context table` (or the composer's dry run) shows `coding-rust-compile-loop` placed for a
  coding head in this repo.
- `fgos coding test run --base <branch point>`.

## Rollback

Revert the phase commit on the plan branch; the regenerated files are rebuilt from the reverted units.
