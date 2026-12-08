# Progress (branch land-gate-blockers-group1, machine fg-server, not landed)

Disk on this machine is at 99% (about 8 GB free); a cold Rust build needs far more, so Rust phases wait on space.

- Phase 3 done: runner refuses a non-test positional; the new case passes alone. The whole run-tests.test.mjs file is slow and was still running when this was written.
- Phase 5 done with concern: the confined mailbox test now removes every base; a green-run `after` could not be seen because the Rust host is not built here.
- Phase 7 done with concern: the check lives in Node `placeHead` and adds a small best-effort `git fetch origin <trunk>` (20 s timeout) because Node has no fetch port. 53/53 head-start tests pass; the default readers are untested (fakes injected).
- Phase 1 done: capacity-held at run_land and in take_gate (covers release check and release run). Proofs pass.
- Phase 2 done, partial: head kind, headTargetBudgetGb (default 15), trim and reap proofs pass. Not done: live sizes (host step), config doc regeneration (project file carries no cleanup budget keys), cli_tests worktree (disk).
- Phase 4 done: the execution world drops CLAUDE_CONFIG_DIR and the herdr pane variables; the dispatch explain case passes with CLAUDE_CONFIG_DIR set (the herdr variables, not CLAUDE_CONFIG_DIR alone, broke it in an agent pane). One unrelated case, a_dispatched_writing_run_is_refused_by_the_port, fails with or without the caller environment (needs the node addon library beside the host, not built by a narrow run).
- Phases 9, 8, 14 not started: free disk fell to 3.0 GiB, below the 6 GiB stop line, while this run's own build directory is a stable 2.4 GiB, so another process is consuming the disk.
- Phase 9 done (criterion 9): a gate-lane-busy refusal and the waiting gate log name the holder (verb, ticket id, start, expected free about start plus the longest of the last five done tickets of that verb, or unknown), or "a process outside the ticket store". Criterion 13 left as named debt: a release run yielding to a waiting lead check needs a waiting marker plus a per-caller sweep rule in the shared lane take, a new protocol beyond the existing lock primitive and this footprint; remainder: open a backlog row.
