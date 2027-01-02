# Live re-measure of land-gate failure causes

Recorded from the lead's saved measurement, without running the measurement script again.
The comparison uses fg-server, the baseline machine. fg-server2 is a separate sample.
This report records D1 to D4; it changes no product code.

## Output

fg-server, copied in full from `plans/261226-1819-land-gate-causes-live-remeasure/reports/fg-server.txt`:

```text
machine: fg-server
run at: 2027-01-02T12:28:25Z; window opens: 2026-12-18T21:25:24Z
verify records: 92, green 17, red at tests 46 (50%), red elsewhere 29   [baseline: 8, green 2, red at tests 5 (62%), red elsewhere 1]

red at tests, one line each:
- 2026-12-19T16:59 a865839133 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos-run-supervisor --test all (not rerun)
- 2026-12-19T18:40 c43d45176f has the fixes: yes; log kept: no; fails alone too
    test/docs/decisions-corpus-retired.test.mjs
    -p fgos-run-supervisor --test all (not rerun)
- 2026-12-19T19:09 40e53e6d4b has the fixes: yes; log kept: no; fails alone too
    test/cli/execution-outcome-exit-codes.test.mjs
    test/cli/fgos-workflow-propose.test.mjs
    test/cli/run-verb.test.mjs
    test/config/committed-config-render.test.mjs
    test/git/e2e-consumer-noncoding.test.mjs
    test/run-supervisor/terminal-crash-matrix.test.mjs
    test/scripts/doc-health.test.mjs
    -p fgos-run-supervisor --test all (not rerun)
- 2026-12-19T20:09 1dff8e797b has the fixes: yes; log kept: no; fails alone too
    test/config/committed-config-render.test.mjs
    test/scripts/doc-health.test.mjs
    test/scripts/full-suite-queue.test.mjs
- 2026-12-19T21:13 605e3a6f30 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos-execution-engine --test all (not rerun)
- 2026-12-19T21:30 20964fba41 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-19T22:08 1a5c3ef570 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-19T22:36 dde411be4b has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-20T03:49 421652cf63 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-20T08:39 492ba5c2ef has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-20T08:58 13962f264f has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos --bin fgos (not rerun)
    -p fgos-distribution --lib (not rerun)
    -p fgos-host-runtime --lib (not rerun)
- 2026-12-20T09:12 aec604d5ce has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos --bin fgos (not rerun)
- 2026-12-20T09:32 0a10ea3974 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos-host-runtime --test all (not rerun)
    -p fgos-run-supervisor --test all (not rerun)
- 2026-12-20T10:01 6c4ce651e1 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos --test all (not rerun)
- 2026-12-20T10:06 9d5c989446 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
- 2026-12-20T10:27 e128f4073f has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos --test all (not rerun)
    -p fgos-checkout --doc (not rerun)
    -p fgos-coding --doc (not rerun)
    -p fgos-config --doc (not rerun)
    -p fgos-distribution --doc (not rerun)
    -p fgos-event-store --doc (not rerun)
    -p fgos-execution --doc (not rerun)
    -p fgos-execution-engine --doc (not rerun)
    -p fgos-git --doc (not rerun)
    -p fgos-identity --doc (not rerun)
    -p fgos-land --doc (not rerun)
    -p fgos-mailbox --doc (not rerun)
    -p fgos-node-addon --doc (not rerun)
    -p fgos-observe --doc (not rerun)
    -p fgos-questions --doc (not rerun)
    -p fgos-run-result --doc (not rerun)
    -p fgos-run-supervisor --doc (not rerun)
    -p fgos-supervision --doc (not rerun)
    -p fgos-work-state --doc (not rerun)
    -p fgos-workflow --doc (not rerun)
    -p herdr-fgos-common --doc (not rerun)
- 2026-12-20T11:11 af30ac2813 has the fixes: yes; log kept: no; fails alone too
    test/runner/dispatch.test.mjs
- 2026-12-20T12:18 35997ba643 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-20T13:04 b4d0002555 has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos-execution-engine --test all (not rerun)
- 2026-12-20T13:19 227e5ebb81 has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
- 2026-12-20T14:11 cfa2591ad6 has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-20T14:21 3a6396143e has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/setup/git-mutation-census.test.mjs
- 2026-12-20T15:55 8803bfc4d2 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos --bin fgos (not rerun)
- 2026-12-20T16:12 234abb107e has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/git/e2e-consumer-noncoding.test.mjs
    test/setup/git-mutation-census.test.mjs
    -p fgos-host-runtime --test all (not rerun)
    -p fgos-run-supervisor --test all (not rerun)
- 2026-12-20T17:08 eb027314d0 has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/setup/git-mutation-census.test.mjs
    -p fgos --bin fgos (not rerun)
- 2026-12-20T17:27 36f474d32f has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/setup/git-mutation-census.test.mjs
    -p fgos-execution-engine --test all (not rerun)
- 2026-12-21T01:53 2d7d54469e has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-21T02:47 8f374dd1c2 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    test/setup/capability-catalog-doctrine.test.mjs
    -p fgos-coding --test all (not rerun)
    -p fgos-distribution --lib (not rerun)
    -p fgos-git --test publication (not rerun)
- 2026-12-21T05:28 1b02d331d0 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgctl --test git_wal_activation_gate (not rerun)
    -p fgos --bin fgos (not rerun)
    -p fgos --test all (not rerun)
    -p fgos --test backlog_add (not rerun)
    -p fgos --test backlog_checkpoint (not rerun)
    -p fgos --test backlog_door (not rerun)
    -p fgos --test internal_lock_routes (not rerun)
    -p fgos --test portfolio (not rerun)
    -p fgos --test questions_head (not rerun)
    -p fgos --test questions_hook (not rerun)
    -p fgos --test questions_verb (not rerun)
    -p fgos --test session_write_publish (not rerun)
    -p fgos --test sleeping_lead_worktree (not rerun)
    -p fgos --test supervision_verbs (not rerun)
    -p fgos-checkout --lib (not rerun)
    -p fgos-checkout --test all (not rerun)
    -p fgos-choice-clef --test from_project (not rerun)
    -p fgos-choice-event-log --test real_store (not rerun)
    -p fgos-coding --lib (not rerun)
    -p fgos-coding --test all (not rerun)
    -p fgos-config --lib (not rerun)
    -p fgos-config --test all (not rerun)
    -p fgos-config --test show_state_root (not rerun)
    -p fgos-config --test stripped_project_file (not rerun)
    -p fgos-distribution --lib (not rerun)
    -p fgos-distribution --test activation_lock_multiprocess (not rerun)
    -p fgos-distribution --test all (not rerun)
    -p fgos-distribution --test install_lock_multiprocess (not rerun)
    -p fgos-distribution --test pin_drift (not rerun)
    -p fgos-event-store --lib (not rerun)
    -p fgos-event-store --test all (not rerun)
    -p fgos-event-store --test git_children (not rerun)
    -p fgos-event-store --test read_head_children (not rerun)
    -p fgos-event-store --test sync_unchanged_mirror (not rerun)
    -p fgos-event-store --test v_event (not rerun)
    -p fgos-execution --lib (not rerun)
    -p fgos-execution --test all (not rerun)
    -p fgos-execution-engine --lib (not rerun)
    -p fgos-execution-engine --test all (not rerun)
    -p fgos-execution-engine --test confinement_cleanup (not rerun)
    -p fgos-execution-engine --test settlement (not rerun)
    -p fgos-execution-engine --test transport_round (not rerun)
    -p fgos-execution-engine --test unit_run (not rerun)
    -p fgos-git --lib (not rerun)
    -p fgos-git --test all (not rerun)
    -p fgos-git --test borrow_deadline (not rerun)
    -p fgos-git --test land (not rerun)
    -p fgos-git --test non_repository_spawns_no_git (not rerun)
    -p fgos-git --test publication (not rerun)
    -p fgos-git --test worktree (not rerun)
    -p fgos-human-gate --test all (not rerun)
    -p fgos-human-gate --test cross_store (not rerun)
    -p fgos-identity --lib (not rerun)
    -p fgos-identity --test directory (not rerun)
    -p fgos-identity --test machine (not rerun)
    -p fgos-identity --test mint (not rerun)
    -p fgos-identity --test project (not rerun)
    -p fgos-identity --test register_current (not rerun)
    -p fgos-identity --test session (not rerun)
    -p fgos-identity --test shared (not rerun)
    -p fgos-identity --test signing (not rerun)
    -p fgos-identity --test signing_fingerprint_once (not rerun)
    -p fgos-land --test land (not rerun)
    -p fgos-mailbox --test all (not rerun)
    -p fgos-observe --lib (not rerun)
    -p fgos-observe --test all (not rerun)
    -p fgos-observe --test transcript_records_test (not rerun)
    -p fgos-questions --test recipients (not rerun)
    -p fgos-questions --test store_real_event_store (not rerun)
    -p fgos-questions --test store_usecases (not rerun)
    -p fgos-run-result --lib (not rerun)
    -p fgos-run-result --test all (not rerun)
    -p fgos-run-supervisor --lib (not rerun)
    -p fgos-run-supervisor --test all (not rerun)
    -p fgos-run-supervisor --test controller_lease (not rerun)
    -p fgos-run-supervisor --test controller_trust_store (not rerun)
    -p fgos-run-supervisor --test release_slot_step (not rerun)
    -p fgos-run-supervisor --test steps_portable (not rerun)
    -p fgos-run-supervisor --test steps_runner (not rerun)
    -p fgos-supervision --lib (not rerun)
    -p fgos-supervision --test all (not rerun)
- 2026-12-21T07:35 8d396e8b43 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos --test all (not rerun)
    -p fgos-agent-start-context --test all (not rerun)
    -p fgos-config --test all (not rerun)
    -p fgos-git --lib (not rerun)
- 2026-12-21T08:59 3f986e417c has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/cli/fgos-manifest.test.mjs
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-21T09:18 786ff72197 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos --test supervision_verbs (not rerun)
    -p fgos-config --test all (not rerun)
    -p fgos-host-runtime --test all (not rerun)
- 2026-12-22T09:19 436b6096e6 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos --bin fgos (not rerun)
- 2026-12-25T17:44 b2821e972a has the fixes: yes; log kept: yes; fails alone too
    test/event-store/door-fixtures.test.mjs (passed alone)
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
- 2026-12-25T18:46 ec097d86f6 has the fixes: yes; log kept: yes; fails alone too
    test/event-store/door-fixtures.test.mjs (passed alone)
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
- 2026-12-25T19:48 81632c6c5d has the fixes: yes; log kept: yes; fails alone too
    test/event-store/door-fixtures.test.mjs (passed alone)
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
    -p fgos-mailbox --test all
- 2026-12-25T22:50 0874b22c16 has the fixes: yes; log kept: yes; fails alone too
    test/event-store/door-fixtures.test.mjs (passed alone)
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
    -p fgos-mailbox --test all
- 2026-12-26T02:46 9aef6606de has the fixes: yes; log kept: yes; fails alone too
    test/event-store/door-fixtures.test.mjs (passed alone)
    test/scripts/convention-conformance.test.mjs (passed alone)
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
    -p fgos-event-store --test all
    -p fgos-mailbox --test all
- 2026-12-27T16:54 345f6c1592 has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/git/e2e-consumer-noncoding.test.mjs
    test/rust-host/fgctl-store-conversion.test.mjs
    test/scripts/check-decision-citation-drift.test.mjs
    test/setup/git-mutation-census.test.mjs
    test/store/triggers.test.mjs
    test/store/verbs.test.mjs
- 2026-12-28T03:40 4eeffd78a2 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    test/rust-host/fgctl-store-conversion.test.mjs
    test/store/triggers.test.mjs
    test/store/verbs.test.mjs
- 2026-12-28T13:55 6293e698e5 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-29T13:36 26d83371a1 has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
    -p fgos --bin fgos
    -p fgos --test message_bus_notice (passed alone)
    -p fgos-agent-context-engine --test all
    -p fgos-run-supervisor --test all
    -p fgos-store-sqlite --test eight_writers
- 2026-12-29T14:28 8171063cad has the fixes: yes; log kept: no; fails alone too
    test/git/e2e-consumer-noncoding.test.mjs
- 2026-12-29T15:50 8541a4f285 has the fixes: yes; log kept: no; fails alone too
    test/setup/instruction-projections.test.mjs
- 2026-12-30T10:29 a728f92c40 has the fixes: yes; log kept: yes; fails alone too
    -p fgos --bin fgos
    -p fgos --test all
- 2026-12-31T20:13 a53fcaa887 has the fixes: yes; log kept: no; fails alone too
    test/architecture.test.mjs
    test/setup/git-mutation-census.test.mjs
    doc_check::a_projects_command_that_crashes_gives_unreadable_answers_or_runs_too_long_follows_its_on_fail
    max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest
alone: fails alone too 39, cannot tell 7
green only because of the rerun alone: 2 04bded5871 36d72f28c7

the three fixed causes, in the logs of verify calls in the window:
logs read: 22
cause text file busy: 0 
cause mailbox_body state root: 0 
cause addon digest race: 0 

friction by errorClass:
friction test-flake-under-load: 4 since the window opened, 6 before   [baseline 2]
friction verify-addon-digest-race: 0 since the window opened, 1 before   [baseline 1]
near signatures: dev-host-git-addon-unwritable-in-cage 3, gate-red-under-load 5, git-addon-not-shipped 1, git-addon-unavailable 2, release-checks-failed-under-load 1
```

