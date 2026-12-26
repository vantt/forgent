# Closing report: a shaper answers a question named by its discussion directory

The fix is on main as `bb8e43f9e2` (branch `fast-p-xlsrv65xxn/plan`, tip `ec097d86f6`, land ticket
`c-18909-1798253804404`). It reaches shapers with the next activated release.

## Change

`is_own_discussion` (`packages/questions/rust/src/refcheck.rs`) now also accepts the exact directory name of the
caller's discussion branch. Stripping the id from the question's ref was rejected: two discussions can share a topic,
and the id tells them apart.

## Evidence

| Criterion | Result | Evidence |
|---|---|---|
| 1, both ref forms, other discussions refused | met | the owning test failed before the fix at `store_usecases.rs:763` and passes after (34 of 34), and passes again in ticket `c-10656-1798223290153` |
| 2, pre-land verification | no new red; the verification itself ended red | same ticket, tree `25a8db5453`: plan contract, authority, format and citations passed; three `apps/fgos` tests failed |

Review: a `code-reviewer` found nothing blocking. Accepted: the recorded-branch condition had no proof; fixed by one
test line, seen failing with the condition removed, rechecked by the same reviewer. Rejected: the moved `by`/`via`
assertion (the socket test in `questions_head.rs` still checks it) and the doc comment wording (it is accurate).

## The three red tests are the trunk's

`backlog_add` (text-over-cap), `questions_head` line 647 and `supervision_verbs` line 1806 (socket path too long) are
row `p-z2tm25dzm5`. They failed at the same lines in ticket `c-10133-1798219574766`, on a tree without this change whose
code differs from this branch point only in terminal control and mailbox. The branch point itself was not run. The Node test
`door-fixtures` timed out once and passed on its rerun. The run of the second unit also met the `max_discoveries` red of
row `p-mg74o2g2lf`: it reads the machine's real worker lanes, so it fails whenever all are held.

## Deviations

- The first writing unit ended `held-low-disk` before its two review seats started; the subagent review replaces them.
- Case `wf-run-1798220395242-535d186a` never reached `child-verified`, and its gate was not run; the host verification of
  the whole tree stands in for it.
- Main came in by merge through `fgos run --sync`, not by rebase. The installed release refuses `--note` from a head, so the
  land carries no note.
- Not replayed on a live shaper session.

## The land

The land waited from the first refusal (`main-checkout-dirty-overlap`) until the five machine-written files in the main
checkout were clean again (`q-uxe5fdm7xr`, which ended on its default, not on an owner answer). Main had moved 66 commits
by then, none touching the three files, so there was no sync and no second verification.

Nothing is left for this plan.
