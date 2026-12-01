# Phase 7: Handoff as close one record, open the next

> **Moved here unchanged** from `plans/261125-1125-orchestration-skeleton-players/phase-07-handoff-records.md` (D1 of
> `plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md`). The old plan's "phase 6" is phase 3 of this
> plan; phase 5 of the keeper plan is done. Acceptance criterion 4 of this plan: a settled discussion whose
> `discussion-settled` event was dropped still yields one planner start on the next tick, because the record is
> standing (computed from the trunk's discussions and plans each tick), not one-shot. The verify line below adds one
> case for that: no event in the queue, one settled discussion with no plan naming it -> one planner `Start`.

Owner confirmed OS-D12 and OS-D19 as final on 2026-11-22 (`q-e2bpqz65c2`). Depends on phase 6, and on phase 5 of plan `261122-0056-orchestration-skeleton` (the keeper plan, done before this plan starts). Decision: OS-D19 (a
handoff between steps closes one record with `outcome: done` and the domain opens the next with `needs`; the payload
and trust boundary stay per `routing-handoff.md`). The three paths of today converge on this shape.

## Inputs

- `packages/supervision/rust/src/supervisor.rs` (`supervisor raise --kind coordination-handoff`).
- `packages/supervision/rust/src/discussion_source.rs`, `core/watcher/definitions/discussion-settled.query.json`
  (settled discussion -> planner, today through a supervisor wake).
- `packages/supervision/rust/src/sources.rs` (phase 5).
- `core/skills/fgos-supervisor/SKILL.md`; `docs/platform/runner/contracts/routing-handoff.md`.

## Footprint

`packages/supervision/rust/src/sources.rs`, `packages/supervision/rust/src/discussion_source.rs`,
`packages/supervision/rust/src/supervisor.rs`, `packages/supervision/rust/tests/sources.rs`,
`packages/supervision/rust/tests/discussion_source.rs`, `core/watcher/definitions/discussion-settled.query.json`,
`core/skills/fgos-supervisor/SKILL.md`, `apps/fgos/src/wiring/supervision.rs`.

## Steps

1. Discussion source: a settled discussion with no plan yet yields a record `item: <discussion id>`, `step: plan`,
   `needs: { role: planner }`; a plan whose `source` names the discussion closes it (`outcome: done`). The
   `discussion-settled` definition then only raises the event; the start comes from the keeper, not a supervisor wake.
2. `supervisor raise --kind coordination-handoff`: becomes a record close plus open through the source that owns the
   item; keep the verb as the entry, drop its separate wake path in the same commit (L10).
3. Agent-to-agent handoff inside a case stays the case's own next activity (phase 5 source); nothing extra.
4. Update the supervisor skill: it no longer starts planners for settled discussions.

## Verify

`cargo test -p fgos-supervision --test sources --test discussion_source`. Pass: a settled discussion yields one
planner record and one start; landing a plan that names it closes the record; a coordination handoff closes one record
and opens the next with one start; no supervisor wake is needed for either.

## Rollback

Revert the phase commit; the supervisor wake path for settled discussions returns with it.

## Delivered differently (recorded at review, 2026-11-30)

- **Step 2 (coordination handoff as a record close plus open) is not delivered.** `coordination-handoff` is one kind on the supervision queue (`packages/supervision/rust/src/queue.rs`), drained by the supervisor like every other event; it has no handoff-only wake path to retire, and no scheduling source owns a handoff item, so a close plus open would need a new record store. That is a new mechanism (RUL104), and no acceptance criterion rests on it (criterion 4 covers the settled discussion only). Named debt for the closing report: if handoffs should become records, a discussion first decides which source owns them.
- **The phase's inputs named `supervisor.rs` for the raise;** the raise is `raise_event` in `apps/fgos/src/wiring/supervision.rs` over `queue.rs`.
- **`core/config-standard/watcher.yaml` and `packages/supervision/rust/src/wake.rs` were added to the footprint** (widen `4a7d43770a`, criterion 4): the new `discussions` source is read only when it is listed in `watcher.schedulingSources`, and the discussion folder rule now has one copy in `discussion_source.rs`.
- **`docs/platform/supervision/spec.md`** still says the `discussion-settled` event starts the planner; phase 8 updates it.
- **Review fixes (2026-11-30):** a plan whose `source` names the discussion by an older path (`docs/discussions/<topic>/`, `docs/history/<topic>/`) now closes it by topic; the planner record has one round (a planner that lands no plan goes to judgement, not a restart); a missing trunk is a failed source, not "nothing"; `core/skills/fgos-secretary/SKILL.md` was added to the footprint (widen `520a376116`) so the secretary no longer raises and wakes for a settled discussion.
- **Before the release that carries this change:** four settled discussions have no plan because their outcome went to backlog rows (`ds-4pnwlztwq7-supervisor-review`, `ds-heog63l6a7-rust-verb-s4-revalidate`, `ds-rsnnaisqfu-fix-plan-0837-for-ready`, `ds-wham5txfkv-node-rust-port-inventory`). Unless their status is set to `done`, each gets one planner round once the release is active. Handed to the supervisor.
- **Named debt:** `settled()` walks the trunk history under discussions every tick (a cache later); no test covers the no-trunk error.