fg-server2, another machine and an earlier sample, copied in full from
`plans/261226-1819-land-gate-causes-live-remeasure/reports/fg-server2.txt`:

```text
machine: fg-server2
run at: 2026-12-26T11:25:29Z; window opens: 2026-12-18T21:25:24Z
verify records: 38, green 18, red at tests 19 (50%), red elsewhere 1   [baseline: 8, green 2, red at tests 5 (62%), red elsewhere 1]

red at tests, one line each:
- 2026-12-20T06:21 2622dafe17 has the fixes: yes; log kept: no; fails alone too
    test/config/committed-config-render.test.mjs
    test/config/verify-regenerate-formats-rust.test.mjs
    test/docs/run-doors-doctrine.test.mjs
    test/scripts/project-agents.test.mjs
    test/setup/git-mutation-census.test.mjs
    test/setup/instruction-projections.test.mjs
- 2026-12-20T06:29 97ab0bc24c has the fixes: yes; log kept: no; fails alone too
    test/config/committed-config-render.test.mjs
    test/config/verify-regenerate-formats-rust.test.mjs
    test/setup/git-mutation-census.test.mjs
    test/setup/instruction-projections.test.mjs
- 2026-12-22T09:18 7e7c7a1e9e has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos --bin fgos (not rerun)
    -p fgos-human-gate --test all (not rerun)
- 2026-12-23T09:41 f6dd2086b4 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
- 2026-12-23T09:58 4fb3fd8db3 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos-run-supervisor --lib (not rerun)
- 2026-12-24T07:10 1e9cca2c6c has the fixes: yes; log kept: no; fails alone too
    test/setup/git-mutation-census.test.mjs
- 2026-12-24T09:01 175b8cf13b has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos --test all (not rerun)
    -p fgos-coding --test all (not rerun)
    -p fgos-git --lib (not rerun)
    -p fgos-observe --test all (not rerun)
    -p fgos-run-supervisor --test all (not rerun)
    -p fgos-workflow --test case_state (not rerun)
- 2026-12-24T10:53 824afb48d0 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun
    -p fgos-host-runtime --test all (not rerun)
    -p fgos-supervision --test all (not rerun)
- 2026-12-25T12:30 dbaf11ed6c has the fixes: yes; log kept: yes; fails alone too
    -p fgos --test all
- 2026-12-25T15:32 1eb4db2dc9 has the fixes: yes; log kept: yes; cannot tell: nothing that stayed red was rerun
- 2026-12-25T17:43 ffc67c7469 has the fixes: yes; log kept: yes; fails alone too
    -p fgos --test all
- 2026-12-25T19:40 24d1ef125d has the fixes: yes; log kept: no; fails alone too
    -p fgos --test message_bus_notice (passed alone)
    -p fgos --test supervision_verbs
- 2026-12-25T20:23 2ca13c234f has the fixes: yes; log kept: yes; fails alone too
    test/cli/fgos-post-merge-2.test.mjs
    test/observe/invocation-fault-log.test.mjs
    test/scripts/doc-health.test.mjs
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
    -p fgos-mailbox --test all
- 2026-12-26T03:09 6c32f535fc has the fixes: yes; log kept: yes; fails alone too
    -p fgos --test backlog_add
    -p fgos --test message_bus (passed alone)
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
    -p fgos-mailbox --test all
- 2026-12-26T03:49 9f93b333d4 has the fixes: yes; log kept: no; fails alone too
    test/setup/doctor-registry.test.mjs
    test/setup/git-mutation-census.test.mjs
- 2026-12-26T05:48 c78d01d8e7 has the fixes: yes; log kept: no; fails alone too
    test/config/committed-config-render.test.mjs
- 2026-12-26T06:23 e11119ae2b has the fixes: yes; log kept: yes; fails alone too
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
    -p fgos-mailbox --test all
- 2026-12-26T09:08 9d93e10dbf has the fixes: yes; log kept: yes; fails alone too
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
- 2026-12-26T10:41 685bff32cd has the fixes: yes; log kept: yes; fails alone too
    -p fgos --test backlog_add
    -p fgos --test questions_head
    -p fgos --test supervision_verbs
    -p fgos-mailbox --test all
alone: fails alone too 13, cannot tell 6
green only because of the rerun alone: 1 66a4c05174

the three fixed causes, in the logs of verify calls in the window:
logs read: 15
cause text file busy: 0 
cause mailbox_body state root: 0 
cause addon digest race: 0 

friction by errorClass:
friction test-flake-under-load: 0 since the window opened, 0 before   [baseline 2]; this machine has never recorded this class, so 0 shows nothing
friction verify-addon-digest-race: 0 since the window opened, 0 before   [baseline 1]; this machine has never recorded this class, so 0 shows nothing
near signatures: fake-herdr-test-times-out-under-load 1, flaky-test-under-load 1, git-addon-unavailable 4
```

