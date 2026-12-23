# Lead report: the land overlap fix leaves the fast lane (p-gfclyktgb4)

**Outcome.** Nothing was landed. The change works for ordinary files, but one reproduced blocking defect remains after the single fix unit, so the plan is withdrawn from the fast lane and the row goes the full path.

## Where the work is

- Worktree `/home/vantt/projects/forgent-worktrees/261223-0541-fast-p-gfclyktgb4-plan`, branch `261223-0541-fast-p-gfclyktgb4/plan`, tip `badf146c13`. It carries a merge of main at `f2585a3b2a`; main has moved since.
- **Uncommitted there:** the second round's edits to `land.rs`, its test, the git spec and the census (a `.gitattributes` guard). No reviewer saw them. Do not remove the worktree.
- Case `wf-run-1797979532112-b0de2b5a` is still open: closing it needs the owner's grant.
- Findings and how each was settled: [dispositions.md](../dispositions.md). The slice rule: [slices.json](../slices.json).

## What blocks

The change writes the old version of an accepted file back, so that `read-tree -m -u` can then write the incoming one. When Git does not see the rewritten file as clean, `read-tree` refuses after main has already moved, and recovery repeats the failure. The old code refused before main moved, so for those files the change is a regression.

Three causes were found one after another: a clean filter that changes the old blob (fixed in `badf146c13`), a smudge filter that does not round-trip (open), and a `.gitattributes` restored beside other files (only in the uncommitted edits). They share one cause: the restore itself.

## Recommendation for the full path

Do not write the file back. For an accepted path, put the incoming entry in the index (`update-index --cacheinfo`) and leave the working file alone. `read-tree -m -u` keeps an index entry that already equals the incoming one.

- **Checked:** Git-only probe in two scratch repositories (a smudge filter that does not round-trip; a CRLF blob under `text`), each with an untracked file equal to an incoming new file. `read-tree` exited 0, the index equalled the new `HEAD`, and the tracked file's working bytes were unchanged.
- **Expected gain:** no filter or attributes check, no rewritten or deleted file when a later step fails, and no window in which an editor's save is overwritten.
- **Still to work out:** the receipt (a staged path makes `refresh_index` answer dirty, so it would read `pending`), the old-checkout fingerprints that recovery compares, and a crash between the index write and the ref move. None of this was tried in the driver.
- **Needs a decision in the new plan:** criterion 1 says the door "restores that one path". This design does not, so the criterion's wording has to change.

The judging step (`judge_overlapping`), the moved callers and most of the owning test can be reused.

## Evidence

| Check | Result |
|---|---|
| Land tests at `badf146c13` (reviewer seat) | `fgos-git` land 37 passed, `land_push_catch_up` 30 passed, `fgos-land` land 71 passed; clippy and fmt clean |
| New test against the old behaviour (implementer's claim) | fails, as it should |
| Smudge-filter case (red-team seat, real driver) | `checkout-recovery-required`, `HEAD` moved: the open defect |
| Pre-land verification (criterion 2) | not run, because the branch was not going to land |

## Friction

Both rework rounds got "seat reported findings" without the finding text. The first lost its round, and the second fixed a different defect from the one reported.
