# Fast lane (`lane: fast`)

A plan whose frontmatter says `lane: fast` was rendered from one backlog row by `fgos supervisor fast-lane <row>`: one
phase, footprint the plan directory only. Read the row (`fgos backlog show <id>`) and the generated phase file, then:

1. Widen once: `fgos supervisor widen <dir> --phase 1 --path <p> [--path <p> ...] --criterion 1`, naming every path the
   change needs, and read its ticket. A wrong widen still waiting is taken back with
   `fgos supervisor widen <dir> --phase 1 --path <p> --withdraw`.
2. One unit in one phase worktree (`<plan slug>/p01`, forked from the plan branch as for any plan), inside its case, run as `implement-item` with the `reviewed` pattern. Its review seat
   is the one review: call a `code-reviewer` subagent only when the final diff has a part no reviewed unit judged (a
   seat that gave no verdict, a fix unit or edit outside a reviewed unit), and only on that part. At most one fix unit
   for blocking findings. The case frame is approved at admission: propose the slice and open ONE case with
   `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, the
   numbers the phase file states. Never ask the owner for the frame or for the plan's approval. `workflow start` refuses
   `frame-over-fast-lane` above that frame or without both counts: open the case with the frame the phase file states,
   each count named once. A spent frame is `fast-lane-escalated` (below), never a second case.
   A `plan-validated` refusal `receipt-evidence-missing` names `evidenceGaps`: fix only those lines (the form is in
   `domains/coding/task-specs/check-plan.md`) and rerun
   once; it is a shape refusal, never a finding about the plan.
3. Bring the phase back to the plan branch (`SKILL.md`, "Bringing branches together"). Its syncs need the
   plan-branch worktree's own case, at the same frame: that case is beside the one phase case of step 2, and only its
   plan check spends a dispatch.
4. The closing gate is the domain doctrine's pre-land verification without its closing gate step, then
   `fgos land <plan slug>/plan --note <text>` (the note, as the skill's "The land note" says); a fast plan runs no `fgos release check`. After the land set the plan `done`
   (`fgos backlog set plan:<dir> --status done`); the next checkpoint closes the row, so a `keepOpen` the plan needs
   must be on main before that `done`.

Escalate instead when the plan check is `blocked`, the widen answers `fast-lane-not-small` (a widen past the fast-lane limit: never retry a narrower
widen to slip under it), the change needs an owner question, a new contract or component, or a blocking finding remains
after the fix unit: set the plan `withdrawn` (`fgos backlog set plan:<dir> --status withdrawn`, landing the plan
directory with `fgos land --paths` if its text changed), raise
`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "fast-lane-escalated <row>: <rule>; worktree <path>"`,
and keep the worktree. The row then goes the full path; nothing is lost.
