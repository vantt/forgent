# Phase 1: Standing-order source starts the next planner

Row p-x27xexadzk. Criterion 1. Independent of every other phase.

## Inputs

- `plans/standing-orders.md` (newest dated section, numbered steps) and `core/skills/fgos-supervisor/SKILL.md`,
  section "Standing order: the next step's planner" (the selection rule to move into code).
- `packages/supervision/rust/src/discussion_source.rs`, `sources.rs` (`Source`, `Discussions`), `keeper.rs`
  (`Record`, `Need`, `decide`), `supervisor.rs` (`lead_load`), `wake.rs` (`CAPACITY_KINDS`).
- `apps/fgos/src/wiring/supervision.rs` around the `discussions` source wiring (the `schedulingSources` match, about
  line 3192) and the planner start/claim path the discussion record uses.
- `core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml` (`schedulingSources`).
- `docs/platform/supervision/spec.md` section 1.2 ("Settled discussion", keeper).
- Prior art: commits `807e6267fa` (skill text) and `7ad8424d5a` (discussion record). Run
  `git log -S'standing-order' -- packages apps core` before designing.

## Footprint

`packages/supervision/rust/src/standing_order_source.rs` (new), `packages/supervision/rust/src/lib.rs`,
`packages/supervision/rust/src/sources.rs`, `packages/supervision/rust/tests/standing_order_source.rs` (new),
`packages/supervision/rust/tests/sources.rs`, `apps/fgos/src/wiring/supervision.rs`,
`apps/fgos/tests/supervision_verbs.rs`, `core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml`,
`.fgos/config.yaml` (regenerated doc lines only), `core/skills/fgos-supervisor/SKILL.md`,
`plugins/fgOS/skills/fgos-supervisor/SKILL.md` (generated copy, regenerated at land),
`docs/platform/supervision/spec.md`, `changelog.d/261208-1813-no-waiting-standing-order.md`.

## Steps

1. Run `fgos dispatch decide --for impact-analysis --json`; when full, `impact` upstream on `Discussions` and the
   `schedulingSources` reader. Cross-check callers with `rg`.
2. Write the failing tests first in `tests/standing_order_source.rs`: given a standing-order text, a set of plans
   (their `source:` lists and statuses), a set of backlog rows and discussions, and live heads, the source yields one
   record for the first step that is not planned (named by a plan `source:` at any status but `withdrawn`, or its row
   is `done`), none when every step is planned or superseded by a newer dated section, none at the cap (the tighter of
   `supervisor.maxLeads` and 2, counted by `lead_load` plus live planners), none when a planner for the item is live,
   and a named hold (not a start) when the step names no item a planner can bind to (the keeper reports it as needs
   judgement; no invented work).
3. Implement `standing_order_source.rs` as one more `Source` with the same record shape as `Discussions` (item, step
   `planner`, `needs` a role `planner-<handle>`), parsing only the newest dated section's numbered steps through one
   small pure function. The planner start goes through the existing claim door the discussion record uses
   (`held-claimed`, `held-other-machine` start nothing and raise once). Do not read `plans/standing-orders.md` through
   a second parser if one exists: `rg` its name first and reuse it.
4. Wire it in `apps/fgos/src/wiring/supervision.rs` under the source name `standing-orders`; add it to the default of
   `watcher.schedulingSources` in `core/config-standard/watcher.yaml` and the schema; regenerate `.fgos/config.yaml`
   (only `@fgos:doc` lines and the list may change; a changed key value is a stop and a `coordination-help`).
5. One wiring proof in `apps/fgos/tests/supervision_verbs.rs`: a tick over a project with a newest order, a freed
   lane and a settled input starts one planner through the real keeper adapter, and a second tick starts none.
6. Reduce the supervisor skill's "Standing order" section to a pointer: the keeper runs the rule; the supervisor only
   handles the `coordination-help` raise for a step with no planner input. Update the supervision spec (section 1.2,
   decision history line) in the same change; remove the sentence "Not delivered ... no urgent yield" only if phase 8
   has not rewritten it (leave it to phase 8).
7. Changelog fragment: user-visible: the next planner opens without a supervisor wake.

## Verify

`cargo test -p fgos-supervision --test standing_order_source --test sources`,
`cargo test -p fgos --test supervision_verbs standing_order`, `node scripts/plan-contract-check.mjs --plan
plans/261208-1813-no-waiting-on-people`. Pass: every case of step 2 passes, and the keeper test of step 5 shows exactly
one start across two ticks.

## Rollback

`git revert` the phase commit; the source name disappears from the default list, the supervisor skill text returns, and
the supervisor fills the lane when woken, as before.