## Conditions

red at tests: baseline 5 of 8 (62.5%, printed as 62%); now 46 of 92 (50%): not below the baseline count of 5. The share is lower, but the samples differ in size and duration. There are also 17 green and 29 red elsewhere now.
test-flake-under-load: baseline 2; now 4 under that exact name, plus 6 load-related near-signature entries named below, giving 10 reported or suspected load-test frictions: not below. The exact-name count alone is also not below. This is not a count of ten proven load-only failures.
verify-addon-digest-race: baseline 1; now 0 under that name, with no digest-mismatch recurrence shown in the supplied friction details: below the baseline. An unavailable addon or an unwritable directory is not a digest race.

The baseline friction counts cover only the days from 2026-12-16 to the closing of
plan 1525, not all the time before this measurement. In particular, the baseline
was frozen on 2026-12-18 at 15:25; the closing report's 2026-12-19 04:30 reading
already had 5 `test-flake-under-load` entries and 1 digest-race entry. The saved
measurement's `6 before` is a later cumulative count, not the baseline of 2.
The re-measure window is 2026-12-18T21:25:24Z to 2027-01-02T12:28:25Z:
14.63 days, about 15 days. These are unequal observation periods, so an increase
in their raw friction counts does not by itself establish a worse rate.

Per-day side note only: the current exact-name count is about 0.27 per day
(4 / 14.63), or 0.68 per day with the six near entries (10 / 14.63).
The files give dates rather than an exact start time for the baseline friction
query, so they do not support a precise baseline daily rate. The conditions
above use the requested baseline counts, not a daily-rate substitute.

