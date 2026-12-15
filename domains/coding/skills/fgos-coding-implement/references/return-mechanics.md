# Hand back — full mechanics

The full detail behind SKILL.md's Step 5.

> **Background, then wait for the notification:** Rule: run-door-contract, in AGENTS.md; set in .fgos/instructions/effective/rules.json. `fgos land`
> runs the land gates and every `--test` path (the item's own tests plus the affected tests), which can run for minutes,
> well past the Bash tool's 120s default timeout.

```
fgos land <branch> --test <path>...
fgos backlog set <id> --status delivered --base <version>
```

This is the fgOS equivalent of a bee cell's cap: `land` runs the
configured gates (`land.gates`) and every `--test` path before anything
reaches the target, and refuses on red — it never takes the caller's word
for it. Merge consent is the human gate's (`fgos gate require`); a land
that needs it waits on that gate, never on this skill's say-so. Only after
the land is accepted does the item move to `delivered`, with `--base` the
version `fgos backlog show <id>` last printed. A conflict with the target
is refused by `fgos land` by name: rebase the branch on the target and land again.

When a plan's lead runs the plan, the lead lands its phases: hand it the
verified branch and the hand-back note instead of landing yourself.

## A red verify

When the item's `verify` or a land gate stays red, record it:

```
fgos backlog set <id> --status blocked --reason "<check>" --base <version>
```

Treat it exactly like a failed verify: diagnose, fix, and land again —
never re-run `land` hoping the same red state passes on a retry without a
real change underneath it.
