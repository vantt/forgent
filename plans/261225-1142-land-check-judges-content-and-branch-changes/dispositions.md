# Dispositions: phase 1, case wf-run-1798190183349-984b49a5

Reviewed diff: `d216a21fcc..fbbb2de9d2`, then the fixes in `6893c71e8f`.

## Reviews

| Run | Reviewer | Verdict | Ran tests |
|---|---|---|---|
| unit-run-1798190735026-75910bbc, reviewer round 1 | openai | none: the seat never launched (account quarantined); the runner wrongly passed it on as "findings" | no |
| unit-run-1798190735026-75910bbc, red team round 1 | gemini | pass on `686860899e`, no findings | yes: 40, 91 (4 ignored) and 72 passed |
| unit-run-1798196165958-290d1a80 | openai | pass on the full diff, two low findings | no: its cargo target was read-only |
| unit-run-1798196468864-83d0ea28, reviewer and red team | openai, gemini | pass on `6893c71e8f` (F1, F2), no findings | the worker did: `--test land` 40 passed |

## Findings

| # | Severity | Finding | Disposition | Action |
|---|---|---|---|---|
| F1 | low | `docs/platform/git/spec.md:478` promises the candidate is removed; `remove_failed_candidate` can fail, and the code then keeps the candidate and says so | accepted | Fixed in phase 1 by a small writing unit (activity fix-verify-red) |
| F2 | low | `packages/git/rust/tests/land.rs:293` turns every `read_dir` error into zero entries, so the empty-directory assertion can pass unread | accepted | Fixed in phase 1 by a small writing unit (activity fix-verify-red) |
| O1 | low | The zero-wait slot test holds the slot only 300 ms and can fail under load; the reviewer traces it to code this diff does not change | outside this plan | Recorded as friction by the worker; a red at the closing gate is judged against the branch point |

## Runner verification: red on trunk, not from this diff

`cargo test --workspace`, run by the runner outside the sandbox, exited 101 in both writing units.

- Second unit: `-p fgos --test all` gave 321 passed, 2 failed, both in `apps/fgos/tests/pack_release.rs`
  (`end-state-not-approved`).
- Cause: the fixture clears `FGOS_HEAD_PERSONA` but not `FGOS_HEAD_ROLE`, which a run inherits from its lead. With the
  built test binary, both tests fail with that variable set and pass with only it removed. The file is identical on main.
- The first unit's worker saw 18 failures in the same target inside its sandbox. The runner saw 2 outside it, in the
  second unit. The first unit's own failing names were not in its brief.
- cargo stops at the first red target, so the crates after `fgos` were not tested by the runner. `fgos-git` and
  `fgos-land` rest on the worker's and the red team's runs until this is fixed.
- The fix is outside the footprint; raised to the supervisor as trunk red.

## Merge with main, 2026-12-26

Unit unit-run-1798222653847-d88ee115 (solo) merged main at `bfbb4614d7` into the plan branch as `81632c6c5d`.

- One conflict, `docs/platform/land/spec.md`: both sides kept. The lead compared the merged tree with main: the only
  differences are the reviewed ones, and the change under `packages/` and in the Git spec is line for line the reviewed
  diff. An independent review followed, below.
- Worker: clippy exit 0; `fgos-git --test all` (the four named modules) 91 passed, 4 ignored; `fgos-land` 74 passed;
  `fgos-git --test land` 39 passed, 1 failed (O1, the slot timing test), which passed when run alone.
- Runner check `fgos coding test run`: timed out after 35 minutes, no failing test in the kept tail. A lead cannot send
  `--resume` (refused `flag-not-forwarded:--resume`, although `can-i` answers allow), so `fgos coding verify` on the host
  stands in for it.

### Independent review of the merge

unit-run-1798226961810-ca2ea43b (case wf-run-1798225799968-126352eb), read-only, no test run. Verdict: findings. Nothing
lost or duplicated by the merge; the moved gate, the note and the retry paths fit together by reading.

| # | Severity | Finding | Disposition | Action |
|---|---|---|---|---|
| M1 | medium | After a push whose local publish failed, a paths land can answer "nothing to land" from a stale tracking ref; `docs/platform/land/spec.md:131` still promises the refresh | deferred: not from this branch. Main removed the refresh on purpose (`cf5b66e1db`) and left the text | Row `p-oilzfynt3u` already holds it. This plan does not touch that sentence |

Before it, the keeper started three `review-item` runs in the phase 2 case with no phase 2 diff (units 1798226575441,
1798226578544, 1798226805170). All three answered blocked; they say nothing about the code and cost 3 of its 8 runs
(row `p-lhy2h66e5n`).

### Host verification of the merged tree

`fgos coding verify`, ticket c-12314-1798225775019, commit `81632c6c5d`, merge base `e03cc03d5e`: exit 101 in the tests
step; plan contract, authority, fmt and citations pass. `fgos-git` and `fgos-land` are not among the red targets. No red
comes from this branch: `packages/mailbox` and `apps/fgos` are identical to the branch point.

| Red test | Cause | Holder |
|---|---|---|
| `backlog_add` shell_metacharacters..., `questions_head` a_head_sandbox_answers..., `supervision_verbs` old_mail_survives... | temp path too long under verify | `p-z2tm25dzm5`, `p-phzosj6tal` |
| `fgos-mailbox` nudge: a_claude_head_is_written..., a_head_whose_pid... | same; both pass with an 11-character temp dir and fail with a 138-character one, same binary | no test-specific row; same cause as `p-hhhbys4pzz` |
| `supervision_verbs` a_missing_or_invalid_machine_id... | passed in the first pass, failed in the rerun, dirty project under load | `p-6anwe7dr5x` |
| Node "E3 census creates its own repositories" | timeout at 45 s; passed when rerun alone | not red |