The following six near entries describe tests failing during load and belong
in the load-friction comparison. Their details are in
`plans/261226-1819-land-gate-causes-live-remeasure/reports/fg-server-friction.md`.
A different signature does not mean the problem went away:

| Entry (UTC) | Signature | What the detail shows |
|---|---|---|
| 2026-12-23 14:31:32.602 | gate-red-under-load | Seven time-bound Rust tests failed during another workspace test run and all passed alone on the same code. This is direct evidence of the load-only pattern. |
| 2026-12-24 09:28:50.609 | gate-red-under-load | A 257-minute gate ran at load up to about 115. Five failures also failed at the branch point; two more were timeout or unfinished-child failures and were rerun alone by hand. The note does not give those two rerun results, so load-only causation is not established. |
| 2026-12-24 13:14:21.642 | gate-red-under-load | backlog_checkpoint and supervision_verbs passed on the second pass. backlog_add failed twice; portfolio had a plan-file failure. Count the entry as load-test friction, not as proof that all four failures were load-only. |
| 2026-12-24 18:32:22.282 | gate-red-under-load | backlog_add, backlog_checkpoint and the supervision_verbs machine-id test passed on the second pass under high load. portfolio still failed on a trunk plan file. |
| 2026-12-25 10:56:07.341 | release-checks-failed-under-load | questions_hook and questions_verb failed during high I/O pressure. Neither was rerun alone; load is likely, not proven. Included as suspected load-test friction. |
| 2027-01-01 01:53:10.984 | gate-red-under-load | Several files were killed just after 600 seconds; dev-host and help also failed while the suite mostly waited. Concurrent nightly and host runs were reported. The cause of the waiting was not measured. Included as suspected load-test friction. |

