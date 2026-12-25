# Fast lane (`lane: fast`)

A fast job is one the owner need not see before it is done: it can be reverted and changes nothing that is the owner's
to decide (no new command, contract, config key, permission or rule, and no answer to wait for). Its plan was rendered
from one backlog row by `fgos supervisor fast-lane <row>`: one phase, footprint the plan directory only. Its workflow is
`coding/fix-fast` (`fgos workflow show coding/fix-fast`): you do the work, another model reviews it once, you verify and
land. No worker, no coordination case, no plan check, no phase branch, no shaper, planner or approval. The bound of the
small fix in `core/agents/lead.yaml` is the normal path's; here the limits are the fast lane's.

Claim the plan and set it `running` (`fgos-workflow`, "Leading a plan", "Start"), read the row
(`fgos backlog show <id>`) and the generated phase file, then:

1. **Widen once:** `fgos supervisor widen <dir> --phase 1 --path <p> [--path <p> ...] --criterion 1`, naming every path
   the change needs, and read its ticket. A wrong widen still waiting is taken back with
   `fgos supervisor widen <dir> --phase 1 --path <p> --withdraw`.
2. **Do the work** in your plan-branch worktree (`<plan dir name>-plan` on `<plan slug>/plan`, made before you
   started). Edit only the widened paths and what `verify.regenerate.run` rewrites. Test your change there; a build
   goes to the shared build target your session was given. Commit from inside the worktree with
   `fgos session save <path>... --message <text>` (paths relative to the worktree).
3. **One review**, by a model other than yours and at the rigor the workflow's `review-item` declares:

       fgos run "<brief>" --capability code:review --rigor high --worktree <plan-branch worktree>

   The brief names the plan and its row, asks for a verdict on `git diff origin/<target>...HEAD`, and asks in so many
   words: **is this still a fast job?** Read the ticket with `fgos request result <id> --wait 110`. If the reviewer ran
   on your own model, run it again on another (`--provider`). A blocking finding gets one fix round, then the reviewer
   reads that diff too. You never review your own work.
4. **Verify** as the domain doctrine's pre-land verification says, without its closing gate step (a fast plan runs no
   `fgos release check`), then `fgos plan-branch-push` and `fgos land <plan slug>/plan --note <text>` (the note, as the
   skill's "The land note" says).
5. After the land set phase 1 `done` and the plan `done` (`fgos backlog set plan:<dir> --status done`). The next
   checkpoint closes the row, so a `keepOpen` the plan needs must be on main before that `done`.

A land refused because the target moved: sync it into the plan branch, verify again, land again:

    fgos run --sync origin/<target> --worktree <plan-branch worktree> --writes <paths>

A fast plan's lead needs no case for this sync. A conflict starts a worker on the conflicted files; when it cannot
finish, `fgos run --resume <unitRunId> --abort-sync --worktree <path>` and escalate.

**Escalate** when the job is no longer fast: the widen answers `fast-lane-not-small` (never retry a narrower widen to
slip under it), the change needs an owner question or anything from the list at the top, the reviewer says it is not
fast, a blocking finding remains after the fix round, or you have no plan-branch worktree. Set the plan `withdrawn`
(`fgos backlog set plan:<dir> --status withdrawn`, landing the plan directory with `fgos land --paths` if its text
changed), raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "fast-lane-escalated <row>:
<rule>; worktree <path>"`, and keep the worktree. The row then goes the full path; nothing is lost.
