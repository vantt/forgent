# Friction details behind fg-server.txt

## 2026-12-22T04:03:29.264Z test-flake-under-load

- subject: {"kind": "backlog", "id": "p-fqka5xu435"}
- refs: [{"kind": "backlog", "id": "p-fqka5xu435"}]

fgos release run (ticket c-2926065-1797910679495, tip 01b1df7039, fg-server) ended checks-failed after 23m46s in "fgos coding test run --only node". First pass: 1476 pass, 12 fail; native-addon.test.mjs hit the 600 s file limit, git census and dev-host/help-routes cases ended spawnSync ETIMEDOUT, terminal-fallback timed out waiting for a typed brief. Rerun of only the 5 failing files: 29 pass, 8 fail, including the census case and a second terminal-fallback case, so whole-suite load alone does not explain it. Nothing applied. Smaller fixtures (this row) would likely have saved the run.

## 2026-12-23T01:06:59.926Z dev-host-git-addon-unwritable-in-cage

- subject: {"kind": "plan", "id": "261222-1138-value-facts-intake-discover"}
- refs: [{"kind": "plan", "id": "261222-1138-value-facts-intake-discover#phase-06"}]

Secretary tried npm run fgos:dev -- choose for the value backfill (phase 6). The build finished, then git-addon-unavailable: the staged addon is missing or stale and its directory is read-only in the secretary sandbox (EROFS). The build also grew the session cargo target to 8.6 GB and took free disk from 23 to 19 GiB, below the floor of 20; cleaning the own target dir brought it back to 28 GiB. Waiting for the release instead. A dev host that checks the addon and free disk before compiling would have saved the build.

## 2026-12-23T01:07:45.716Z git-addon-unavailable

- subject: {"kind": "plan", "id": "261222-1138-value-facts-intake-discover"}
- refs: [{"kind": "plan", "id": "261222-1138-value-facts-intake-discover"}]

Phase 6 host step names the secretary as executor of npm run fgos:dev -- choose until a release carrying phase 3 is active, but fgos:dev cannot run in the secretary sandbox: git-addon-unavailable, the staged addon under .fgos/runtime/git-addon/<repo> is stale and the directory is not writable there (EROFS). can-i answers for the fgos argv only, so planning did not see it. The phase waits for the release instead. Saved by: a planning check that a host step's real command, not only its fgos argv, runs in the named persona's sandbox.

## 2026-12-23T02:23:54.277Z git-addon-not-shipped

- subject: {"kind": "run", "id": "unit-run-1797992260897-bb98a74b"}
- refs: [{"kind": "run", "id": "run_unit-run-1797992260897-bb98a74b/reviewer/1_01"}, {"kind": "plan", "id": "plans/261222-1138-value-facts-intake-discover"}, {"kind": "phase", "id": "8"}]

A read-only full census rescan could not load the native Git addon. Direct verification of every recorded input hash succeeded.

## 2026-12-23T05:16:06.121Z dev-host-git-addon-unwritable-in-cage

- subject: {"kind": "plan", "id": "261223-1159-fast-p-clt7rgpmur"}
- refs: [{"kind": "plan", "id": "261223-1159-fast-p-clt7rgpmur"}]

node scripts/git-addon.mjs in the lead's own phase worktree built for 2m51s and then failed: ENOENT mkdir .fgos/runtime/git-addon (the worktree is mounted read-only and has no .fgos). The named git-addon-unavailable message only covers EROFS and EACCES. Instead: a shared clone inside CARGO_TARGET_DIR and publishGitAddon with the already built files. A check that the stage is writable before the build would have saved the time.

## 2026-12-23T07:21:46.272Z git-addon-unavailable

- subject: {"kind": "session", "id": "supervisor-forgent"}
- refs: [{"kind": "session", "id": "supervisor-forgent"}]

The supervisor skill asks for `node scripts/check-decision-citation-drift.mjs` before a land of plans/backlog or docs. In the head's cage it exits 1 with git-addon-unavailable (EROFS on .fgos/runtime/git-addon), so the check cannot run there. No such path was landed with land --paths in this wake.

## 2026-12-23T14:31:32.602Z gate-red-under-load

