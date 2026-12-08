# Phase 8: lead close step makes a branch land-ready

Row: p-zeudjtunww.

## Inputs

- `core/skills/fgos-lead/SKILL.md` (line 75: the current close step runs `fgos release check --worktree <path>`).
- `.fgos/config.yaml` `land.gates` (plan contract check, citation drift, focused node tests with `{tests}`,
  `cargo fmt --all --check`, `export-command-selectors --check`) and `land.regenerate` (`npm run build:skills`,
  command selectors, `git-one-door-scan --write-census`, `fgos authority render`, with the files it rewrites,
  including `packages/git/contracts/mutation-census.v1.json`).
- Supervisor mail b97a45461d901738 item 4 (every fg-server branch needed merge main, census regeneration and
  `cargo fmt`; land refused twice on `cargo fmt --all --check`).

## Footprint

`core/skills/fgos-lead/**`. The rendered copies under `.agents/skills/**`, `.claude/skills/**` are rebuilt by
`land.regenerate` at land; never edit them by hand.

## Steps

1. In the close step, before the push and before `fgos release check --worktree`, the lead runs, in its worktree:
   merge of the target branch; on a conflict in a file listed in `land.regenerate.files`, take the target's copy
   and regenerate, never hand-merge; `cargo fmt --all`; the `land.regenerate.run` command; then each `land.gates`
   command whose `when` globs match the branch's changed paths. Read the commands from the config, do not copy
   them into the skill, so the skill stays right when the config changes.
2. Commit the results, then run the existing full gate step.
3. `npm run build:skills` locally to check the skill renders; do not commit the rendered copies.

## Verify

`npm run build:skills` exits 0 and `node scripts/run-tests.mjs test/setup/instruction-projections.test.mjs` passes;
the close step names fmt, regenerate, merge and gates in that order.

## Rollback

Revert the phase's commit.
