# Verify, Commit, and Iron Law evidence — full mechanics

The full detail behind SKILL.md's Step 3 and Step 4.

## Step 3: Verify — proof, not assertion

**Skip this step entirely when mechanism was `out-of-process`** — the
worker already ran verify itself per the Hard rule; re-running it here
would be redundant at best and misleading at worst if the workspace has
since changed. Otherwise (you did the work yourself), run the item's own
`verify` command exactly as recorded in the item's plan.md. A prose description instead of a runnable
command is not this skill's problem to invent a substitute for — that is
a shaping defect from `fgos-coding-planning`; park the item and say so
rather than inventing a check. On failure, fix the root cause and rerun
the exact command — never weaken the command or swap in an easier one to
make it pass. If the failure is a confusing "command not found"/
wrong-output result rather than a clean test failure or a clean shell
syntax error, read
`docs/knowledge/how-to-preserve-shell-escapes-when-transcribing-a-verify-com/preserve-shell-escapes-when-transcribing-a-verify-command.md` — a backslash-escaped backtick lost during an
earlier hand-transcription is a common, quiet cause.

## Step 4: Commit, then check Iron Law evidence

The Iron Law gate's own file-set computation (`changedFiles`,
`src/runner/merge.mjs`) diffs `trunk...branch` — COMMITTED history only,
the exact same committed-ref shape the merge-time gate diffs (the trigger must reuse the real classifier against
the real diff, never an early-prediction heuristic). Running this check
before committing the implementation is a false negative, not a skip —
the diff sees only whatever was already committed (typically just the
earlier plan.md/CONTEXT.md commits), so the classification comes back
`ironLaw: false` even when the real diff would trip the gate, silently
skipping `iron-law-evidence.md` and forcing a retroactive scramble to
reconstruct proof once the merge-time gate correctly catches it later. So:

Commit the real implementation (and its now-passing verify from Step 3)
FIRST — for an `out-of-process` mechanism run through `fgos run` the
runner already committed the worker's edits (`data.results[-1].commit.status`
`committed`), so skip the commit and classify against that commit; commit
by hand only what this session itself changed afterwards —

```bash
git add <files this item actually changed>
git commit -m "<conventional-commit message, item id included>"
```

— THEN classify that now-real committed diff with the same classifier
the Iron Law gate uses (`fgos gate risk` against the project's `riskPaths`
classes; the Iron Law applies to the classes with `ironLaw: true`):

```bash
git diff --name-only "<trunk>...HEAD" \
  | awk 'BEGIN { printf "[" } { gsub(/"/, "\\\""); printf "%s\"%s\"", (NR > 1 ? "," : ""), $0 } END { print "]" }' \
  | fgos gate risk --paths - --json
```

When the result's `ironLaw` is `true`, write
`docs/history/<id>/iron-law-evidence.md` — the matched classes and paths
from that same result (`matched`), the test command Step 3 already ran, and its real
failing-before/passing-after transcript excerpts (the failing-test-first
proof) — and commit it as its own follow-up commit (the implementation
already landed in its own commit above; the "one commit per item" rule
is about the implementation itself, not a ban on this small additive
evidence commit that necessarily comes after it). When `ironLaw` is
`false`, write nothing; this cost is only paid for the items the gate
will actually apply to.