- subject: {"kind": "run", "id": "c-306979-1798030082212"}
- refs: [{"kind": "plan", "id": "261222-1321-free-agent-slots-per-machine"}]

Release check of phase 5 (tip 13cd39d910) went red on 7 time-bound Rust tests (event-store, observe, run-supervisor head_request) that all pass alone on the same code; it shared the machine with an implementation run whose verify is cargo test --workspace. A gate that held off workspace verifies would save a 100 minute rerun.

## 2026-12-23T19:49:39.370Z test-flake-under-load

- subject: {"kind": "run", "id": "c-970587-1798051905102"}
- refs: [{"kind": "backlog", "id": "p-nga3o36bfv"}]

fgos release run (ticket c-970587-1798051905102) ended checks-failed after 53m50s, exit 101, in fgos coding test run --only rust: four fgos-event-store tests red (kill_append shared_ref_sigkill, seal_cas_race two_independent_stores, sync_review credentialless_unreachable, reader_seal_stress smoke). Three show wall-clock limits (20 s, 10 s, lock wait). A lead's cargo tests ran at the same time, load average 36. Load is inferred, not proven by a rerun. Not starting a release while a lead's Rust tests run would have saved the time.

## 2026-12-24T02:01:34.998Z test-flake-under-load

- subject: {"kind": "plan", "id": "261222-1321-free-agent-slots-per-machine"}
- refs: [{"kind": "plan", "id": "261222-1321-free-agent-slots-per-machine"}]

Closing gate c-29952-1798073482156 answered noNewRed:false only for fgos --test backlog_add two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate: the second writer got lock-busy (work-item-record, waited_ms=10000) instead of near-duplicate. The same test failed on the trunk side of gate c-1350373-1798054840503. The gate labels an intermittent trunk red as introduced when its single trunk rerun passes. Repeating a red test on both sides would have saved a one-hour gate.

## 2026-12-24T09:28:50.609Z gate-red-under-load

- subject: {"kind": "plan", "id": "261224-0529-one-unreadable-cwd-warning-per-run"}
- refs: [{"kind": "plan", "id": "261224-0529-one-unreadable-cwd-warning-per-run"}]

fgos release check --worktree, ticket c-246241-1798089039434, ran 257 minutes at machine load up to about 115. The Rust group answered origin "introduced" and noNewRed false. In the log, 5 of its 7 failing tests also fail in the branch-point run; the other 2 are a lock wait timeout (EventStoreLockTimeout) and a child that did not finish, and the branch-point run has different timeouts of the same kind. The origin label is one per command, not per test, so any flaky timeout turns the whole group into new red. The two were rerun alone by hand. What would have saved time: an origin per test, and one rerun alone of a test that is red only on the tip.

## 2026-12-24T13:14:21.642Z gate-red-under-load

- subject: {"kind": "plan", "id": "261224-0813-large-land-and-sync-fit-the-journal"}
- refs: [{"kind": "plan", "id": "261224-0813-large-land-and-sync-fit-the-journal"}]

Closing gate c-3506-1798112173351 (90 min) answered noNewRed false on 4 Rust tests. backlog_checkpoint lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition (row p-34cny24m3f) hit its 60 s child limit and passed in the second pass, yet stays in the failing list; supervision_verbs fast_lane_lands_one_plan_commit (row p-jad2fnogoq) also passed in the second pass; backlog_add two_adds_of_one_idea (row p-ln6kvsltgm) failed twice with lock-busy waited_ms=10000; portfolio every_contract_plan_of_this_repo_reads failed on another plan's file, fixed on main in 15cec6ebb2. A gate that dropped from `failing` a test that passes on its rerun would have saved the tracing.

## 2026-12-24T18:32:22.282Z gate-red-under-load

- subject: {"kind": "plan", "id": "261224-0813-large-land-and-sync-fit-the-journal"}
- refs: [{"kind": "plan", "id": "261224-0813-large-land-and-sync-fit-the-journal"}]