Thus three near entries explicitly report some or all failures passing again;
the other three have incomplete or indirect evidence. Even the stricter count
of 4 exact-name entries plus those 3 entries is 7, not below 2.
The four exact-name details also need care: the 2026-12-22 rerun still had eight
failures; the 2026-12-23 load explanation was inferred without a rerun; the
2026-12-24 backlog_add case failed with lock-busy; and the 2026-12-31 report
lists timeouts and SIGKILLs without an isolated rerun. Their names alone do not
prove that load was their only cause.

Excluded: `dev-host-git-addon-unwritable-in-cage` (3) and
`git-addon-unavailable` (2) describe missing or stale staging in an unwritable
sandbox directory (EROFS or failed mkdir), not a test failing only under load.
`git-addon-not-shipped` (1) says a read-only census could not load the addon;
it gives no test-load or digest-mismatch evidence. None is added to either
cause count. The fg-server2 near signatures are left in its output; its
friction details were not supplied here and its counts are not added to
fg-server. That machine has never recorded either exact friction class, so
its zeroes do not demonstrate a drop from fg-server's baseline.

## Red records

These are all 46 fg-server red-at-tests records, with the script's class.
39 have at least one failure that failed again alone; this does not classify
an additional target marked `(not rerun)`. Seven cannot be classified.
Only 6 of the 46 say `log kept: yes`; 40 have no retained verify log.
Every record says `has the fixes: yes`. None says `has the fixes: NO`;
a record with NO would not test the fixes.

- 2026-12-19T16:59 a865839133 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun; why: the Rust run-supervisor target was not rerun; no log was kept, so the reason it was not rerun cannot be recovered. Nothing was kept that explains the failure beyond the saved target list.
- 2026-12-19T18:40 c43d45176f has the fixes: yes; log kept: no; fails alone too
- 2026-12-19T19:09 40e53e6d4b has the fixes: yes; log kept: no; fails alone too
- 2026-12-19T20:09 1dff8e797b has the fixes: yes; log kept: no; fails alone too
- 2026-12-19T21:13 605e3a6f30 has the fixes: yes; log kept: no; fails alone too
- 2026-12-19T21:30 20964fba41 has the fixes: yes; log kept: no; fails alone too
- 2026-12-19T22:08 1a5c3ef570 has the fixes: yes; log kept: no; fails alone too
- 2026-12-19T22:36 dde411be4b has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T03:49 421652cf63 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T08:39 492ba5c2ef has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T08:58 13962f264f has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T09:12 aec604d5ce has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T09:32 0a10ea3974 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T10:01 6c4ce651e1 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T10:06 9d5c989446 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun; why: no remaining failing target is named and no log was kept; compilation failure, interruption or another cause cannot be distinguished. Nothing was kept that explains the failure beyond the saved target list.
- 2026-12-20T10:27 e128f4073f has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun; why: the fgos target and many Rust doc-test targets were not rerun; no log was kept, so the exact reason cannot be recovered. Nothing was kept that explains the failure beyond the saved target list.
- 2026-12-20T11:11 af30ac2813 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T12:18 35997ba643 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T13:04 b4d0002555 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T13:19 227e5ebb81 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T14:11 cfa2591ad6 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T14:21 3a6396143e has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T15:55 8803bfc4d2 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun; why: the fgos binary target was not rerun; no log was kept, so the exact reason cannot be recovered. Nothing was kept that explains the failure beyond the saved target list.
- 2026-12-20T16:12 234abb107e has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T17:08 eb027314d0 has the fixes: yes; log kept: no; fails alone too
- 2026-12-20T17:27 36f474d32f has the fixes: yes; log kept: no; fails alone too
- 2026-12-21T01:53 2d7d54469e has the fixes: yes; log kept: no; fails alone too
- 2026-12-21T02:47 8f374dd1c2 has the fixes: yes; log kept: no; fails alone too
- 2026-12-21T05:28 1b02d331d0 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun; why: many Rust targets were not rerun; no log was kept, so the record does not establish whether a target cap, interruption or another cause stopped reruns. Nothing was kept that explains the failure beyond the saved target list.
- 2026-12-21T07:35 8d396e8b43 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun; why: the listed Rust targets were not rerun; no log was kept, so the exact reason cannot be recovered. Nothing was kept that explains the failure beyond the saved target list.
- 2026-12-21T08:59 3f986e417c has the fixes: yes; log kept: no; fails alone too
- 2026-12-21T09:18 786ff72197 has the fixes: yes; log kept: no; fails alone too
- 2026-12-22T09:19 436b6096e6 has the fixes: yes; log kept: no; cannot tell: nothing that stayed red was rerun; why: the fgos binary target was not rerun; no log was kept, so the exact reason cannot be recovered. Nothing was kept that explains the failure beyond the saved target list.
- 2026-12-25T17:44 b2821e972a has the fixes: yes; log kept: yes; fails alone too
- 2026-12-25T18:46 ec097d86f6 has the fixes: yes; log kept: yes; fails alone too
- 2026-12-25T19:48 81632c6c5d has the fixes: yes; log kept: yes; fails alone too
- 2026-12-25T22:50 0874b22c16 has the fixes: yes; log kept: yes; fails alone too
- 2026-12-26T02:46 9aef6606de has the fixes: yes; log kept: yes; fails alone too
- 2026-12-27T16:54 345f6c1592 has the fixes: yes; log kept: no; fails alone too
- 2026-12-28T03:40 4eeffd78a2 has the fixes: yes; log kept: no; fails alone too
- 2026-12-28T13:55 6293e698e5 has the fixes: yes; log kept: no; fails alone too
- 2026-12-29T13:36 26d83371a1 has the fixes: yes; log kept: no; fails alone too
- 2026-12-29T14:28 8171063cad has the fixes: yes; log kept: no; fails alone too
- 2026-12-29T15:50 8541a4f285 has the fixes: yes; log kept: no; fails alone too
- 2026-12-30T10:29 a728f92c40 has the fixes: yes; log kept: yes; fails alone too
- 2026-12-31T20:13 a53fcaa887 has the fixes: yes; log kept: no; fails alone too

