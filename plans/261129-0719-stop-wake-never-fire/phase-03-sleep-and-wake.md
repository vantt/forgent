# Phase 6: Sleep and wake of players

> **Moved here** from `plans/261125-1125-orchestration-skeleton-players/phase-06-sleep-and-wake.md` (D1 of
> `plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md`). The text below is unchanged; the old plan's
> "phase 17" is phase 2 of this plan, and phases 5 and 16 of the keeper plan are done. Two amendments follow at the end
> (D2 and the secretary's source); where they and the text differ, the amendments win. Acceptance criteria 2, 3 and 5
> of this plan.

Depends on phase 17, and on phases 5 and 16 of plan `261122-0056-orchestration-skeleton` (the keeper plan, done before this plan starts). Decisions: OS-D18 (sleep ends the session by default; a head talking with a person
may sit in its pane and be woken by mailbox or wake, up to a configured limit, then falls back to the default). The
limit is decided in plan.md: `watcher.conversationSleepMaxSec`, default 43200. Amended 2026-11-23 by the settled
discussion `ds-6psli4i4xl-workspace-ownership-survey-for-sleeping-leads` (D1 to D3, its hand-off items (a) to (f)): a
slept lead keeps its worktree and unlanded work, the sleep state lives in the head record, and the woken lead continues
in the same worktree.

## Inputs

- `packages/supervision/rust/src/keeper.rs` (phases 4, 5); the wake door's `StopSession` and `Activity` ports.
- `docs/platform/runner/contracts/routing-handoff.md` (what a successor receives).
- `core/config-standard/sessionRotation.yaml` (personas `secretary` and the shaper are the conversation heads).
- Hand-off (a): the checkout door `packages/execution/checkout/src/work_remove.rs` (refuses `worktree-dirty-preserved`
  and `worktree-delivery-unproven`; every remover goes through it), the lead skill's worktree naming
  (`core/skills/fgos-lead/SKILL.md` step 1, `<plan dir name>-p<NN>`), and `src/session-host/head-start.mjs`
  (`writeHeadPlacement`).
- Phase 16's `session stop --reason sleep --wake-at` and `fgos session list`; phase 17's wake choice in
  `startHeadSession`.
- The land door `run_land` in `apps/fgos/src/wiring/supervision.rs` (removes only a landed, clean worktree).

## Footprint

`packages/supervision/rust/src/keeper.rs`, `packages/supervision/rust/tests/keeper.rs`,
`core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml`, `apps/fgos/src/wiring/supervision.rs`,
`core/skills/fgos-lead/SKILL.md`, `apps/fgos/tests/sleeping_lead_worktree.rs` (new).

## Steps

1. Add `watcher.conversationSleepMaxSec` (default 43200, minimum 60) and `watcher.conversationPersonas` (default
   `[secretary, shaper]`) to the standard and the schema.
2. Keeper rule: a head whose records all wait (`waitingOn` set) and whose activity is `Idle` is stopped through
   `StopSession` (reason `sleep`), unless its persona is a conversation persona and it has been idle less than the
   limit. `Unknown` activity is never stopped. The stop is a Session Host retire (hand-off (c), D2): the wiring's
   `HostStop` adapter runs `session stop <persona> --name <name> --reason sleep --wake-at <until> [--plan <dir>]
   [--phase <NN>]`, `until` being the earliest `waitingOn.until` of the head's records (a head whose records wait only
   on a person or an event gets the conversation limit as its `until`), plan and phase from the record when it names
   them. Phase 16 writes the sleep fields and the `sleep` handoff (hand-off (e), first half); the keeper writes nothing
   itself.
3. When its record becomes actionable again (the `until` passed, read back by the plan source from `placement.json`,
   phase 5), the existing start path starts the successor; phase 17 picks resume or fresh with the handoff. No pane or
   lane is held while asleep, and nothing holds the worktree: it is safe only through the checkout door's refusals
   (D1).
4. Hand-off (b), D1: the woken lead's brief names plan and phase (phase 17's wake line or the handoff). Add to the
   lead skill step 1: before creating a phase worktree, look for `<plan dir name>-p<NN>` in `git worktree list` and
   reuse it when present; create only when absent. Nothing stores a copy of the path.
5. Wake the secretary on new owner input (owner choice C of 2026-11-22, handed off from plan
   `261122-0118-heads-stable-and-able` phase 10, supervision event `cda876817cff4f21`): a new owner question in the
   question store, or new mail to the secretary, makes her record actionable, so an idle or sleeping secretary is
   woken (or a successor started) within one watcher interval. That plan ships only a 15-minute timer inside the
   secretary session, kept as the slow fallback; it builds no wake path, so this step is the only one. If the question
   store or mailbox source is not yet a keeper source after phase 5, widen this phase's footprint in the plan rather
   than adding a path beside the keeper.

