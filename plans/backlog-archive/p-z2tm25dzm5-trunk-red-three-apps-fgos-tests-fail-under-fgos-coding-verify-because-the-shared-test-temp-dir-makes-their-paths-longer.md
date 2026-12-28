---
id: p-z2tm25dzm5
title: "Trunk red: three apps/fgos tests fail under fgos coding verify because the shared test temp dir makes their paths longer"
status: done
statusC: done
area: process
workType: bug
discoveredFrom: p-dymwc4gqiv
created: 2026-12-25
createdBy: lead:fgos-nb73@fg-server
---

# Why

Under `fgos coding verify` three tests fail on main, each time and on the retry: shell_metacharacters_in_the_title_reach_the_file_as_text (backlog_add.rs:450, text-over-cap), a_head_sandbox_answers_the_start_ritual_and_the_supervisor_reads_through_the_request_socket (questions_head.rs:647) and old_mail_survives_a_missing_holder_a_busy_record_and_unknown_activity_and_is_retried_next_run (supervision_verbs.rs:1806), the last two with 'path must be shorter than SUN_LEN'. The verify step's TMPDIR is /var/tmp/fgos-v-<uid>/<8 characters>. Commit ffa4dac90e moved the fixtures to fgos_process::test_support::temp_dir(), which adds one more directory of 8 characters. Socket paths are now 111 (questions_head) and 108 (supervision_verbs) characters where 107 fit, and the backlog_add title, which holds the scene path twice, passes 200. Every lead whose change selects the apps/fgos tests gets a red verify it did not cause.

# Done when

`fgos coding verify` on a change that selects the apps/fgos tests passes these three tests with no test skipped, no assertion weakened and the step TMPDIR unchanged.

# Notes

Measured 2026-12-26 with the built binaries: the backlog_add and supervision_verbs tests pass with a short TMPDIR and fail with one of 32 characters. The questions_head length is computed from the source, because that test returns early inside a head sandbox. Likely fix, not tried: short_temp_dir() of packages/process/rust/src/test_support.rs, which exists for sockets, and a title that does not depend on the temp path. Same cause family as p-hhhbys4pzz (mailbox_routes). Evidence: ticket c-10133-1798219574766.
Reported 2026-12-26 by the lead of 261224-0738-land-refuses-second-plan-branch (ticket c-22990-1798225781920, not re-run by the supervisor): the same 'path must be shorter than SUN_LEN' failure also reddens two fgos-mailbox nudge tests (the socket bind at packages/mailbox/rust/store/tests/nudge.rs:293) and a_head_sandbox_refuses_questions_when_the_grant_lacks_questions_list (apps/fgos/tests/questions_head.rs:906). All of them build their socket path under fgos_process::test_support::temp_dir(), so the fix and the Done when check cover them too.
Not covered by the plan that delivered this row (261226-1646-fast-p-z2tm25dzm5, landed dfd7516b04): a fourth test of the same cause, reported 2026-12-28 by the lead of 261226-1648-fast-p-elpp5kv3nx and red on trunk at 5095216e7a. real_stream::a_confined_heads_click_is_recorded_through_its_request_socket_and_checked_against_its_transcript (apps/fgos/tests/questions_hook.rs:628) binds r.sock under temp_dir() and fails with 'path must be shorter than SUN_LEN'. It came with fa7fdf7dcc, after this row was written. Owning component: questions. Likely fix, not tried: short_temp_dir(), as mailbox_routes.rs does. If this row closes with its plan, this test needs a row of its own; `fgos backlog add` refused one as near-duplicate of this row while it was open. The supervisor ran no test.
