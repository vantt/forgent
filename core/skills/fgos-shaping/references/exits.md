# Settling or pausing a discussion

Both exits write the `discussion:` marker and a `## Hand-off` block at the top of `DISCUSSION.md`, save it and land the
branch with `fgos land --branch <your branch>` (`git branch --show-current`). A discussion made on this branch is named
on its source row after that land (`new-discussion.md`, Make it, step 5). A discussion lands saying `open`, in its `status:` and its
`discussion:` marker alike: a landed file never carries `settled` into the record. The status goes through the door
(`fgos backlog set discussion:<ds-id> --status paused|settled`), and the marker in the file is the render of that
status, never the record. This skill invokes no planning or implementation skill itself.

- **Settled, hand to the planner.** Every point is either settled with a D-ID
  or listed as open with what blocks it. The block holds: outcome, constraints,
  non-goals, acceptance criteria; the open points that block only some parts (with the `q-` id of each question still
  open: `session finish` lets only the listed ones stay); the domains; and the source ids. A separate planner run
  takes it, per `core/skills/_shared/plan-contract.md`. In this order:
  Before landing, apply [`value-facts.md`](../../_shared/value-facts.md) to the source row and write a changed effort or
  risk; refresh the footprint through `fgos-researching` only when a decision changed what is touched.
  1. Save and land. Set `settled` only after the branch has landed and `DISCUSSION.md` is on `main`: never wake a
     planner on a discussion that is not there yet.
  2. Ask the owner and end the turn: `fgos questions ask --input <file|-> --ref "discussion:<topic>#Q<n>"` (the topic
     or directory name, never the short id), in the five-part form, at stage `approve-end-state`, the first option
     labelled exactly `Approve`, `parts.default` "The discussion stays open.", no `deadline`. The text states the worst
     case and what was not checked, and carries everything that needs the owner's word. Changing the outcome or a
     criterion after approval means asking again.
  3. On `Approve`: `fgos questions ack <q-id>`, set `settled` through the door, run `fgos backlog checkpoint` once, then `fgos session finish`. A checkpoint that is refused or cut off never blocks finishing: the next one renders the same facts. This answer
     is not written back into the file: the question store holds it, and `session finish` refuses a worktree with
     work that is not in the trunk.
  4. On anything else: ack it, revise, save, land and ask again. On no answer (the default applied): the discussion
     stays open; do not ack, set or finish.
- **Pause.** No approval question. Update the §1 recap so the thread can resume days later, save, land, set
  `discussion: paused` through the door, run `fgos backlog checkpoint` once, then `fgos session finish`.

`fgos session finish` is a shaper head's last step (another session has none). It answers one `FINISHED` line, and the
host closes the pane and frees the build output; the delivered worktree stays for `cleanup.ttlDays` days, then the keeper removes it. `finish-outstanding` lists what still keeps the session open:
deal with each and call again. Any other answer (the active release does not know the verb yet): cancel a question the
call filed, raise `coordination-help` and stop.

A domain overlay may add its own exits (for coding, a native-first hand-off
into planning for an existing work item).
