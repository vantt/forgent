# Phase 4: Always-loaded agent shell rule

Capability: `code:implement`. Wave 2, after phase 1. Criterion 4. Decisions D1, D4.

## Inputs

- Phase 1's report (the trap rows the rule is written from).
- An existing unit for the frontmatter shape: `core/instructions/scratch-artifacts.md` (id, kind, owner, scope, mode,
  specificity, title, description, lifecycle, valid_from); the rule-unit contract `agent-context-engine/rule-unit.v1`.
- Rule L8 (doctrine placement, always-loaded layer): keep it to a few lines.

## Files it may write

`core/instructions/agent-shell-commands.md`, `reports/phase-04-rule.md`. The regenerated files
(`.fgos/instructions/effective/rules.json`, the AGENTS.md rules block, skill renders) are rebuilt by the land's
`land.regenerate`, never edited by hand.

## Steps

1. Write the unit (kind `procedure`, scope `repo`-wide as the rule-unit contract allows for every fgOS project): "Your
   shell tool runs bash, written for bash 3.2: pass a list as an array or one item per line, never as one unquoted
   string; quote every expansion; quote a glob you do not mean to expand; no `mapfile`, associative arrays or
   `${v,,}`." Add one line for a CLI that cannot pin (the trap check refuses the word-split form) and a pointer to the
   trap report.
2. Run `npm run build:skills` locally and confirm the unit appears in the effective rules; do not commit the
   regenerated files unless the land door asks for them.

## Verify

`npm run build:skills` succeeds and `.fgos/instructions/effective/rules.json` contains `agent-shell-commands`; the
instruction test that owns that build passes (`node scripts/run-tests.mjs` on it).

## Rollback

Delete the unit and rebuild.
