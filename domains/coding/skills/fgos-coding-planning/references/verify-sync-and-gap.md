# Verify sync and the mid-planning gap — full mechanics

The full detail behind SKILL.md's Step 5 (Leave execution alone) and
Step 6 (Mid-planning CONTEXT.md gap).

## Leave execution alone

Per the locked decision that Execute and its verify already have a
working mechanical path (the verify the implementer runs, and the land
gates that re-run it), this skill does not design or re-plan
any of that — it only needs to name, for each piece it describes, the one
command that proves it done.

If a piece touches a skill-prose path (`.claude/skills/**/SKILL.md`,
`.agents/skills/**/SKILL.md`, `plugins/fgOS/skills/**/SKILL.md`), read
`docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md` before naming its
verify command — it documents the correct `<tests> && POSITIVE &&
NEGATIVE` shape (`<tests>` is the project's affected-test command) and the standing rebuttal for when the second-pass judge
demands proof of prose comprehension, a demand the doc says verify must
never be asked to satisfy.

## Write a pass-through item's verify, action and footprint into `plan.md`

For a *pass-through* (non-split — Step 4's "one piece is honestly
enough" branch) item only: once Approach and Shape name the command, the
files touched and the directive, write all three in one place in
`plan.md` before handing off to `fgos-coding-validating`:

- **verify** — the one designed proof-surface command, never a
  placeholder.
- **action** — one directive sentence citing `plan.md` (or the primary
  CONTEXT.md decision).
- **footprint** — at minimum `docs/history/<feature>/plan.md` plus the
  files listed in Approach.

These are not item facts: `fgos-coding-validating` proves the verify
`plan.md` names, and `fgos-coding-implement` reads the directive and the
files to read first from it. Without them, an out-of-process worker
starts with empty `# Directive` and `# Files to read first` placeholders.
Split children need no such step: each child spec already carries its
own `verify`, `action` and `footprint` (`references/split-and-child-specs.md`).

Whenever the verify command you are about to write contains a
backslash-escaped backtick (or any other character an outer shell layer
could silently strip), read
`docs/knowledge/how-to-preserve-shell-escapes-when-transcribing-a-verify-com/preserve-shell-escapes-when-transcribing-a-verify-command.md` first — a lost
escape is usually still syntactically valid shell, so it fails much
later, at verify time, with a confusing result instead of a clean
error.

## Write a split root item's verify into `plan.md`

For the **root** item of a real split (Step 4's "several independently
workable pieces" branch) only: once the split is decided, name the root's
own verify in `plan.md` next to the child specs — the project's
affected-test command over the merged children (`fgos coding test run`,
which reads the project's `verify.tests`).

A root item has no single piece-specific proof surface of its own — its
correctness is "does everything merged still pass" — so the affected-test
command over everything the children changed is the honest choice here,
unlike a pass-through item's own narrower, piece-specific command above.
Only a project with no affected-test command names its whole-suite command
(`npm test` or its equivalent) instead; the whole suite otherwise runs at
release. Without it, nothing names what proves the merged split, and the
root is checked against a placeholder.

## Mid-planning CONTEXT.md gap

If, at any step, CONTEXT.md's locked decisions turn out to be silent on
something this plan actually needs, apply the same material/grounded/
answerable filter `fgos-coding-exploring` already uses to its own
candidate questions:

- **Not material** — the answer would not change scope, behavior, data
  shape, or acceptance criteria; a genuine implementation-only detail
  CONTEXT.md correctly left unaddressed. Pin it as a labeled assumption
  in `plan.md`'s own Assumptions instead of asking anyone —
  `fgos-coding-validating`'s reality gate already checks every assumption
  the plan depends on is either proven or flagged as unproven, so this
  needs no new container.
- **Material** — the answer would change scope, behavior, data shape, or
  acceptance criteria. **Record the gap first, then hand back** — a
  hand-back that writes nothing loses the gap when the session dies
  mid-hand-back: the next session reads a CONTEXT.md that is silent by
  definition and has no trace that anyone ever noticed. Add one line to
  CONTEXT.md's `## Outstanding questions` and commit it:

  ```markdown
  - planning->exploring hand-back: <the gap, in one line>. Material per
    fgos-coding-planning step 6; tier-A actions already tried: <what was
    run/read and why it did not close the gap>.
  ```

  Name what tier A already tried and why it failed to close the gap —
  that is what stops the re-entry from re-running a scan this session
  already ran, and what a later session reads to pick up cold.

  Then hand back to `fgos-coding-exploring` directly, in this same
  session: invoke its flow (Socratic lock, the same three-test filter,
  appending a new decision id to CONTEXT.md) while the item stays in
  `planning` the entire time — the stage is derived, never set, so never
  attempt to move the item back.
  This is the same no-stage-move shape `fgos-coding-validating` already
  uses when it hands an item back to this skill directly (both stay in
  `planning`). Never reopen or reinterpret a decision CONTEXT.md already
  locked — this path exists only for a gap it never addressed, not a
  second chance to override one it did.
