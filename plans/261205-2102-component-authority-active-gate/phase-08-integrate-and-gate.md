# Phase 8: Integrate, prove a real refusal, gate, close

Capability: `code:implement`. Acceptance 1 (real run), 9 (gate), and the closing report.

## Inputs

Every phase report under `plans/261205-2102-component-authority-active-gate/reports/`; `plan.md` acceptance criteria.

## Files it may write

As in the phase table row 8: the plan's reports and one `changelog.d/` fragment (users of fgOS see a new verb, a new
config key and a new land refusal).

## Steps

1. Merge the phase branches in an integration worktree; run `fgos release check --worktree <integration worktree>`
   (host step, lead).
2. After the switch-on lands: make a probe branch in a linked worktree that adds one `hexagon`-violating edge in a
   file inside this plan's footprint (confirm first with `fgos authority check --diff <base>` in that worktree), and
   run `fgos land --branch <probe branch> ...` (host step, lead). Expect a `land-gate-failed` refusal naming the rule
   and the edge. Copy the refusal into the closing report, then remove the probe branch and worktree.
3. Closing report: one line per acceptance criterion with its evidence; at least one real violation refused or
   flagged (the probe and any old violation `--all` flags); the parity reports of phases 3 and 4; the replay of phase
   7.
4. Ask the secretary to close `p-dcht2cwhlm`, `p-kconyfduxm`, `p-glsrogszi7`, `p-yd2a2j6ruy` (no head writes
   `plans/backlog.md`).

## Verify

`fgos release check --worktree <integration worktree>` passes; the closing report names the probe refusal.

## Rollback

Nothing to undo: the probe never lands; revert phase commits as `plan.md` § Risks and rollback says.
