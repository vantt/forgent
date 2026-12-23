# Dispositions: case wf-run-1797979532112-b0de2b5a

## Clarity judge (unit-run-1797979537820-6a5f234f, 2026-12-22, pass)

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | A restored path stays at the old content when a later step fails before the ref moves | accepted, option A | No write-back code: the bytes are in the incoming commit. The limit is stated in the git spec; the slice says so |
| 2 | The early checks compare with the branch source, not the merged candidate | accepted, no change | The check under the lock judges again against the candidate |
| 3 | The scan returns at the first hit | accepted | The slice says to judge every overlapping entry first |

## Plan validation, first run (unit-run-1797979659163-5208d94b, 2026-12-22, `policy-refusal`)

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | Seven write paths exceed the plan's limit of six files | rejected | The limit is the fast lane's `maxFiles`. Its counter (`domains/coding/rust/src/plan/fast_lane.rs`) skips the files `verify.regenerate.files` lists, and `packages/git/contracts/mutation-census.v1.json` is one. Six files count, and the widen door admitted this exact set (ticket c-19267-1797979474151, exit 0) |
| 2 | The impact-analysis score cites only the capability command; no impact query was run | accepted | Query run by the lead, results below; the rerun cites them |
| 3 | An absent index entry was accepted even when the old tip holds the path, so a staged deletion would be overwritten | accepted | The slice now accepts an absent entry only when the old tip lacks the path too |

### Impact analysis (GitNexus 1.6.12, run by the lead)

- `gitnexus impact land_gate --direction upstream --repo forgent`: risk LOW, 2 direct callers, 1 module.
- `gitnexus impact main_checkout_overlap --direction upstream --repo forgent`: target not found, risk UNKNOWN: the index does not hold this symbol, so its blast radius rests on the text search below (weak proof, named as such).
- `grep -rn` over `packages` and `apps`: `main_checkout_overlap` is called by `land_gate` (`packages/git/rust/src/land.rs`), `refuse_early` (`packages/land/rust/src/land.rs`) and one test in `packages/git/rust/tests/land.rs`. `land_gate` is called by `prepare_land`, `publish_land_with_settle` and `catch_up_once`, one more than the index lists.

## Plan validation, second run (unit-run-1797980104284-f01601c2, 2026-12-22, `plan-validated` achieved)

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | The GitNexus index is 4,982 commits behind, and the impact score does not say so | accepted | Posture is degraded: the LOW result for `land_gate` is stale, weak proof. The blast radius rests on the text search of callers, which both reviewers repeated, and on the compiler, because the changed signature breaks any caller left behind |
| 2 | Commit `e7880558e5` changed tracked files during a read-only validation | rejected | It is a backlog checkpoint of another session, which rendered this plan's widen; the validation wrote nothing |

## Implementation (unit-run-1797980540341-6c6e2c35, 2026-12-22, commit 4a0c77c0d5)

The run ended `blocked` because its second round got no text of the red-team finding (runner friction), not because of the code. The reviewer seat passed.

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | `git mv -f b a` over a tracked `a`, with `b` holding the incoming bytes, is accepted | rejected | No byte is lost: `a` already holds the incoming bytes and the deletion of `b`, a path the move does not write, stays staged. Git itself reports this state as `M a` plus `D b`, not as a rename, and it cannot be told from an edit of `a` beside a deletion of `b`, which must be accepted |
| 2 | The owning test does not cover a staged addition that equals the incoming bytes | accepted | Added in the fix unit that also brings the branch up to main |

## Independent review of commit 4a0c77c0d5 (code-reviewer subagent, 2026-12-23)

| # | Finding | Disposition | Action for the fix unit |
|---|---|---|---|
| 1 | BLOCKING. `restore_accepted` takes exit 0 of `git restore` as "clean". When the old blob does not survive its own clean filter (a CRLF blob under a `text` attribute, a non-pointer blob under a filter driver), the restored file is still modified, `read-tree -m -u` refuses after the compare-and-swap, and recovery repeats the same failure. Reproduced with `*.txt text`, `f.txt` stored CRLF, an incoming commit that normalises `f.txt` to LF and changes `a`, and a working `f.txt` already at the LF bytes: catch-up answers `checkout-recovery-required` with the ref moved; the old code refused cleanly | accepted | Refuse `main-checkout-dirty-overlap` naming the path, before anything is written and before the compare-and-swap; file, index and ref stay as they were. Decide it in the judging step, so the early checks say the same. Add this case to the owning test, through the catch-up |
| 2 | A save by an editor between the byte check and the restore is overwritten; an editor takes no lock | accepted as a limit | State it beside the other limit in section 9 step 4 of the git spec. No code |
| 3 | `ls-tree` gets raw paths, so a name that starts with `:` is read as pathspec magic and fails with `git-command-failed` | accepted | Read the paths literally there too, as `ls-files` and `restore` do; one such name in the owning test |
| 4 | No test for a path already staged at the incoming bytes (edit and addition), and none of the refusals goes through the catch-up | accepted | Add a staged edit and a staged addition to the accepted cases; the catch-up refusal is the case of finding 1 |

## Fix unit (unit-run-1797983039727-64adad4e, 2026-12-23, commit badf146c13)

The run ended `execution-failure`: its second round passed, but its edits are uncommitted in the worktree and no reviewer saw them. Both rounds again lacked the finding texts.

| # | Finding | Disposition | Action |
|---|---|---|---|
| 1 | BLOCKING, reproduced by the red-team seat. `clean(old blob) == old blob` does not prove the restored file is clean, because the restore writes `smudge(old blob)`. With a filter that does not round-trip, the catch-up still ends `checkout-recovery-required` after the ref moved | accepted | Open. The one fix unit is spent, so the plan leaves the fast lane |
| 2 | A dirty `.gitattributes` restored beside other paths changes the rules they were judged under, with the same failure | accepted | Handled only in the uncommitted edits |
| 3 | The branch was merged with main, not rebased, and main has moved since | accepted | Open; rebase before any land |
