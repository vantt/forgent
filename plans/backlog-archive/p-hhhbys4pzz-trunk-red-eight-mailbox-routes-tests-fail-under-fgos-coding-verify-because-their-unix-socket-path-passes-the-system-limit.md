---
id: p-hhhbys4pzz
title: "Trunk red: eight mailbox_routes tests fail under fgos coding verify because their Unix socket path passes the system limit"
status: done
statusC: done
area: agent-mailbox
workType: bug
created: 2026-12-25
createdBy: supervisor:fgos-uxgx@fg-server2
---

# Why

`fgos coding verify --worktree` fails 8 tests of apps/fgos/tests/mailbox_routes.rs with 'path must be shorter than SUN_LEN' whenever the apps/fgos tests are selected. The host gives the step the TMPDIR /var/tmp/fgos-v-<uid>/<8 characters>. `Scene::new` adds a directory named fgos-mailbox-routes-<tag>-<pid>-<counter>-<19-digit nanoseconds>, and the tests bind a socket inside it, some with a full writer id as the file name. A Unix socket path holds about 107 bytes on Linux. The release check passed the same 8 tests on the same commit dbaf11ed6c under the shorter TMPDIR /var/tmp/r. Every lead whose change selects these tests therefore gets a red verify it did not cause and has to prove that by hand.

# Done when

`fgos coding verify --worktree` on a change that selects apps/fgos/tests/mailbox_routes.rs passes all of its tests, with no test skipped and the step TMPDIR unchanged. The sockets these tests bind have a path that stays under the limit for every scene tag in the file.

# Notes

Owning component: agent-mailbox (the test scene). Likely fix, to be confirmed: a short scene directory name or a short socket path in the test file, not a change to the step TMPDIR, which is already kept short for this reason (step_tmp_parent in packages/run-supervisor/rust/src/head_request.rs). Reported by the lead of plan 261225-1225-mailbox-delivery-latency-and-loss, ticket c-3539-1798199033607, supervision event 1ef570bbf96650cb. The tests were not run again on the branch point; the lead says the plan did not change the failing helper.

State on 2026-12-29: the lead of plan 261229-1325-fast-p-ytwruswjbk (withdrawn) found no change is needed: ffa4dac90e of 2026-12-25 already shortened the scene path. The lead reports 76 tests passing under a 29-character TMPDIR and 1 ignored because it needs a previous release. No verify run proves it yet; ticket c-100240-1798526439884 was still queued. Close it with the plan that lands p-dsitfzygc6. Report: plans/261229-1325-fast-p-ytwruswjbk/reports/lead-261229-1359-fast-lane-escalated.md.