## Verify

`cargo test -p fgos-supervision --test keeper` and `cargo test -p fgos --test sleeping_lead_worktree`. Pass:

- an idle lead whose record waits is stopped with `sleep` and the `until` of its record; an idle secretary is kept
  under the limit and stopped past it; a busy or unknown head is never stopped; the record turning actionable starts
  a successor (`keeper`);
- hand-off (f): a lead slept with a committed but unlanded change and an uncommitted one, then a land of another
  branch and `fgos worktree` cleanup, finds both changes in `<plan dir>-p<NN>` on waking, and its start reuses that
  worktree (`sleeping_lead_worktree`, real git in a temp repo, fakes only for the CLI);
- `fgos session list` shows the slept head as `sleeping` with its `wakeAt` (in `sleeping_lead_worktree`, one wiring
  check; the cases are owned by phase 16's `head-list.test.mjs`);
- light-sleep resume, heavy-sleep and refused-resume handoff are owned by phase 17's `head-start.test.mjs`, not
  copied here.

## Rollback

Revert the phase commit; heads then stay in their panes as today and the lead skill creates worktrees as before.

## Amendments from ds-aozqmqwk5h (this plan)

### A1. A passed `until` starts a successor (D2)

Today `keeper::decide` (`packages/supervision/rust/src/keeper.rs`, the `waiting_on` branch) only raises
`until-expired` once and never starts anybody, so step 3 above has no path. Change: a record whose `waitingOn.until`
has passed is treated as no longer waiting and falls through to the `needs` branch (same round cap, `actor-live` wake,
`identity-unknown` hold and start caps as any actionable record), so a not-live actor gets `Start`. The
`until-expired` raise is dropped in the same commit (L10): it was a signal with no consumer of its own; check
`core/watcher/definitions/` and `apps/fgos/src/wiring/supervision.rs` for a reader of the `until-expired` kind with
`rg -n until-expired` and move any reader to the start. A record whose `until` is not yet due still yields nothing.

### A2. The secretary's record comes from the question store (step 5 made concrete)

`watcher.schedulingSources` lists `plans` and `workflow-cases` only (`core/config-standard/watcher.yaml`), so step 5's
widening is needed. Add one source, `questions`, in `packages/supervision/rust/src/sources.rs` beside `Plans` and
`WorkflowCases`: one record `item: secretary`, `step: owner-input`, `needs: { kind: role, ref: <the secretary's
role> }`, with no `waitingOn` while an open owner question (or unread mail to the secretary) exists that the
secretary has not seen since her last start, and no record otherwise. Its facts come through a port the wiring fills
from the question store's door (`fgos questions` list read) and the mailbox door, never by reading their files. Add
`questions` to the default `schedulingSources`, and read it in the wiring's source switch
(`apps/fgos/src/wiring/supervision.rs`, the `match name.as_str()` over sources). The 15-minute `/loop` tick inside the
secretary session stays as the slow fallback. Owning proof: one case in `packages/supervision/rust/tests/sources.rs`
(an open question unseen -> one actionable record; none -> no record) and one keeper case (that record with the
secretary not live -> `Start`).

### Footprint (this plan)

The footprint above, plus `packages/supervision/rust/src/sources.rs`, `packages/supervision/rust/tests/sources.rs`.

### Verify (this plan)

`cargo test -p fgos-supervision --test keeper --test sources` and `cargo test -p fgos --test sleeping_lead_worktree`.
Pass: as above, plus: a sleep record past its `until` starts a successor on the next keeper run and one not yet due
starts nobody (criterion 2); an unseen open owner question makes the secretary's record actionable (criterion 5).

## Delivered differently (recorded at review, 2026-11-30)

- **A2, mail.** The `questions` source counts open owner questions only, not unread mail to the secretary: `fgos mailbox send --wake` already wakes her, so a mailbox fact in the source would be a second path to the same wake.
- **Keeper sleep of a live head (step 2) has no production input yet.** The rule is implemented and proven in `keeper` tests, but no source gives a live head a waiting record today: the plans source sets `waitingOn` only for a lead that is not live, workflow-case records need capabilities, and the questions record never waits. Waking a slept head (criteria 2, 3, 5, 7) does not depend on it. Named debt for the closing report: a source that projects a live lead's wait (for example from its parked phase) so the keeper can sleep it.
