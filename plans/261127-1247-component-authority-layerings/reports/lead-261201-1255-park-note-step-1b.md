# Park note: plan parked by owner order until Step 1b is done

Parked 2026-12-01 12:55 by owner order of 2026-12-01 12:50 (answer A, relayed by lead:SUPERVISOR): at most two
plans run at once, and Step 1b (plans 261201-1155 and 261201-1157) finishes before lanes 2A and 2B. The plan status
is `draft` until those two plans are `done`; then it goes back to `running` and restarts here.

## State at park

- No phase is done. Every phase in the table is still `ready`. Nothing of this plan landed.
- Phase 1 has no new work. Its unit (ticket `c-6310-1796103244695`, `unit-run-1796103245306-81e8ac2d`) ended in
  `infra-exec-failed` on executor `gemini` after 21 minutes, with no file written.
- Worktree `forgent-worktrees/261127-1247-component-authority-layerings-p01b`, branch
  `component-authority-layerings/p01b`, tip `a6c9fef5c5` (main at park time), is clean. Reuse it for phase 1, with
  `--sync main` once the sync path works, or recreate it from main.
- Worktree `forgent-worktrees/261127-1247-component-authority-layerings-p01` (branch
  `component-authority-layerings/p01`, tip `123eaf5f07`, the earlier reviewed spec) holds a half-done merge of main
  that a `fgos run --sync main` left behind when its commit was refused with `git-wal-corrupt`
  (`unit-run-1796103155890-0224517c`). The lead sandbox cannot run `git merge --abort` there. The supervisor said to
  leave it as it is (event `7142ef0f9dd8e434`); it goes to cleanup at close. Its commit `123eaf5f07` is the input
  phase 1 carries over.

## Next step on restart

1. Set `status: running` again, keeping `lead:`.
2. `fgos dispatch decide --for execute`, then run phase 1 in the p01b worktree with the prompt of ticket
   `c-6310-1796103244695`: bring the spec of `123eaf5f07` onto the branch, apply the step-2 amendments of
   `phase-01-spec-first.md`, and write the CAS-D25 and CAS-D26 (2) parts as decided, landing with plan
   `261201-1206-component-authority-decision-kinds-and-rendered-prose`.
3. If `gemini` fails again on infrastructure, report it and run with the next executor that decide answers.
