# Phase 02 report: wake door

fix(supervision): replace a finished or logged-out supervisor on wake and cap running plans

- Wake: a live supervisor that is `Idle` or `LoggedOut` is stopped and replaced (after the start grace); `Busy`/`Unknown` stay `already-live`.
- Login fact: dead-login wording on the head's live pane (agent protocol's own classifier). Read as `Activity::LoggedOut` in the host adapter and by `paneShowsDeadLogin` in `rotate.mjs`, which stops the logged-out head first and skips the final-turn wait.
- Cap: `admission_load` = running plans on this machine (leadless and owner-waiting included) + unnamed live/unknown Identity leads, compared with `supervisor.maxLeads`; hold code `held-max-leads`. Config doc line says it caps running plans.
- Behavior change: the old "waiting lead holds no slot" exemption is retired for admission (test inverted: `a_running_plan_waiting_on_an_owner_question_still_holds_its_slot`).

Verify: `cargo test -p fgos-supervision` green (wake 52); `node --test test/session-rotation/rotate.test.mjs` 45 pass; `cargo test -p fgos --bin fgos dead_login` pass; fmt clean. `cli_tests` not run (no cli-level case changed).

Not done / outside scope: `core/config-schema/supervisor.schema.yaml` line 8 still says "Most leads ... In leads." and must match the standard's doc line. The keeper's lead-need check (`wiring/supervision.rs` ~2750) still uses `lead_counts`; the `supervisor plans` view keeps `leadsLive`. Setting maxLeads 2 is the plan's host step.
