# Phase 8: lead close step makes a branch land-ready

Row: p-zeudjtunww. Criterion 9, as rewritten by owner answer q-f6t2isjmw3 (option A): the lead is a coordinator
that carries no domain knowledge; the coding land-ready rule lives in the coding domain doctrine, and the lead loads
the plan's domain doctrine.

## Inputs

- `core/skills/fgos-lead/SKILL.md` (Per wave step 5: the current close step runs `fgos release check --worktree <path>`).
- `domains/coding/AGENTS.md` (today seven lines: how a session in this repo enters the item lifecycle).
- `core/skills/fgos-routing/SKILL.md` "Domain Doctrine Read" (how other skills already load `domains/<domain>/AGENTS.md`;
  reuse its wording, do not write a second loader).
- `.fgos/config.yaml` `land.gates` (plan contract check, citation drift, focused node tests with `{tests}`,
  `cargo fmt --all --check`, `cargo test {crates}`, `export-command-selectors --check`) and `land.regenerate`
  (its `run` command and the `files` it rewrites, including `packages/git/contracts/mutation-census.v1.json`).
- Supervisor mail b97a45461d901738 item 4 (every fg-server branch needed merge main, census regeneration and
  `cargo fmt`; land refused twice on `cargo fmt --all --check`).

## Footprint

`core/skills/fgos-lead/**`, `domains/coding/AGENTS.md` (widened for criterion 9). The rendered copies under
`.agents/skills/**`, `.claude/skills/**` are rebuilt by `land.regenerate` at land; never edit them by hand.

## Steps

1. `core/skills/fgos-lead/SKILL.md`, Start: after reading `plan.md`, read the plan's domain doctrine
   `domains/<domain>/AGENTS.md` (the plan's `domain`, or `coding` when it names none) and follow its close step
   before the full gate. The skill names no domain command itself.
2. `domains/coding/AGENTS.md`: add a short "Land-ready close step" section. Before the push and before
   `fgos release check --worktree`, in the phase or integration worktree: merge the target branch; on a conflict in
   a file listed in `land.regenerate.files`, take the target's copy and regenerate, never hand-merge;
   `cargo fmt --all`; the `land.regenerate.run` command; then each `land.gates` command whose `when` globs match the
   branch's changed paths. Read the commands from the config, do not copy them, so the text stays right when the
   config changes. Commit the results, then the full gate.
3. `npm run build:skills` locally to check the skill renders; do not commit the rendered copies.

## Verify

`npm run build:skills` exits 0 and `node scripts/run-tests.mjs test/setup/instruction-projections.test.mjs` passes;
the coding close step names merge, regenerate on conflict, fmt, regenerate and gates in that order, and the lead
skill loads the domain doctrine without naming any of those commands.

## Rollback

Revert the phase's commit.
