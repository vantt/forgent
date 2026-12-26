# Verify and Commit — full mechanics

The full detail behind SKILL.md's Step 3.

## Verify — proof, not assertion

**Skip this step entirely when mechanism was `out-of-process`** — the
worker already ran verify itself per the Hard rule; re-running it here
would be redundant at best and misleading at worst if the workspace has
since changed. Otherwise (you did the work yourself), run the item's own
`verify` command exactly as recorded in the plan's phase file. A prose description instead of a runnable
command is not this skill's problem to invent a substitute for — that is
a shaping defect from `fgos-coding-planning`; park the item and say so
rather than inventing a check. On failure, fix the root cause and rerun
the exact command — never weaken the command or swap in an easier one to
make it pass. If the failure is a confusing "command not found"/
wrong-output result rather than a clean test failure or a clean shell
syntax error, read
`docs/knowledge/how-to-preserve-shell-escapes-when-transcribing-a-verify-com/preserve-shell-escapes-when-transcribing-a-verify-command.md` — a backslash-escaped backtick lost during an
earlier hand-transcription is a common, quiet cause.

## What the land runs

Before hand-back, run `verify.regenerate.run` and commit what it changed, then
`fgos coding verify --base <base>` (the checks of the project's `verify.moments.land`; here: authority diff, format,
citation drift, then the affected tests). A new `exceptions` line names the backlog row that removes it. Do not commit an `AGENTS.md`
that a linked worktree regenerated.

## Commit

Commit the real implementation once its verify passes, one commit per
item with the item's id in the message:

```bash
git add <files this item actually changed>
git commit -m "<conventional-commit message, item id included>"
```

When a writing Unit did the work, the runner already committed the worker's edits:
commit by hand only what this session itself changed afterwards. A move or refactor follows SKILL.md's "A move proves before it
moves": the proving test, the move and the renames are separate commits.
