# Closing report: socket fix landed, verify name parsing moved to another plan

## Outcome

The plan closes with one of its three core criteria not met here. The owner accepted that close on 2026-12-29 (question in the lead's session, answer A).

| Criterion | Result |
|---|---|
| 1. A verify is not misled by an echoed `not ok N - name` line | Not met here. `p-ytwruswjbk` stays open and plan `261229-1405-verify-ignores-echoed-tap-lines` (draft) carries it. |
| 2. The socket tests of `questions_hook.rs` and `mailbox_routes.rs` pass under `fgos coding verify` | Met, with the one exception named below. |
| 3. The pre-land verify passes on the branch before its land | Met. |

## Evidence

- Verify ticket `c-132007-1798535505338`: passed on commit `a01d39f04b` against branch point `5289d31942`, every check exit 0, 1765 tests ran.
- `real_stream::a_confined_heads_click_is_recorded_through_its_request_socket_and_checked_against_its_transcript` passed (`p-dsitfzygc6`).
- `mailbox_routes`: 76 passed and 1 ignored (`p-hhhbys4pzz`). The ignored test, `the_previous_release_claims_and_sends_mail_bodies_again_after_the_way_back`, needs `FGOS_PREVIOUS_RELEASE` and was ignored before this plan, so "no test skipped" holds for the socket tests only.
- Landed as `dd60916dd9`: one file, `apps/fgos/tests/questions_hook.rs`. The socket path of `mailbox_routes.rs` was already shortened on main by `ffa4dac90e`; this plan only proved it.
- Main had gained other code after the branch point when the branch landed. The merged tree itself was not verified again.
- Three reviews (openai gpt-6.1-sol) raised no finding against the socket fix. Their blocking findings all concerned the parser, which was taken out: see `lead-261229-1359-fast-lane-escalated.md`.

## What the next lead should know

- The first verify (`c-100240-1798526439884`) was cut by the fixed 90 minute step limit and left no evidence. One timing test, `a_land_and_an_answered_question_start_the_other_machines_tick` (limit 2000 ms), took 2587 ms and then 4023 ms at a load average of about 45 to 55; that single red started the whole suite at the branch point. The second verify ran it green. Load is the likely cause and is not proven. The cost of such reruns belongs to `p-ly3lpnt4xk`.
- The parser rule "a `not ok` line without a `---` block is an echo" drops real failures when another process writes between the two. The draft of `261229-1405` uses that rule and names the case as a rare risk; a review reproduced it at 3 of 11 failures.

## Left behind

Branch `fast-p-ytwruswjbk/plan` is merged and its worktree is clean; the keeper removes both.
