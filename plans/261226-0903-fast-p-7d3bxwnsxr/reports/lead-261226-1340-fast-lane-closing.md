# Closing report: a paths land no longer walks the whole checkout for ignored files

The fix is on main as `254331f245`. A commit limited to named paths now asks Git for ignored files only under those
paths. The timing on fg-server that criterion 1 also asks for is not taken; it is row `p-vuki5lfk5o`.

## Cause

`written_ignored_paths` passed the needed paths together with an exclusion for `.fgos`. With that exclusion Git stops
limiting its walk to the paths and reads the whole checkout. Moving the exclusion last helps only when all paths share a
parent directory. Now a read limited to paths carries no exclusion, `.fgos` paths are dropped first, and only a write of
the whole repository, such as `**`, keeps the exclusion.

## Evidence

| Criterion | Result | Evidence |
|---|---|---|
| 1, no walk of the whole tree | met | the new test visited 305 directories before the fix (store of 300) and fewer than 30 after; the case of a refused hook was not seen red on its own |
| 1, same refusals | met | all 50 scoped-commit tests pass, no existing assertion changed |
| 1, timing on fg-server | not taken | `p-vuki5lfk5o` |
| 2, pre-land verification | ended red on five trunk failures, no other | ticket `c-13623-1798263716483`, tree `a30a182175`, 6396 tests |

On fg-server2 at load about 7, for two paths in different top directories: about 153,700 directories and 1.2 to 3.3 s
with the exclusion, 4 directories and about 5 ms without it. This is the Git read alone, not a whole land.

Two reviewers other than the author, a reviewer and a red team, passed the change with no finding.

## The five red tests are the trunk's

All five fail because the temp path of the verify step is too long for a socket or a title (`p-z2tm25dzm5`):
`backlog_add` 1, `questions_head` 1, `supervision_verbs` 1, mailbox `nudge` 2. The same built binaries pass four of
them with a short temp path. `questions_head` ends early inside a head sandbox, so its pass there proves nothing; its
error in the ticket is the same path limit. They were not run on a checkout of the branch point.

## Deviations

- The landed branch is `261226-0903-fast-p-7d3bxwnsxr/p01`, not `/plan`: the first worktree could not take main in because of a hidden
  generated file (`p-e3arjew7jh`). The change is the reviewed one, line for line.
- That needed a second case, opened inside what was left of the approved frame.
- The integration gate of the case was not run: it runs the same `fgos coding verify` that had just run on that tree.
- One verification ended after 36 minutes without running a test (`p-o7hhd7t7ty`; same root as `p-oklrfq6t22`).