All seven unknowns precede Rust reruns on 2026-12-25. That limits what can be
read from them; it does not prove why any individual run stopped. No old test
was run again for this report.

The six retained logs were read. These paths are relative to the main checkout
`/home/vantt/projects/forgent`, under `.fgos/runtime/head-tickets/`:

| Commit | Log under that directory | What it shows |
|---|---|---|
| b2821e972a | lead-forgent-261225-2301-fast-p-f8f1a/c-10133-1798219574766.log | backlog_add text-over-cap; questions_head and supervision_verbs SUN_LEN path failures, repeated alone. |
| ec097d86f6 | lead-forgent-261225-2308-fast-p-597c4/c-10656-1798223290153.log | The same three named path/title failures, repeated alone. |
| 81632c6c5d | lead-forgent-261225-1142-land-c-1c647/c-12314-1798225775019.log | The same three, plus two mailbox nudge SUN_LEN failures. The supervision_verbs machine-id assertion also failed on rerun. |
| 0874b22c16 | lead-forgent-261225-1142-land-c-1c647/c-28605-1798236632309.log | The same three and the two mailbox nudge SUN_LEN failures, repeated alone. |
| 9aef6606de | lead-forgent-261225-1142-land-c-1c647/c-48078-1798250361734.log | The same title/socket family, two mailbox nudge failures, and event-store eight-process append failures. |
| a728f92c40 | lead-forgent-261229-1144-on-demand/c-51428-1798621578188.log | Two routing confined_tests expect a session-write policy frame but receive generic fgos argv; head_session expects committed text but receives JSON. These fail again alone. |

## Fixed causes

From the saved fg-server output:

```text
logs read: 22
cause text file busy: 0 
cause mailbox_body state root: 0 
cause addon digest race: 0 
```

No recurrence of those three patterns is shown in those 22 logs, so there is
no recurrence log to name. The 22 include refused verify calls and green calls;
they are not 22 of the 46 red records. Only 6 of those 46 have a log.
The other 40 red records cannot be searched for these causes. A zero in the
retained logs therefore does not prove that a fix worked across all verifies.
The mailbox nudge socket-path failures above are not the fixed `mailbox_body`
state-root failure, and the staging-directory frictions are not digest races.

Separately, fg-server2 read 15 logs and found zero for each pattern. That is
another limited sample, not 37 logs of fg-server and not proof about its
missing logs. A second verify of the same tree, base and checks can replace
the first record; both the baseline and the re-measure can omit earlier reds.

## What is left

Owners below were found with `rg -l` by test name over `plans/backlog` and then
checked by reading the rows. Historical rows were also read in
`plans/backlog-archive`. Present statuses were read with
`fgos backlog show <id> --json` on 2027-01-02, around 12:32 to 12:35 UTC.
The command reports `backlog` for the open rows even where their Markdown
front matter still says `proposed`. File-level recurrence does not prove the
same underlying cause when no log survives. Counts below overlap because a
record can contain several failing files.

