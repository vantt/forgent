# Approval on the branch, a discussion on record at birth

Capability: `code:implement`. Decision D4. Criteria 12 and 13 of [plan.md](plan.md).

## Inputs

- `backlog_host.rs`: `check_approval`, `discussion_names`, `approval_questions`, `spent`. `questions.rs` and `packages/questions/rust/src/refcheck.rs`: how a `discussion:<topic>#Q<n>` ref is checked and where `branch` and `commit` are recorded.
- `head_claim.rs`: the claim of a row and its discussion at a head's start. `packages/run-supervisor/rust/src/head_relay.rs`: what `session finish` lists as outstanding.
- `core/skills/fgos-shaping/references/exits.md` and `new-discussion.md` (read only here; phase 9 changes them).

## Files it may write

The footprint of phase 7 in `plan.md`.

## Steps

1. An approval question asked from a worktree records the branch commit it is about. The ref check reads the document from that commit when main has none.
2. `settled` is accepted when the owner approved, the document is on main, and what landed is what was approved: the discussion's directory at the approved commit equals the one that landed, apart from the status line and marker and a log entry that records the approval.
   A merge of main into the branch changes neither. Any other difference is refused with the changed file and "ask again". Record both commits with the status, in its `reason`.
3. A question with no recorded commit (asked before this change, or by a planner) is judged as today.
4. A head that makes a discussion records it at once: status `open`, its source row link and its claim. `discussion_names` then finds a discussion that has no directory on main.
5. `session finish` counts a landed, approved discussion as done without asking for a checkpoint.
6. Tests: `approved_commit_*` (before the land, after a merge of main, a changed criterion, an old question) and `new_discussion_on_record` on two machines.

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
