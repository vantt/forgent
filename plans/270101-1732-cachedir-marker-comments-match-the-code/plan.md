---
contract: plan-v1
title: "The comments about the CACHEDIR.TAG writer say what the code does"
status: draft
blockedBy: []
footprint:
  - plans/270101-1732-cachedir-marker-comments-match-the-code/**
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/distribution/rust/src/targets.rs
source:
  - p-lfac2clw5z
created: 2027-01-01
---

# The comments about the CACHEDIR.TAG writer say what the code does

Mode: tiny

## Outcome

`write_cachedir_tag` completes a `CACHEDIR.TAG` that was written only in part. Three comments still describe it
inexactly (row `p-lfac2clw5z`). After this plan they match the code, so a reader does not simplify away the only proof
of the repair that also runs outside Linux. Only comment lines change.

| Comment | Says now | Code today |
|---|---|---|
| above `write_cachedir_tag_completes_a_partial_marker_and_leaves_anything_else_alone`, `packages/git/rust/tests/land.rs` | the distribution trim tests only mark an absent name | two of them start from an empty marker and count the completed bytes; `packages/git/rust/tests/land.rs` is Linux only, those two are not |
| doc of `write_cachedir_tag`, `packages/git/rust/src/land.rs` | names what is left alone without an error, silent on write failures | a failed create, first write, reopen for the repair or repair write is returned |
| docs of `mark_head_dir` and `mark_real_dir`, `packages/distribution/rust/src/targets.rs` | the marker is written when there is none | an incomplete marker is also completed, by the same call |

## Acceptance criteria

1. [core] The comment above the writer's test in `packages/git/rust/tests/land.rs` names
   `a_head_target_is_listed_and_trimmed_to_its_own_budget_unless_a_process_uses_it` and
   `two_idle_targets_together_free_only_the_floor_shortfall` as proof of the empty case, and says they are the proof
   that is not limited to Linux. Check: read the comment; `rg -n "fn <name>" packages/distribution/rust/tests/targets.rs`
   finds each name.
2. [core] The doc comment of `write_cachedir_tag` says that a failed first write or repair write is returned as an
   error. Check: read it against the function body.
3. [core] The doc comments of `mark_real_dir` and `mark_head_dir` say that an incomplete marker is completed.
   Check: read them.
4. [core] No code changes: the command under Verify of the phase file prints no changed line that is not a comment.

## Non-goals

- Any change to code, fixtures, test names or assertions.
- Other comments about the marker; the row names these.
- A changelog entry: a user of fgOS sees no difference.
- Regenerating a mutation census. The row's note is out of date: since commit `d4f6a66f74` the census is computed when
  it is checked and is not a tracked file.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| corrected comments of the writer and its test | `git` | comments only; nothing new is created |
| corrected comments of the two marking functions | `packaging-distribution` | comments only; nothing new is created |

## Approach

Reword the comments where they stand. Rejected: moving the repair proof into one place or changing the fixtures, because
the row asks for wording only and the two distribution tests are the proof to protect.

| Component | Risk | What proves it |
|---|---|---|
| three Rust files | low: an edit slips into code | criterion 4 |
| wording | low: a new comment is inexact again | the reviewer reads each one against the code |

Prior art: the writer's behaviour and these findings come from `plans/261223-0527-fast-p-vt3mvsap3e` (finding 14 of its
`dispositions.md`). `impact-analysis`: not used, since no symbol changes.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Correct the comments](phase-01-correct-the-comments.md) | - | `packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `packages/distribution/rust/src/targets.rs` | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base origin/main --worktree <path> | lead |
| land the plan branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase, because three comment edits are smaller than the effort of handing them off separately.

## Owner questions

None before the approval question. The supervisor session asked that this plan stay `draft` until stage 3 of
`261226-1826-allocator-ledger-and-board` opens, as a rehearsal; the approval question puts that timing to the owner.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

- Another active plan edits `packages/git/rust/src/land.rs`: a conflict is met at land and only comment lines are
  involved on this side.
- Rollback: revert the single land commit.