`questions_head` passed here with both path lengths, so the path cause rests on its own SUN_LEN message in the log.

## Phase 2, commit `0874b22c16`

unit-run-1798233244019-3154c366 (reviewed; worker claude, red team gemini, reviewer openai): pass in one round, no
findings. The runner's `fgos coding test run` exited 0 in 26 minutes on this tree. The red team ran `fgos-git` and
`fgos-land` itself: green, except the known slot timing test, which passed alone, and two publication tests that lacked
a Git identity in its sandbox and passed once given one.

The lead read the whole code and test diff against the design and criteria 1, 2, 5, 6 and 7. The removal tries (index
write; recovery's search) failed the tests the phase names; only the worker ran them.
`fgos coding authority check --diff e03cc03d5e`: ok, 0 new.

| # | Severity | Finding | Disposition |
|---|---|---|---|
| L1 | low | If `git hash-object` fails on a dirty file, the refusal is `git-command-failed`, not `main-checkout-dirty-overlap` (worker, by reading) | accepted: it still refuses before main moves and no byte is lost |
| L2 | low | If the index write fails after the push, the publish ends in an error instead of a `recoveryRequired` receipt; no test covers it (lead, by reading) | accepted: the door reports the land delivered with a warning, and `fgos git recover` finishes the open chain |

Refresh: the merge of main in this round counts as the refresh before the land point. The 11 commits main gained since
touch no path under `packages/git`, `packages/land` or their specs. Regeneration: the branch touches no generator input
and `cargo fmt --check` is clean. The skill build and the one-door scan were tried in a scratch clone and hit a
60-second limit, so they are not evidence.

Host verification of `0874b22c16` (`fgos coding verify`, ticket c-28605-1798236632309): exit 101 in the tests step; the
other checks pass. Red: only the five long-path tests in the table of the merged tree above, now without the machine-id
test. Every proof test that `plan.md` names passed in this run.

## Closing gate, first land try, second refresh

- Closing gate on `0874b22c16` (ticket c-44417-1798239057834): green, `noNewRed`, all four checks exit 0.
- Land try (ticket c-45776-1798247794434): refused `main-checkout-dirty-overlap` in its first step, nothing pushed. The
  dirty `plan.md` was byte-equal to origin's, the case this plan fixes. The lead restored that file.
- The lead had compared the branch with the local `main`, which was behind. `origin/main` (`8e4f4c844a`) had changed
  `packages/land/rust/src/land.rs`, its tests and both specs. The refresh note under Phase 2 is therefore superseded:
  ticket c-46691-1798247856683 merges origin/main, and the host check and the gate run again on the result.
- `fgos land` from a lead's seat does not carry `--note` (`flag-not-forwarded:--note`); the skill tells leads to use it.

### Second merge, `9aef6606de` (origin/main `8e4f4c844a`)

unit-run-1798247865510-40dffa93 (reviewed; worker claude, red team gemini, reviewer openai): pass, and the runner's
`fgos coding test run` exited 0 in 28 minutes. One conflict, the land spec, keeps both sides. The lead compared the
branch's changes before and after the merge: code, tests, changelog and Git spec are line for line the same.

| # | Severity | Finding | Disposition |
|---|---|---|---|
| F1 | P2 | The worker did not prove that regeneration left `rules.json` and `ledger.json` byte-equal | closed: the red team found no diff of `rules.json` against HEAD, and `ledger.json` is ignored by Git |
| F2 | note | `two_concurrent_lands_into_one_target_serialize` failed twice for the red team under load (slot wait, then `resource-recovery-required`) and passed the third time | not from this merge; green in the worker's and the runner's runs; watched in the host check and the gate |

Main checkout: `q-uxe5fdm7xr` (open, owner) asks to restore five files there, `plan.md` of this plan among them. The
lead had restored that one before reading the question; it was byte-equal to origin. The other four are left alone.

Host verification of `9aef6606de` (`fgos coding verify`, ticket c-48078-1798250361734): exit 101 in the tests step; the
other checks pass. Every plan proof test passed. Red, none from this branch:

- the long-path tests of the first table, and with them `a_head_sandbox_refuses_questions_when_the_grant_lacks_questions_list`
  (`questions_head`, first pass only, the same SUN_LEN error);
- three `fgos-event-store` tests: `kill_append::eight_real_processes...` (row `p-mg74o2g2lf`), and
  `seal_cas_race::two_independent_stores...` and `reader_seal_stress::seeded_interleavings_smoke`, each red in one of two
  passes; two of the three report `EventStoreLockTimeout`. Alone, on the same binary, each passed 3 of 3; the runner
  passed the same tree an hour earlier;
- two Node tests that timed out (event-store census, repository convention check) and passed in the rerun.

`origin/main` moved to `a63a647c8b` meanwhile. It changes no file this branch changes, so the branch is not refreshed.

Closing gate on `9aef6606de` (ticket c-56396-1798253273482): green, `noNewRed`. Landed as `bd6e47e923` (ticket
c-58246-1798256596577). The closing report is in `reports/`.
