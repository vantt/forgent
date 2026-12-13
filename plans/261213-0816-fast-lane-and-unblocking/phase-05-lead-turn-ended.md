# Phase 5: A lead that stops with phases left is raised at once

No owner question: the owner set this directly on 2026-12-13. Serves acceptance criteria 9 and 10.

## Inputs

- `plan.md` (Outcome, criteria 9-10); `docs/platform/supervision/spec.md` section 1.2 (keeper, tend steps, "Idle head
  with unread mail is woken"), section 6.1 (missed idle lead).
- `apps/fgos/src/wiring/supervision.rs`: `tend_heads`, `nudge_idle_heads`, `pane_activity`, `tickets_activity`,
  `keep_silent_sessions`, the raise of `user-manager-gone`; `packages/supervision/rust/src/watcher.rs`
  (`idle_nudge_step`, the pure decisions) and its tests.
- `core/watcher/README.md` (raises without a definition file, re-measure query).
- `.fgos/config.yaml` lines of `watcher.sessionIdleLimit`.

## Files this phase may write

`packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`,
`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/watcher/README.md`,
`docs/platform/supervision/spec.md`, `.fgos/config.yaml`.

## Steps

1. Pure decision in `watcher.rs`: `lead_turn_ended(activity, running_ticket, plan) -> Option<Raise>` raises only for a
   pane `Idle`, no running ticket (`tickets_activity` is `None`), and a `running` plan with at least one phase not
   `done`, `withdrawn` or `parked`; the id is `lead-turn-ended|<role>|<instant>`, where the instant is the head's last
   activity, so one idle period raises once.
2. Wiring: in `tend_heads`, after the login refresh and beside `nudge_idle_heads`, for each live lead (role prefix
   `head:lead-` or `lead:`) of a plan on this machine, read pane and tickets with the existing functions and raise
   through the existing queue raise, kind `lead-turn-ended`, subject the lead role, `nextCommand`
   `fgos session read <role>`; its action is `watcher.actions.lead-turn-ended`, else the default action. Read the plan
   through the portfolio reader the wiring already holds; read no pane for a head that is not a lead.
3. Tests: `packages/supervision/rust/tests/watcher.rs` (each condition of criterion 9, one per case, and the stable id);
   one wiring case in `apps/fgos/tests/supervision_verbs.rs` (an idle lead with a ready phase and no ticket raises one
   event across two ticks).
4. `.fgos/config.yaml`: `watcher.sessionIdleLimit: 2`, with an `@fgos:why` naming the speed audit of 2026-12-13 and the
   owner's order (75 minutes to notice an idle lead), keeping the existing `@fgos:doc` line.
5. Docs: `docs/platform/supervision/spec.md` section 1.2 gains the turn-end raise; `core/watcher/README.md` lists
   `lead-turn-ended` as a raise the watcher makes itself, with the 24-hour re-measure query of acceptance criterion 16.
6. Run the land-ready close step of `domains/coding/AGENTS.md`; commit.

## Verify

`cargo test -p fgos-supervision --test watcher`, `cargo test -p fgos --test supervision_verbs`,
`node --test test/config/committed-config-render.test.mjs` and `node --test test/skills/fgos-supervisor-idle-lead.test.mjs`
pass. Land with `fgos land <branch> --test test/config/committed-config-render.test.mjs`.

## Rollback

Revert the land commit; or set `watcher.actions.lead-turn-ended: none` and `watcher.sessionIdleLimit: 5` with
`fgos watcher tune` without code.
