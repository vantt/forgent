---
contract: plan-v1
title: "The comments about the CACHEDIR.TAG writer say what the code does"
status: running
blockedBy: []
lead: head:lead-forgent-270101-1732-cached-ac984
host: fg-server2-jdp2bv
base: 7eda40a5e058f5090bbe59871a70425ce81f9132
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
| docs of `mark_head_dir` and `mark_real_dir`, `packages/distribution/rust/src/targets.rs` | the marker is written when there is none | an incomplete marker (a plain file holding only the start of the signature, or nothing) is also completed, by the same call; other content is left alone |

## Acceptance criteria

1. [core] The comment above the writer's test in `packages/git/rust/tests/land.rs` names
   `a_head_target_is_listed_and_trimmed_to_its_own_budget_unless_a_process_uses_it` and
   `two_idle_targets_together_free_only_the_floor_shortfall` as proof of the empty case, and says they are the proof
   that is not limited to Linux. Check: read the comment; `rg -n "fn <name>" packages/distribution/rust/tests/targets.rs`
   finds each name.
2. [core] The doc comment of `write_cachedir_tag` says that a failed create or first write, and a failed reopen or
   write of the repair, is returned as an error. Check: read it against the function body.
3. [core] The doc comments of `mark_real_dir` and `mark_head_dir` say that an incomplete marker is completed,
   where incomplete means a plain file holding only the start of the signature, or nothing.
   Check: read them against `write_cachedir_tag`.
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
| 1 | [Correct the comments](phase-01-correct-the-comments.md) | - | `packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `packages/distribution/rust/src/targets.rs` | 1 | done |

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

Reader: a fresh agent that did not write the plan, on 2027-01-01, given only the plan, the row and the code.
Worst case: a reworded comment is still inexact and the review misses it, or a land conflict in comment lines; runtime
behaviour cannot change while criterion 4 holds. The only formula is 301 bytes plus the signature, and it matches the fixture.
Not checked: no test or build was run, so the trunk's present health is unknown; writes in a worker sandbox were not
tried; the lead's permissions were read from the files; the two named tests were not run on macOS or Windows.

| finding | disposition |
|---|---|
| The phase asks for "no new red", but `fgos coding test run` does not compare with the base | accepted: the phase judges its own red by hand against the base, and `fgos coding verify` does the comparison before the land |
| The comment-only check does not see files outside `packages/` | accepted: it covers the whole branch except this plan's directory |
| "Incomplete" is looser than the code, which completes only a strict prefix of the signature | accepted: criterion 3 and step 3 define the word |
| The conflict risk named one file and called draft plans active | accepted: both draft plans and their files are named |
| A failed reopen is also returned, but criterion 2 and step 2 left it out | accepted: both name it |

## Risks and rollback

- Two draft plans list the same files: `261226-1516-land-fsync-and-candidate-cost` (`packages/git/rust/src/land.rs` and
  `packages/git/rust/tests/land.rs`) and `261226-1743-developer-build-cache-budget`
  (`packages/distribution/rust/src/targets.rs`). A conflict is met at land; this side changes comment lines only.
- Rollback: revert the single land commit.
