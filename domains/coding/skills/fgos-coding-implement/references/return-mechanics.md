# Hand back — full mechanics

The full detail behind SKILL.md's Step 4.

> **Background, then wait for the notification:** Rule: run-door-contract, in AGENTS.md; set in .fgos/instructions/effective/rules.json. The
> pre-land verification (the affected tests, the closing gate) can run for minutes, well past the Bash tool's 120s
> default timeout; `fgos land` itself runs no command and may still wait for the merge slot.

First run the pre-land verification of `domains/coding/AGENTS.md` in the
item's worktree, then:

```
fgos land <branch>
fgos backlog set <id> --status delivered --base <version>
```

This is the fgOS equivalent of a bee cell's cap: the pre-land verification
proves the branch, and `land` commits only a branch that merges cleanly and
whose paths the target did not also change since its base (`land-base-overlap`
otherwise). Merge consent is the human gate's (`fgos gate require`); a land
that needs it waits on that gate, never on this skill's say-so. Only after
the land is accepted does the item move to `delivered`, with `--base` the
version `fgos backlog show <id>` last printed. A conflict with the target,
or a path the target also changed, is refused by `fgos land` by name: rebase the
branch on the target, run the pre-land verification again and land again.

When a plan's lead runs the plan, the lead merges its phases into the plan branch and lands
that branch at a land point: hand it the
verified branch and the hand-back note instead of landing yourself.

## The hand-back note

Written in the item's report (or the `[DONE]` text the caller reads), from what was run, never from memory:

- **Footprint:** `git diff --name-only <base>` against the unit's footprint; every file outside it named. (F1)
- **Failing and passing lines:** the owning test's failing line before the change and its passing line after it,
  pasted from the real output; for a move, the commit at the old place that passed alone. (F7, F8)
- **Checks:** for each check run on the final commit, its command, exit code and pass count copied from its last
  lines; a check not run is written "not run", never "passed". A red not caused by the change names its re-run alone
  and at the branch point, or the backlog row of the known flake. (F3, F4, F6)
- **Reuse:** what `fgos coding authority locate` returned and what you searched for and reused (Hard rules).

## A red verify

When the item's `verify` or a pre-land check stays red, record it:

```
fgos backlog set <id> --status blocked --reason "<check>" --base <version>
```

Treat it exactly like a failed verify: diagnose, fix, and land again —
never re-run `land` hoping the same red state passes on a retry without a
real change underneath it.
