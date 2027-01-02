---
id: p-dsitfzygc6
title: "Trunk red: the confined click test of questions_hook fails under fgos coding verify because its Unix socket path passes the system limit"
status: done
statusC: done
area: questions
workType: bug
created: 2026-12-28
createdBy: lead:fgos-kxyy@fg-server2
---

# Why

`fgos coding verify --worktree` fails `real_stream::a_confined_heads_click_is_recorded_through_its_request_socket_and_checked_against_its_transcript` in apps/fgos/tests/questions_hook.rs with 'path must be shorter than SUN_LEN' at the `UnixListener::bind(socket)` of `serve_clicks`. It failed on both runs of the branch and on both runs of the branch point 69e693d857, so the branch did not cause it. The verify still reports it as introduced. Every lead whose change selects the apps/fgos tests gets this red.

# Done when

`fgos coding verify --worktree` on a change that selects apps/fgos/tests/questions_hook.rs passes that test, with no test skipped and the step TMPDIR unchanged.

# Notes

Same cause as p-hhhbys4pzz, which covers only apps/fgos/tests/mailbox_routes.rs; one fix may close both. Evidence: ticket c-52760-1798481988168 of the lead of plan 261228-2356-shaper-self-serve-and-intent-router. Suggested owner: supervisor. Related: p-ytwruswjbk (fixture output read as failing tests).

State on 2026-12-29: the fix is written but not on main. It binds the socket in short_temp_dir() and is on branch fast-p-ytwruswjbk/plan at 8a56366827 (worktree /home/vantt/projects/forgent-worktrees/261229-1325-fast-p-ytwruswjbk-plan on fg-server2), beside a parser change that must not land with it. It does not depend on that parser change and can land alone. The lead reports 9 tests passing under a 29-character TMPDIR; verify ticket c-100240-1798526439884 was still queued, so no verify run proves it yet. Report: plans/261229-1325-fast-p-ytwruswjbk/reports/lead-261229-1359-fast-lane-escalated.md.
