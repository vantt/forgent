# Closing report: backlog facts and text live in the record

Plan `261231-1228-backlog-view-off-main`, landed on main on 2027-01-02 at 13:18 as `912c19a175`. It takes effect when a
release that carries it is activated; the release that runs today still has `fgos backlog checkpoint`.

## What is delivered

- The event record holds the facts and the text of every backlog row. A machine shows a row that is not on main yet.
- A head closes its plan and the rows of that plan in one write.
- `fgos backlog print` writes a dated copy to main. `fgos backlog checkpoint` is gone, with no alias.

## Evidence

- The pre-land verify passed on tree `e27725daa2` against `db2ec17c0c`: plan contract, authority, format, citations,
  clippy and the affected tests (8,996 tests). Two tests were red at first and green in the rerun:
  `doc_check::a_projects_command_that_crashes_...` and `run_loop::a_batch_throws_the_failure_...`.
- The command and result of each criterion are in `integration.md`. Ten tests skip themselves inside a unit's cage
  (criteria 12 and 13, and the close from a head's window); the host runs them, and the cargo part of the host runs of
  `c9e49eea25`, `4648949db4` and of the closing verify was green. The command of criterion 13 in `plan.md` is wrong; the
  right one is `cargo test -p fgos --test all approved_commit`.

## Accepted by the owner on 2027-01-02

Two core criteria are met in meaning and not by their letter. The owner accepted both in chat before the plan closed.

- Criterion 15: 7 of the 2,119 compared files also lose a doubled blank line beside a heading. No text is lost.
- Criterion 8: the lock registry keeps three lines of the retired lock `work-item-checkpoint`, so a hold an older
  release left can still be listed and freed. No code calls it.

## Not done

- The rollback was rehearsed without an older release: its part was played by hand. The live-proof row asks for the real
  rehearsal before the text is copied, because going back is harder after the copy.
- The review of the last commit (`36d72f28c7`, 20 test lines removed) has one pass; the second seat did not run, because
  its Gemini account must be verified by its owner.

## Follow-up rows

| Row | What | Owner |
|---|---|---|
| `p-4ho6e5agwo` | Criteria 14 and 19, and the rollback rehearsal. First look 2027-01-04 15:00 (+07:00); when the release is not active on both machines by then, the date moves to 24 hours after activation | supervisor |
| `p-yct5h6vfab` | `two_clones_meet_through_window_refs_...` was red twice on one host run and green in the next one on the same commit; cause not known | open |
| `p-v4olutvemr` | A lead can only throw away a unit's open merge, not continue it | open |

Seen and left alone: `fgos-store-sqlite` `eight_processes_...` is red on a loaded machine (`p-jjtybtdbvd`); the comment at
`packages/git/rust/src/lib.rs:11` still names a client that holds the slot; `npm run build:skills` exits 1 in a linked
worktree because `.fgos/installation` is a symlink there.

## Tests removed

`deleted-tests-phase-09.md` names each test that went with the checkpoint and the test that owns its behaviour now.

## Cleanup

The worktrees of phases 1 to 4, 6, 7 and 9 are removed. When this report was written, these stayed:

- worktrees of phases 10 and 11: `worktree-worker-state-preserved` (their `rules.json` on disk differs from the commit);
- worktree of phase 5: `worktree-live-cwd-preserved`;
- the plan worktree, and the merged local branches, which the plan's claim covers until it is `done`.

Every one of them is merged. The keeper removes what its rules allow after the close.
