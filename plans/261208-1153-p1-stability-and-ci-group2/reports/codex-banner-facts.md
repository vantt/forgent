# Codex update banner: facts (phase 3)

Outcome: no real screen of the codex update banner exists on this machine, so no vector and no `codex.rs` change was made. The banner text, dismiss key and marker are unknown.

## Search for a recorded screen
- Fixtures in `packages/agent-protocol/contracts/fixtures/terminal/codex/` (ready, working, trust-dialog, hooks-review, `*-banner-updated`): none shows an update prompt. The `banner-updated` files show a v0.166.0 header with a normal composer, not a dialog.
- `/home/vantt/projects/forgent/.fgos/assignments/**`, `.fgos/runtime` (outside `git-candidates`) and the repo's `.txt`/`.json`/`.log` files: the only hits for "update available" are the backlog row text and a supervisor session transcript quoting that row; hits in other files are omp/pi screens, not codex.
- The 2026-11-17 hung seat (`run_asgn_8e8e56bb_..._op_018_01`) kept no screen in the repo; the measures template only describes it.

## Live attempt (safe, no fgos run)
Started the installed `codex` (0.161.0) alone in a throwaway tmux session in the scratchpad for 12 s, then killed it. It reached the normal composer with no update prompt. `~/.codex/version.json` reads `latest_version 0.153.4`, `last_checked_at 2026-09-06`, `dismissed_version null`: the update check did not refresh (older than the installed version), so the banner cannot be provoked here. No `fgos run` was started.

## Step 4: does a step timeout fire when the brief was never delivered?
Read only, not run live:
- `packages/agent-protocol/rust/src/terminal/mod.rs` `confirm_submitted` is bounded by `SUBMIT_CONFIRM_MS`; an undelivered brief under a screen that is not blocked, working or a draft ends as `DeliveryUnknown`, not as a hang.
- `packages/run-supervisor/rust/src/supervise/terminal.rs` (around lines 627-650): the supervise loop checks cancel, `soft_deadline_passed()` and idle on every tick, with no condition on delivery state, then calls `begin_provider_stop`; `supervise.rs` `outcome_for` maps `soft-deadline`/`idle`/`hard-ceiling` to `timeout`. By reading, the deadline fires whatever the delivery state. Not confirmed by a live run: the 2026-11-17 observation (timeout "never fired") predates the current supervisor and may be fixed; no gap proven.
- The "one verb stops a single run" clause is an idea (not checked here).

## Row request for the closing report
Keep `p-hmgeirtvfb` `proposed`. Request: capture a real codex update-banner screen the first time it occurs (codex newer than the installed one, network reachable), then add the `StartBanner`/`setup_markers` entry and vector; until then the profile cannot name the banner.