Closing gate c-8519-1798129089658 took 108 minutes at high load and answered noNewRed false. Four Rust tests were listed under one origin, introduced: three passed in the second pass of the same gate (backlog_add two_adds, backlog_checkpoint lead_role_caller, supervision_verbs machine-id), and portfolio every_contract_plan failed in both passes because of a plan file on trunk. Main moved into files of the branch meanwhile, so the gate must run again after a new merge. A rerun of only the failing tests alone on the tip, with an origin per test, would have saved the time.

## 2026-12-25T10:56:07.341Z release-checks-failed-under-load

- subject: {"kind": "run", "id": "c-289328-1798192504017"}
- refs: [{"kind": "backlog", "id": "p-lkankv25yz"}]

Release of main 56de926180 ended checks-failed after 59 minutes: questions_hook real_stream::the_receipt_hook_reads_the_stream_even_when_the_local_view_has_no_answer (empty output) and questions_verb a_read_after_a_checkpoint_folds_only_the_events_after_it (EventStoreLockTimeout: event-seal wait exhausted). IO pressure was 45 to 60 percent shortly before. Load as the cause is likely, not proven; neither test was rerun alone.

## 2026-12-26T06:47:15.339Z dev-host-git-addon-unwritable-in-cage

- subject: {"kind": "plan", "id": "261226-1303-lock-refusal-wait-text"}
- refs: [{"kind": "plan", "id": "261226-1303-lock-refusal-wait-text"}, {"kind": "backlog", "id": "p-w3ix3kxwki"}]

Confined lead of a lane:fast plan ran npm run build:skills in its plan-branch worktree. After a 2m35s cargo build it failed: ENOENT mkdir <worktree>/.fgos/runtime/git-addon/<digest>, because the cage has no writable .fgos/runtime there; nothing was rendered. ENOENT is not in UNWRITABLE_CODES of scripts/lib/git-addon-stage.mjs, so the clear git-addon-unavailable text was not shown either. Workaround: the same generator in a scratch git clone of the merged tree, then the rendered files copied back. Would have saved the time: checking that the stage directory is writable before cargo starts, or a head verb that runs verify.regenerate.run outside the cage.

## 2026-12-31T05:20:23.865Z test-flake-under-load

- subject: {"kind": "run", "id": "keeper-release-1798692936784"}
- refs: [{"kind": "backlog", "id": "p-hlugodzica"}]

Supervisor wake on fg-server. keeper-release-1798692936784 (commit 9522f7d165) ended checks-failed, the third checks-failed release run of 2026-12-31. Four red: E3 census (spawnSync ETIMEDOUT), concurrent dev consumers, fgctl-store-conversion.test.mjs (SIGKILL at 603 s, limit 600 s), convention-conformance.test.mjs:200 (convention check unavailable: host-exec-error: host timed out; same message in keeper-release-1798546805151). Rows p-hmx2bqbepf, p-eylbr3t7hn, p-hlugodzica. No note landed on main, because a new commit can start the same release again. A release job that ignores commits touching only plans/ would have saved the time.

## 2027-01-01T01:53:10.984Z gate-red-under-load

- subject: {"kind": "run", "id": "keeper-release-1798766257756"}
- refs: [{"kind": "backlog", "id": "p-eylbr3t7hn"}, {"kind": "backlog", "id": "p-grmp3omcqn"}]

Release check keeper-release-1798766257756 on 2c9cc919a2 (fg-server, 2027-01-01 08:17 to 08:49 +07) ended checks-failed. Killed by SIGKILL just past the 600 s limit: fgctl-init-activation (604.5 s), fgctl-stage (602.3 s), fgctl-store-conversion (603.9 s), release-tree (607.0 s), scripts/run-tests (604.3 s). Also red: fgctl-init-preflight-tail (reason not read), two dev-host.test.mjs tests (one spawnSync ETIMEDOUT) and the fgos:dev help manifest test (null exit status). Suite: 1444 s wall, 985 s CPU on 24 cores, baseline 234 s wall and 2148 s CPU, so it mostly waited. The phase 7 lead noted load 28 to 38 with the nightly suite beside its own host run. Disk was 19 GB free at 08:42 and 38 GB free at 08:50 after the check ended. The cause of the waiting was not measured. Not overlapping the release check with the nightly suite and a phase host run might have saved the run.

