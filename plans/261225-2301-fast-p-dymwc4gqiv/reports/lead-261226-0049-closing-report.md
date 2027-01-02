# Closing report: pack_release tests under a lead's run

The two pack_release tests no longer fail when the process that runs them carries `FGOS_HEAD_ROLE`. The fix landed on
main as `0c40a165db`: one line, `.env_remove("FGOS_HEAD_ROLE")`, in `Scene::host` of `apps/fgos/tests/pack_release.rs`.
No production code and no assertion changed.

## Evidence

| Criterion | Result | Evidence |
|---|---|---|
| 1, variable set | before: 2 failed, 1 passed; after: 3 passed | unit runs `unit-run-1798216465465-ca9f5c7a` and `unit-run-1798218766855-2ffcc37c`; the reviewer read the raw output of the first |
| 1, variable not set | 3 passed before and after | the same two runs |
| 2, pre-land verification | no new red; the verification itself ended red | ticket `c-10133-1798219574766` on tree `343875ddfc`: plan contract, authority, format and citations passed, the three pack_release tests passed, three other tests failed |

The plan check passed. A `code-reviewer` approved the diff with no blocking finding.

## The three red tests are the trunk's

The branch differed from its branch point `0b16905035` by the one line above, and none of the three test binaries
includes that file. Commit `ffa4dac90e`, already in the branch point, made the shared test temp directory one level
deeper, and under the verify step's `TMPDIR` the paths no longer fit:

- `backlog_add`, `shell_metacharacters_in_the_title_reach_the_file_as_text`: title over 200 characters. Rerun with the
  same binary: passes with a short `TMPDIR`, fails with a long one.
- `supervision_verbs`, `old_mail_survives_a_missing_holder_...`: socket path of 108 characters, 107 fit. Rerun: the same.
- `questions_head`, `a_head_sandbox_answers_the_start_ritual_...`: socket path of 111 characters, computed from the
  source. The test returns early inside a head sandbox, so a rerun there proves nothing.

The tests were not run on a checkout of the branch point. One Node test, the event-store census in
`test/event-store/door-fixtures.test.mjs`, timed out once and passed on the retry.

## Deviations

- Both unit runs ended `held-low-disk` after their writer finished, so the case `wf-run-1798216383474-1d9cdb34` never
  reached `child-verified` and its gate was not run. The host verification of the landed tree stands in for both.
- Main came in by a merge (`fgos run --sync main`), not a rebase: a confined lead cannot write `.git`.
- The red team of the second run answered `blocked` because its sandbox could not run cargo; it found no defect. The
  reviewer seat of that run hit a provider limit and gave no verdict.

## Left open

- `p-z2tm25dzm5`: the three red tests. `p-phzosj6tal` already covers the `supervision_verbs` one.
- `p-fckq7laghm`: the same scene still passes on two head ticket variables (review finding, deferred).
- `p-zplw3k6ip3` describes the bug fixed here and is not cited by this plan, so it does not close with it.
