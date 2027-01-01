# Approval on the branch, a discussion on record at birth

Capability: `code:implement`. Decision D4. Criteria 12 and 13 of [plan.md](plan.md).

## Inputs

- `backlog_host.rs`: `check_approval`, `discussion_names`, `approval_questions`, `spent`. `questions.rs` and `packages/questions/rust/src/refcheck.rs`: how a `discussion:<topic>#Q<n>` ref is checked and where `branch` and `commit` are recorded.
- `head_claim.rs`: the claim of a row and its discussion at a head's start. `packages/run-supervisor/rust/src/head_relay.rs`: what `session finish` lists as outstanding.
- `core/skills/fgos-shaping/references/exits.md` and `new-discussion.md` (read only here; phase 10 changes them).

## Files it may write

The footprint of phase 7 in `plan.md`.

## Steps

1. An approval question asked from a worktree carries a digest of the discussion's directory: every file, with the status line and the `discussion:` marker blanked. The door adds it as one fixed line, `Approved text: sha256:<hex>`, to `parts.scope.allows`, the way the run frame is a line there; it is read back the same way, and a line the asker wrote is refused. No field is added to the question event: the question structs refuse unknown fields, so an old release would lose the question for good. The other machine needs no commit it does not have. The ref check reads the document from the worktree when main has none.
2. `settled` is accepted when the owner approved, the document is on main, and what landed is what was approved: the digest of the landed directory equals the recorded one. One extra log line of a fixed form (date, question id, `Approve`, nothing else) is ignored; free text there is a difference.
   A merge of main that does not touch the directory changes nothing. Any difference is refused with the changed file and "ask again". Record the approved and the landed commit in the status `reason`.
3. A question with no digest (asked before this change, or by a planner) is judged as today.
4. A head that makes a discussion records it at once: status `open`, its source row link and its claim. `discussion_names` then finds a discussion that has no directory on main.
5. `session finish` counts a landed, approved discussion as done without asking for a checkpoint.
6. Tests: `approved_commit_*` (before the land, after a merge of main, a changed criterion, free text in the log line, an old question, settled from the other machine, and the event read by the question structs of `base`) and `new_discussion_on_record` on two machines.

## Verify

```bash
cargo test -p fgos-questions
cargo test -p fgos --test questions_verb
cargo test -p fgos --test all head_session
fgos coding test run --base <branch point>
```

Pass: all green, and both named groups ran.

## Rollback

Revert the phase's commits on the plan branch.
