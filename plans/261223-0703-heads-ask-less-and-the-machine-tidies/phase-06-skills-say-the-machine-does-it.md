# Phase 6: The skills say the machine cleans up

Capability: docs:write

## Inputs

- `plan.md`: criterion 5. The owner removed the earlier "raise it to the supervisor" rule: do not write a relay rule.
- The four files of this phase, and `rg -n "worktree remove|worktreesKept|catch-up|workflow close|git-addon" core domains`.

## Steps

1. `ready-plan-runs-unattended.md`, "Cleanup is fixed": the land door and the keeper remove delivered worktrees and merged
   branches, and the keeper closes the cases of done plans, catches main up and rebuilds the addon. Nobody is asked for any
   of it. Unmerged branches and dirty worktrees still go in the closing report.
2. `fgos-lead`: drop the raise for `worktreesKept`. The keeper retries it, and `fgos keeper run` output and
   `.fgos/runtime/keeper/cleanup-kept.json` name what stays. The lead still removes its own merged phase worktrees.
3. `fgos-supervisor`: these cleanups are not its chores. It keeps `git recover` and `fgos land --catch-up` for a stuck main.
4. `owner-communication.md`, "Missing hands": take the worktree removal out of the list of things to raise.
5. Phase 1 closes `friction show` to every head but the coach. In `_shared/catchup-self-recovery.md` read the record with
   `fgos friction list` instead, and in `_shared/friction-capture.md` say that only the coach reads private detail back.
6. Fix any other text the search finds that asks someone for one of these cleanups. A file outside the footprint needs
   `fgos supervisor widen` first.

Edit the sources only; phase 7 regenerates the rendered copies.

## Verify

The search above finds no text that asks the owner, the supervisor or another head for one of these cleanups. The tests under
`test/skills/` that `fgos coding test run --base <branch point>` selects show no new red, apart from rendered copies.

## Rollback

`git revert` of the phase commit.
