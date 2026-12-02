# Phase 02 report: wake door

fix(supervision): replace a finished or logged-out supervisor on wake and cap running plans

- Wake: a live supervisor that is `Idle` or `LoggedOut` is stopped and replaced (after the start grace); `Busy`/`Unknown` stay `already-live`.
- Login fact: dead-login wording on the head's live pane (agent protocol's own classifier). Read as `Activity::LoggedOut` in the host adapter and by `paneShowsDeadLogin` in `rotate.mjs`, which stops the logged-out head first and skips the final-turn wait.
- Cap: `admission_load` = running plans on this machine (leadless and owner-waiting included) + unnamed live/unknown Identity leads, compared with `supervisor.maxLeads`; hold code `held-max-leads`. Config doc line says it caps running plans.
- Behavior change: the old "waiting lead holds no slot" exemption is retired for admission (test inverted: `a_running_plan_waiting_on_an_owner_question_still_holds_its_slot`).

Verify: `cargo test -p fgos-supervision` green (wake 52); `node --test test/session-rotation/rotate.test.mjs` 45 pass; `cargo test -p fgos --bin fgos dead_login` pass; fmt clean. `cli_tests` not run (no cli-level case changed).

Not done / outside scope: `core/config-schema/supervisor.schema.yaml` line 8 still says "Most leads ... In leads." and must match the standard's doc line. The keeper's lead-need check (`wiring/supervision.rs` ~2750) still uses `lead_counts`; the `supervisor plans` view keeps `leadsLive`. Setting maxLeads 2 is the plan's host step.

## Review fixes

- Logged out needs both: `classify_pane` (`apps/fgos/src/wiring/supervision.rs`) reads the screen only for a live pane whose status is idle, so a working or blocked pane is `Busy` and its screen is never read. The notice is searched in the last 6 non-empty lines only, and a `fatal:` line (git) is dropped before the agent protocol's classifier runs. Tests: git auth screen and a quoted login line are not logged out; a working pane is never logged out; a real idle login screen is.
- One door for rotate: no existing host verb carries the fact. The only activity verb is terminal-control `inspect` (`packages/terminal-control/rust/src/route.rs`, outside this unit's scope), and it reports status, not the login fact. Rotate's regex copy and `paneShowsDeadLogin` are removed; the logged-out stop now runs only when a `ports.loggedOut` fact is supplied, so today rotate never treats pane text as logged out. Carrying the fact needs `inspect` (or a sibling) to return it from the Rust classifier: a follow-up write in `packages/terminal-control/rust/src/route.rs` plus wiring in rotate.
- Rotate tests: no `loggedOut` fact means no stop and no `old-logged-out` incident; a refused start after the logged-out stop reports `start-refused` (the old-not-live mapping is skipped when this rotation wrote the stop itself).
- Wake: a live finished supervisor is stopped only after the start grace and the backoff check pass; a backed-off start leaves it running and reports `backoff` (`a_finished_supervisor_is_left_running_while_a_start_is_backed_off`).
- Cap: one `lead_load` (`supervisor.rs`) replaces `admission_load`, `lead_counts` and the waiting-lead rule. Running plans here count once each; a live or unknown lead adds one only when no running plan accounts for it (plan `lead` field, or the lead role of the plan's head name). Used by admission, the keeper's lead-slot check and `supervisor plans` (`leadsLive`); `leadsWaiting` is gone from the view.
- Config: the schema description of `maxLeads` now matches the standard's doc line exactly.
- Spec updated (`docs/platform/supervision/spec.md`).

Not done, outside scope (needsWrites): `apps/fgos/tests/supervision_verbs.rs` lines ~1094 and ~1133 still assert `leadsWaiting` and the "counted waiting" case; they fail until updated to the new count. `OpenQuestions` and the `questions` argument of `supervisor::plans` stay (unused, `_questions`) because `packages/supervision/rust/tests/portfolio.rs` and `keeper.rs` still implement and pass it; remove them with those files. `cli_tests`/`supervision_verbs` not run.
