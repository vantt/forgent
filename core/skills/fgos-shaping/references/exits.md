# Settling or pausing a discussion

Each exit lands the branch once, `fgos land --branch <your branch>` (`git branch --show-current`), with the text and
its final status together: `status:` and the `discussion:` marker both say `settled` or `paused`. The record is set
after that land (`fgos backlog set discussion:<ds-id> --status paused|settled`); the lines in the file are your copy of
it, never the record. This skill invokes no planning or implementation skill itself.

- **Settled, hand to the planner.** Every point is either settled with a D-ID
  or listed as open with what blocks it. The block holds: outcome, constraints,
  non-goals, acceptance criteria; the open points that block only some parts (with the `q-` id of each question still
  open: `session finish` lets only the listed ones stay); the domains; and the source ids. A separate planner run
  takes it, per `core/skills/_shared/plan-contract.md`. In this order:
  Before asking, apply [`value-facts.md`](../../_shared/value-facts.md) to the source row and write a changed effort or
  risk; refresh the footprint through `fgos-researching` only when a decision changed what is touched.
  1. Write the `## Hand-off` block at the top of `DISCUSSION.md` and save (`fgos session save`). Do not land yet.
  2. Ask the owner from your worktree and end the turn: `fgos questions ask --input <file|-> --ref "discussion:<topic>#Q<n>"` (the topic
     or directory name, never the short id), in the five-part form, at stage `approve-end-state`, the first option
     labelled exactly `Approve`, `parts.default` "The discussion stays open.", no `deadline`. The text states the worst
     case and what was not checked, and carries everything that needs the owner's word. `parts.scope.allows` is not
     empty: the door adds there the digest of the text you saved.
  3. On `Approve`: `fgos questions ack <q-id>`. Add to the §5 log (the end of the file where there is none) exactly the
     line `- YYYY-MM-DD, <q-id>, Approve`, set `status:` and the marker to `settled`, and change nothing else: any other
     difference from the approved text is refused and needs a new question. Save, land, then set `settled` through the
     door, never before: a planner is woken by it and reads `main`. Then `fgos session finish`.
  4. On anything else: ack it, revise, save and ask again. On no answer (the default applied): the discussion stays
     open; do not ack, set or finish.
- **Pause.** No approval question. Update the §1 recap so the thread can resume days later, set `status:` and the
  marker to `paused`, save, land, set `paused` through the door, then `fgos session finish`.

`fgos session finish` is a shaper head's last step (another session has none). It answers one `FINISHED` line, and the
host closes the pane and frees the build output; the delivered worktree stays for `cleanup.ttlDays` days, then the keeper removes it. `finish-outstanding` lists what still keeps the session open:
deal with each and call again. Any other answer (the active release does not know the verb yet): cancel a question the
call filed, raise `coordination-help` and stop.

A domain overlay may add its own exits (for coding, a native-first hand-off
into planning for an existing work item).
