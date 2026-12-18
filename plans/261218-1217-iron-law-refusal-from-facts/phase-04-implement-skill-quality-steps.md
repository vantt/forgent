# Phase 4: The implement skill drops the Iron Law step and carries the quality steps

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: D4, D6, acceptance criterion 5.
- `reports/evidence-261218-1530-implement-quality-failures.md` (findings F1 to F8 with their citations). Every new
  paragraph cites one finding id from it.
- `domains/coding/skills/fgos-coding-implement/SKILL.md` (194 lines at `1f5c1277a6`) and its four references (208
  lines): `references/verify-commit-and-iron-law.md`, `implement-and-collaboration.md`, `return-mechanics.md`,
  `worker-contract-and-orient.md`.
- `core/skills/_shared/coding-worker-contract.md` Layer 2 rule 2; `core/skills/_shared/catchup-self-recovery.md:17`;
  `docs/reference/coding-worker-contract-shape.md:8`.
- `domains/coding/AGENTS.md` "Pre-land verification" (what the land path runs); design principle 8 (one proof) in
  `core/instructions/design-principles.md`; `plans/261218-0042-authority-violations-to-zero/plan.md:124-126` (E1 to
  E3, the move proof this phase turns into doctrine).

## Footprint

`domains/coding/skills/fgos-coding-implement/**`, `.agents/skills/fgos-coding-implement/**`,
`.claude/skills/fgos-coding-implement/**`, `plugins/fgOS/skills/fgos-coding-implement/**`,
`core/skills/_shared/coding-worker-contract.md`, `core/skills/_shared/catchup-self-recovery.md`,
`.agents/skills/_shared/coding-worker-contract.md`, `.agents/skills/_shared/catchup-self-recovery.md`,
`plugins/fgOS/skills/_shared/coding-worker-contract.md`, `plugins/fgOS/skills/_shared/catchup-self-recovery.md`,
`docs/reference/coding-worker-contract-shape.md`.

The renders under `.agents/`, `.claude/` and `plugins/` are written only by `npm run build:skills`, never by hand. The
mutation census is phase 5's file.

## Steps

1. Remove what the gate removal makes obsolete (D4): SKILL.md Step 4 "Commit, then check Iron Law evidence", the two
   Red flags about `iron-law-evidence.md`, "the Iron Law check" in "Driver vs. worker", and "running the Iron Law
   classify yourself" in `references/implement-and-collaboration.md`. Rename
   `references/verify-commit-and-iron-law.md` to `references/verify-and-commit.md`, keep its verify section and the
   commit command (one commit per item, the id in the message, an out-of-process run already committed by the
   runner), drop the classification, and fix every link to it. Renumber Hand back to Step 4.
2. Add the six quality steps as bold-led paragraphs inside the existing steps, each one to four lines, each ending
   with its evidence id in parentheses, with the exact lead-ins criterion 5 counts:
   - Step 1 Orient, **Footprint first.** Before the first edit, list the files the change will write and compare them
     with the unit's footprint (or `--writes`); a file outside it is a widen request to the caller before the edit,
     never a note after it. At hand-back, `git diff --name-only <base>` is compared again and every extra file is
     named. (F1)
   - Step 2 Implement, **Failing test first.** Find the behaviour's owning proof (design principle 8) and extend it
     before the change; run it and see it fail for the reason the change addresses. Keep the failing line, and after
     the change the passing line, for the hand-back note. A test that never failed once has not shown it reaches the
     path it names. (D4, F7)
   - Step 2 Implement, **A move proves before it moves.** A move or refactor that changes no behaviour has no failing
     test: first commit a test at the old place that proves the behaviour and passes on that commit alone, then move
     code and test together in the next commit, renames in a commit of their own; `git diff --color-moved=plain`
     shows every removed line reappearing. (F8)
   - Step 2 Implement, **Siblings of a new name.** After adding a verb, contract, lock owner, door, config key or test
     target, search for an existing sibling's name and update every list that holds them in the same change (help
     tests, manifests, schema enums, authority rows, `Cargo.toml` test targets). (F2)
   - Step 3 Verify, **Commands as written.** Run each verify and acceptance command exactly as written. A target
     that does not exist, or a run that reports 0 tests passed or all filtered out, is red, not green: report the
     command to the caller to fix, never swap in another. A red you did not cause is re-run alone and at the branch
     point, with `TMPDIR` off a full tmpfs, before it is called environment; a known flake is named by its row.
     (F3, F6)
   - Step 3 Verify, **What the land runs.** Before hand-back, run `verify.regenerate.run` and commit what it changed,
     then `fgos coding verify --base <base>` (the authority diff, the format check, citation drift and the affected
     tests, as the project's `verify.checks` names them). A new `exceptions` line names the backlog row that removes
     it. Do not commit an `AGENTS.md` that a linked worktree regenerated (`p-aho4qjp3fl`). (F5)
3. Step 4 Hand back: the hand-back note carries the footprint comparison, the failing and passing lines, and for
   each check run on the final commit its command with the exit code and pass count from its last lines; a check not
   run is written "not run", never "passed". (F4) Put the full mechanics in `references/return-mechanics.md`, not in
   SKILL.md.
4. Red flags: replace the two Iron Law bullets with "a check reported as passed that was not run on the final
   commit" and "a verify target that ran 0 tests accepted as green". Delete any bullet the new paragraphs now say
   (for example the separate "landing without having run verify" line if Step 3 covers it); the Red flags list does
   not grow.
5. Worker half: in `coding-worker-contract.md` Layer 2 rule 2 add at most four lines: write or extend the failing test
   first and report its failing and passing lines; a verify that ran 0 tests is a red; the `[DONE]` report gives each
   check's exit code and pass count, or "not run". In `catchup-self-recovery.md:17` drop `iron-law` from the example
   reasons. In `docs/reference/coding-worker-contract-shape.md:8` drop "Iron Law" from the driver half's list.
6. Keep the skill concise (D6): measure `cat SKILL.md references/*.md | wc -l` before and after; it must stay at most
   402. Trim duplicated prose (the Headless section restates Step 2's park rule; the References list restates file
   names) before cutting any step.
7. Run `npm run build:skills` and commit the renders it writes.

## Verify

`rg -n -i "iron.law" domains/coding/skills/fgos-coding-implement core/skills/_shared/coding-worker-contract.md core/skills/_shared/catchup-self-recovery.md`
prints nothing; the anchor count, step list and line budget of acceptance criterion 5 hold; `npm run build:skills`
then `git status --porcelain .agents .claude plugins` prints nothing; `node --test test/setup/skill-wrappers.test.mjs
test/skills/fgos-mirror.test.mjs` passes (more than 0); `fgos coding verify --base <plan branch>` is green.

## Rollback

Revert the phase commit on the plan branch; `npm run build:skills` restores the renders.
