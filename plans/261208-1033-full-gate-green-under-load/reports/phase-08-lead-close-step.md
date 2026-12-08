# Phase 8 — lead close step makes a branch land-ready

Row: p-zeudjtunww. Criterion 9 as rewritten by owner answer q-f6t2isjmw3 (option A).

## What changed

### `core/skills/fgos-lead/SKILL.md`

- `## Start` gains step 3: after reading `plan.md`, read the plan's domain doctrine
  `domains/<domain>/AGENTS.md` (`domains/coding/AGENTS.md` when the plan names no domain) to load the domain's standing
  doctrine, and follow its land-ready close step before the full gate. The step states explicitly that the lead carries
  no domain knowledge: the doctrine names the commands, the skill names none of them.
  The wording follows the `domain-doctrine-read` rule unit (`core/instructions/domain-doctrine-read.md`, whose title is
  "Domain Doctrine Read") and the `fgos-routing` summary clause that already loads `domains/<domain>/AGENTS.md` — no
  second loader was written.
- `## Per wave` step 5: "Before the final land, run the full gate …" now reads "run the close step of the plan's domain
  doctrine (above), then the full gate with `fgos release check --worktree <path>`", so the existing close point names
  the doctrine rather than a command.

### `domains/coding/AGENTS.md`

New short `## Land-ready close step` section, in order:

1. Merge the target branch; on a conflict in a file listed in `land.regenerate.files`, take the target's copy and
   regenerate, never hand-merge that file.
2. `cargo fmt --all`.
3. Run `land.regenerate.run`.
4. Run each `land.gates` command whose `when` globs match the branch's changed paths.

Then: commit the result, then the full gate. The section states that every command is read from `.fgos/config.yaml` at the
time it is run and never copied into the text, so it stays right when the config changes. The existing `## fgOS Workflow`
section is unchanged.

`.fgos/config.yaml` was read, not edited: `land.gates` (plan contract check, citation drift, focused node tests with
`{tests}`, `cargo fmt --all --check`, `export-command-selectors --check`) and `land.regenerate` (`run` plus its `files`,
including `packages/git/contracts/mutation-census.v1.json`).

### Rendered copies

`npm run build:skills` regenerated `.agents/skills/fgos-lead/SKILL.md` and
`plugins/fgOS/skills/fgos-lead/SKILL.md` (both differ from `core/skills/fgos-lead/SKILL.md` only by the generated-file
header). No rendered copy was edited by hand.

## What ran

| Command | Result |
|---|---|
| `npm run build:skills` | exit 0 (24 plugin dev-skills mirrored; regenerated `AGENTS.md`, `.fgos/instructions/effective/rules.json`, `.fgos/installation/projections/ledger.json`) |
| `node scripts/run-tests.mjs test/setup/instruction-projections.test.mjs` | 21 tests, 21 pass, 0 fail, 0 cancelled, 0 skipped, 0 todo |

Nothing was added to or weakened in the test suite.

## Rollback

Revert the phase commit.