| Recurring group on fg-server | Records | Owner and present status | What is known |
|---|---:|---|---|
| test/git/e2e-consumer-noncoding.test.mjs | 24 | p-bmpwpehwtl — backlog | Owns the config-fixture failure to find a release host, with asker-unresolved in a background run. It names the right file and two tests. No log survives for these 24, so it is not known whether every occurrence has that cause. |
| test/architecture.test.mjs | 10 | p-o75wztejlh — backlog | Owns the 5000 ms Rust-host timeout in this file under load. No log survives here to prove all ten are that timeout. p-fg4qqxz5e6 — backlog — gathers other recurring reds but its text does not name architecture, so it is not assigned this group. |
| test/setup/git-mutation-census.test.mjs | 6 | p-uvb6zjvyaa — backlog | Owns stale census payload after skill edits. p-fg4qqxz5e6 — backlog — also names this file in its wider first-run-green goal. The six logs are absent, so the stale-payload cause cannot be checked for each one. |
| backlog_add + questions_head + supervision_verbs, failing together | 5 | p-z2tm25dzm5 — done (history) | The five retained logs confirm the title-length/SUN_LEN family it owns. The row's plan landed dfd7516b04 on 2026-12-26 at 14:10 UTC. The five records end at 02:46 UTC that day, before the fix and the reported 2026-12-26 closure. This exact three-target group is not shown red after closure in this sample. That is an observation, not a fresh test of its fix. |
| Two fgos-mailbox nudge tests | 3 | p-z2tm25dzm5 — done (history) | The row's notes explicitly include a_claude_head_is_written_when_the_accept_is_in_its_user_settings_unless_it_reads_no_user_settings and a_head_whose_pid_now_belongs_to_another_process_is_neither_read_nor_written. Logs at 81632c6c5d, 0874b22c16 and 9aef6606de show SUN_LEN. No later recurrence of this nudge group is shown after closure. |
| test/rust-host/fgctl-store-conversion.test.mjs | 2 | p-eylbr3t7hn — backlog | Its notes explicitly include this sibling file being killed at 600 seconds. p-grmp3omcqn — backlog — owns the shared slow-disk investigation, whose link to these tests is stated as likely, not proven. p-5uaobb2x6o — backlog — owns different crash/init assertions and merely mentions conversion as already owned; it is not the conversion owner. These two records kept no log, so their failure cannot be assumed to be the later recorded timeout. |
| test/store/triggers.test.mjs + test/store/verbs.test.mjs | 2 each, same 2 records | no row found | Commits 345f6c1592 and 4eeffd78a2; both files fail alone too. No log survives, so the specific assertions and causes are unknown. The old event-store trigger row p-duxnm52lzh is about a different path and behaviour, not an owner for these store files. |

The closed three-target row is not interchangeable with p-ln6kvsltgm or
p-72ekvim57g (both `backlog`): those rows concern
`two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate`
getting lock-busy, not `shell_metacharacters_in_the_title_reach_the_file_as_text`
getting text-over-cap. The latter is what the retained logs show.
Likewise a later supervision_verbs failure alone is not evidence that all
three path-length failures came back.

Other named failures and related owners:

- `-p fgos-store-sqlite --test eight_writers`, 1 record, 26d83371a1:
  p-jjtybtdbvd — backlog. It owns
  `eight_processes_write_without_losing_an_event_or_waiting_a_second` and
  its one-second write bound failing under load; the row also records a
  later red on fg-server on 2026-12-30. p-fg4qqxz5e6 (backlog) gathers it too.
- `test/event-store/door-fixtures.test.mjs`, 5 records, all marked passed
  alone, at b2821e972a, ec097d86f6, 81632c6c5d, 0874b22c16 and 9aef6606de:
  p-hmx2bqbepf — backlog. Its E3-census timeout matches the retained logs.
  This file is not what kept those five verifies red.
- `a_missing_or_invalid_machine_id_refuses_admission_without_a_lead_or_a_commit`
  failed on the rerun in 81632c6c5d: p-6anwe7dr5x — backlog.
  It owns the same dirty-project assertion seen in that log.
- `kill_append::eight_real_processes_append_with_one_contiguous_sequence_and_identity`
  in the 9aef6606de log: p-mg74o2g2lf — backlog, which explicitly names
  this test. It is the old event-store append group, not sqlite eight_writers.
  `-p fgos-event-store --test all` was also red, not rerun and with no log, at
  1b02d331d0: 2 records of this target, the second with an unknown test name.
- 1b02d331d0, where almost every Rust target was red and not rerun, also adds one
  record without a log to backlog_add and questions_head (6 each) and to
  fgos-mailbox (4). With 786ff72197, supervision_verbs was red in 7. The groups
  above count only the records whose failure is known.
- `doc_check::a_projects_command_that_crashes_gives_unreadable_answers_or_runs_too_long_follows_its_on_fail`,
  1 red record, a53fcaa887: p-45fna6z7zr — backlog. The row names the
  four-second bound. It also appears in the later successful rerun at 36d72f28c7.
- `max_discoveries_starts_the_first_in_pull_order_and_holds_the_rest`,
  1 red record, a53fcaa887: p-bvzs5q2oen — backlog — names the longer
  test name ending `_and_zero_starts_none` and its sandbox socket refusal.
  The measurement uses the shorter name and keeps no log, so that particular
  cause is not established. This is after p-z2tm25dzm5 closed, but is a
  different supervision test, not the old-mail socket-path test.
- `test/setup/instruction-projections.test.mjs`, 1 fg-server red record,
  8541a4f285 (also in two fg-server2 records): p-cb3mo4m4k6 — backlog —
  owns date-driven stale projections, also gathered by p-fg4qqxz5e6 (backlog).
  There is no retained fg-server log proving the date was this record's cause.

For the following recurring groups, no row found that can be confirmed as
owning the recorded failure. Row asked of the secretary: the lead mailed these
names, commits and numbers, and the store group above, to head:secretary-miu on
2027-01-02. No answer had come when this report was written. `no row found`
below means that the row was asked for and is not open yet.

| Tests or target (as recorded) | Records | Commits | Ownership limit |
|---|---:|---|---|
| test/config/committed-config-render.test.mjs | 2 | 40e53e6d4b, 1dff8e797b | no row found for the observed cause; no logs. p-ul4fzg7m7f — done on 2026-12-15 — is historical ownership of a particular regenerateChain comment drift. The file was red again after it closed (2026-12-19), but whether that cause recurred is unknown. p-azkm4l6neu — backlog — asks for a later config-line check, not these older failures. The mailbox wording row also describes a later change. |
| test/scripts/doc-health.test.mjs | 2 | 40e53e6d4b, 1dff8e797b | no row found for the observed cause; no logs. Historical owner p-qgb3hetbef — done on 2026-12-24 — names dead references and unknown verbs. These two reds precede closure; this file is not shown red afterward in fg-server's sample. The open decision-id mint row is not an owner for an unspecified doc-health failure. |
| -p fgos-run-supervisor --test all (not rerun) | 6 | a865839133, c43d45176f, 40e53e6d4b, 0a10ea3974, 234abb107e, 1b02d331d0 | no row found for the unspecified failures. p-kgrxu2dkd2 and p-qp6ivithge (both backlog) own particular terminal/head_request tests; these old records name no such test, so matching the binary alone is insufficient. There is also a later failed-alone target at 26d83371a1, making 7 records of this target across the two rerun states; no log survives there either. |
| -p fgos-execution-engine --test all (not rerun) | 4 | 605e3a6f30, b4d0002555, 36f474d32f, 1b02d331d0 | no row found; the test names and cause are unknown. |
| -p fgos --bin fgos (not rerun) | 6 | 13962f264f, aec604d5ce, 8803bfc4d2, eb027314d0, 1b02d331d0, 436b6096e6 | no row found; the test names and cause are unknown. |
| -p fgos --bin fgos (failed alone) | 2 | 26d83371a1, a728f92c40 | no row found. No log survives for the first. The second log names routing::confined_tests::a_heads_session_start_rotate_write_and_save_go_to_its_socket_as_frames_with_the_content_read_in_its_cage and routing::confined_tests::every_row_of_every_persona_of_the_table_reaches_the_request_socket_in_its_policy_frame; neither name finds a row. The combined bin target appears in 8 records, but a common cause is not shown. |
| -p fgos --test all (not rerun) | 4 | 6c4ce651e1, e128f4073f, 1b02d331d0, 8d396e8b43 | no row found; the test names and cause are unknown. A fifth record at a728f92c40 failed alone on head_session::a_heads_write_and_save_go_to_its_socket_print_the_commit_and_a_write_not_published_is_refused_by_its_code. No row found for that name either; p-drgduss52o concerns a different head_session intent-owner-only assertion. |
| -p fgos-distribution --lib (not rerun) | 3 | 13962f264f, 8f374dd1c2, 1b02d331d0 | no row found for the unspecified failures; a row about a particular lock-acquire timeout is not enough to identify these. |
| -p fgos-host-runtime --test all (not rerun) | 3 | 0a10ea3974, 234abb107e, 786ff72197 | no row found; the test names and cause are unknown. |
| -p fgos-coding --test all (not rerun) | 2 | 8f374dd1c2, 1b02d331d0 | no row found; the test names and cause are unknown. |
| -p fgos-git --test publication (not rerun) | 2 | 8f374dd1c2, 1b02d331d0 | no row found for the unspecified failures; publication rows about other platforms or operations do not establish ownership here. |
| -p fgos --test supervision_verbs (not rerun) | 2 | 1b02d331d0, 786ff72197 | no row found for the unspecified failures. No log survives to match an individual test to the named rows above. |
| -p fgos-config --test all (not rerun) | 3 | 1b02d331d0, 8d396e8b43, 786ff72197 | no row found; the test names and cause are unknown. |
| -p fgos-git --lib (not rerun) | 2 | 1b02d331d0, 8d396e8b43 | no row found; the test names and cause are unknown. |

A failure that happens once and passes alone no longer makes a verify red:
Node tests have had that behaviour since before this window; Rust tests since
2026-12-25. This changes the red count without establishing that a fixed cause
has disappeared. The saved fg-server line is:

```text
green only because of the rerun alone: 2 04bded5871 36d72f28c7
```

The matching successful rerun lines in the main checkout's
`.fgos/runtime/test-affected-runs.jsonl` name `-p fgos --test store_link` at
04bded5871, and the doc_check command-limit test plus
`run_loop::a_batch_throws_the_failure_that_came_first_in_time_not_first_in_order`
at 36d72f28c7. The latter run-loop group is owned by p-qp6ivithge (backlog).
This is an explanation of the saved green count, not a new test run.

The names marked `(passed alone)` in the fg-server output are
`test/event-store/door-fixtures.test.mjs` (5 red records),
`test/scripts/convention-conformance.test.mjs` (1), and
`-p fgos --test message_bus_notice` (1). Another failure kept each record red.
Do not count them as seven green verifies or as seven unresolved red failures.
Separately, fg-server2's saved line is
`green only because of the rerun alone: 1 66a4c05174`; its marked names are
`-p fgos --test message_bus_notice` and `-p fgos --test message_bus`.
Those counts stay separate.

The remaining singleton targets are preserved in Output; with no retained log,
the report cannot identify their underlying assertion or assign a cause from a
file name alone. The open owner rows above describe work still to do; the done
rows describe history. None of the zero cause counts proves those fixes or
these outstanding groups green.
