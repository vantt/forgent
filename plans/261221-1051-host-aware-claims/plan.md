---
contract: plan-v1
title: "Host-aware claims and coordination events: epoch-fenced claims, machine presence, pin and hint, takeover, owner machine on every event"
status: draft
base: bea83f099c571df4c0d9dab9ecdc7fad16adf528
blockedBy: []
footprint:
  - plans/261221-1051-host-aware-claims/**
  - packages/work-item/rust/src/**
  - packages/work-item/rust/tests/**
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/work-item/contracts/work-item-events.v1.json
  - packages/work-item/contracts/work-item-refusals.v1.json
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_door.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/src/wiring/head_session/start.rs
  - apps/fgos/src/wiring/head_session/vectors.rs
  - apps/fgos/tests/head_session.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/land/refusal.rs
  - packages/land/rust/src/**
  - packages/land/rust/tests/land.rs
  - apps/fgos/src/wiring/presence.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/mailbox_sync.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/tests/**
  - packages/distribution/contracts/doctor-registry.v1.json
  - apps/fgos/src/wiring/doctor/identity.rs
  - apps/fgos/src/cli_projector.rs
  - packages/identity/rust/src/presence.rs
  - packages/identity/rust/src/machine.rs
  - packages/identity/rust/src/lib.rs
  - packages/identity/rust/src/provider.rs
  - packages/identity/rust/tests/**
  - packages/identity/contracts/identity.read.v1.json
  - packages/identity/contracts/identity.write.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/rust/src/catalog.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/src/fast_lane.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/src/queue.rs
  - packages/supervision/rust/src/supervisor.rs
  - packages/supervision/rust/tests/**
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - docs/platform/work-state/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/identity/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/land/spec.md
  - core/skills/_shared/plan-contract.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - changelog.d/**
source:
  - plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md
  - p-4eaehl47am
created: 2026-12-21
---

# Host-aware claims and coordination events

Settled discussion: `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` (decisions D1-D5 in §4, the
owner's pin decision V20 and hint decision V21 in §3, the design in §6, the task list T1-T5 in §7). Bound row:
`p-4eaehl47am`. Every choice below cites the decision it honors; none is reopened.

Facts checked on main at `bea83f099c` before writing (each phase file repeats the ones it needs):

- **The claim ref** (`apps/fgos/src/wiring/backlog_door.rs`, `GitClaims`): the commit message of
  `refs/fgos/claims/<kind>/<id>` is the JSON `{holder, host, base, at, nonce}`, unsigned, with a fixed author
  `fgOS claim`. `ClaimHolder` (`packages/work-item/rust/src/lib.rs`) has `holder, host, base, claim_ref`; the
  `ClaimRef` port has `create`, `advance`, `read_holder`, `delete`. `advance`/`delete` refuse when the origin holder's
  host is not this machine. There is no epoch, no session handle, no takeover and no handoff.
- **Refusal text built in several places**: `refuse_held`/`refusal_text` in `backlog_door.rs`;
  `format!("held-other-machine:{host}")` again in `packages/supervision/rust/src/portfolio.rs` (`admission_hold`,
  `planner_claim`, `claim_planner_on_record`) and in `apps/fgos/src/wiring/head_session/start.rs` (`origin_hold`).
- **`planner_claim`** (`portfolio.rs`) has no production caller; only `packages/supervision/rust/tests/portfolio.rs`
  and `tests/standing_order_source.rs` call it. Production goes through `claim_planner_on_record`.
- **Lead-start reads the frontmatter, not the ref**: `origin_hold` (`head_session/start.rs`) reads `host`, `lead`
  and `status` from `plans/<dir>/plan.md` at origin's tip.
- **Land does not check the claim holder**: `running_plans`/`admitted_scope` (`apps/fgos/src/wiring/land.rs`) read
  only the claim `base` of the running plan the branch serves (`land_plan`).
- **Plan `host` is a frontmatter field**, parsed in `portfolio.rs` and used by `admission_hold`
  (`held-other-machine:<host>`) and placement; `packages/work-item/contracts/backlog-door.v1.json` has no host flag,
  so a row cannot be pinned and nothing pins or unpins through a door. Nothing expresses a soft preferred machine.
- **The coordination queue** (`packages/supervision/rust/src/queue.rs`): payload `{id, kind, ref, ts, reason,
  nextCommand}`, no machine field; `supervisor::done` refuses `events-unhandled` on any open event of any machine;
  `supervisor::successor` turns every `question-answered` into a successor whatever the asker's machine.
- **OS timers** (`packages/distribution/rust/src/timer.rs`): `mailbox-sync`, `account-probe`, `watcher-tick`
  (`fgos watcher tick --dir <project>`). No presence ref exists.
- **Presence cannot ride the watcher alone**: `watcher.enabled` defaults to `false`
  (`core/config-standard/watcher.yaml:6`) and this project's committed `.fgos/config.yaml` does not turn it on, while
  `mailbox.crossMachine.enabled` is `true` there. A machine with neither timer publishes nothing.
- **The git publication port allows only listed ref namespaces**: `packages/git/rust/src/publication.rs` (own refs
  `refs/fgos/events/`, `local-events/`, `branch-events/`, `mail-bodies/`, `claims/`; fetch refspecs for events,
  claims and mail bodies only). `refs/fgos/presence/` must be added there.
- **Writers carry their machine**: `Writer.machine` in `packages/work-item/rust/src/model/event.rs`, so the fold can
  tell who wrote an old-epoch event. The question asker (`supervisor::Asker`) has no machine field; the store
  adapter `StoreAskers` (`apps/fgos/src/wiring/supervision.rs`) must read it from the question's asker record.
- **Identity signing exists**: `fgos_identity::signing::sign`/`verify` over the machine's ed25519 key; pins in
  `packages/identity/rust/src/pins.rs`.

## Outcome

Ownership of an item and of a coordination event knows its machine, has a clear owner, recovers on its own when the
holding machine is gone, and a machine that lost ownership can no longer change main or the shared state (handoff
block "Outcome"). Concretely: the claim ref carries an epoch, the holder's session handle and a machine signature,
through one door; land and the claim verbs refuse `claim-lost` to a machine that no longer holds the epoch on
origin, and keep its branch; item events written under an old epoch are held out of the fold and listed for
review; every machine publishes a presence ref on origin from the existing watcher timer, judged stale by the
observer's own clock; an item can be pinned (hard) or hinted (soft) to a machine through the work-item door; a live
machine's supervisor takes over an unpinned claim whose holder has been stale past T, with `--handoff` and
`identity machine retire` for the deliberate cases; every coordination event has an owner machine and each
machine's supervisor handles and waits only for its own.

## Acceptance criteria

1. [core] The claim ref commit carries `{holder, host, handle, epoch, base, at, nonce}` and a signature by the
   machine key that `fgos_identity::signing::verify` accepts; `ClaimHolder` exposes `epoch` and `handle`; admission,
   the planner claim (`fgos internal claim-planner`), the fast lane and lead-start all go through the `ClaimRef`
   door; the held-refusal text is built in one function; `planner_claim` and every other refusal builder are
   deleted; lead-start reads the claim ref, not `plan.md` frontmatter; the claim is released when the item goes
   `done` or `withdrawn`. Owning tests: `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/head_session.rs`
   (phase 01).
2. [core] `fgos land` of a branch serving a running plan refuses `claim-lost` when origin's claim ref for that plan
   names another machine or a higher epoch than the one this machine recorded; `claim --advance/--release` refuse the
   same way; the branch, its commits and its worktree are untouched and a coordination event names the new holder.
   Owning tests cover S4 (holder went offline, was taken over, comes back) and S11 (split). Owning tests:
   `packages/land/rust/tests/land.rs` or the land wiring's own test module, and `apps/fgos/tests/backlog_door.rs`
   (phase 03).
3. [core] An item event (`backlog set/link`) carries the claim epoch its writer saw; it is written even offline;
   when the record folds an event whose epoch is older than the artifact's current claim epoch and whose writer's
   machine is not the current holder, the fact is not applied and the event is listed as a review entry in
   `fgos backlog show <id>`. Owning test: offline write, takeover, return and fold, in
   `packages/work-item/rust/tests/` (phase 03).
4. [core] Every machine updates `refs/fgos/presence/<machine-id>` on origin from whichever existing timer it runs,
   `mailbox-sync` or `watcher-tick` (no new timer); a machine whose presence ref never existed is `unknown`, never
   `stale`; doctor warns on a machine that holds claims and runs neither timer; a presence is stale when its value has not changed for T measured on the observer's own clock
   since the observer first saw that value. Owning test with the two machines' clocks skewed by hours, in
   `packages/identity/rust/tests/` (phases 02, 05).
5. [core] The supervisor of a live machine takes over an unpinned claim whose holder's presence is stale past T
   (`supervisor.claimTakeoverAfterSec`, default 1800) — never one whose holder is `unknown`, which raises an owner
   event instead — bumping the epoch, recording the reason and raising one
   owner-facing line; `fgos backlog claim <ref> --handoff --to <machine>` hands a claim over deliberately;
   `fgos identity machine retire <id>` makes the retired machine's claims takeable at once. Owning tests in
   `packages/supervision/rust/tests/watcher.rs` and `apps/fgos/tests/backlog_door.rs` (phase 05).
6. [core] Every coordination event carries `ownerMachine` set at raise (the machine of the session or plan the event
   names; a project-once event follows the claim holder); the effective owner of an event whose ref has a claim is
   that claim's current host, so a takeover moves it; `supervisor queue` and `supervisor done` count only this
   machine's events; `successor()` and `question-answered` handling skip a question whose asker is on another
   machine. Owning tests: `packages/supervision/rust/tests/queue.rs`, `tests/wake.rs` (phase 06).
7. [debt-ok] `docs/platform/work-state/spec.md`, `supervision/spec.md`, `questions/spec.md`, `identity/spec.md`,
   `land/spec.md` and `core/skills/_shared/plan-contract.md` match the code (the stale facts named in V6 removed);
   one `changelog.d/` fragment per user-visible behaviour (phase 07).
8. [core] A pin is a hard constraint: `fgos backlog set <row-id|plan:<dir>> --host <machine-id>` and `--no-host`
   set and clear it for a row and a plan; the pin follows the item into its claim; only the pinned machine admits or
   claims it (others hold `held-other-machine:<host>`); when the pinned machine's presence is stale past T nothing
   takes it over and one event is raised for the owner; an unpinned item follows criterion 5. Owning tests in
   `apps/fgos/tests/backlog_door.rs`, `packages/supervision/rust/tests/portfolio.rs` and `tests/watcher.rs`
   (phases 04, 05).
9. [core] A hint is a soft preference: `fgos backlog set <row-id|plan:<dir>> --prefer-host <machine-id>` and
   `--no-prefer-host`; admission and assignment leave a hinted item to its preferred machine while that machine's
   presence is fresh and it has a free lead slot; when it is stale or full, any other machine admits it; a hint
   never refuses anything. Owning tests in `packages/supervision/rust/tests/portfolio.rs` and `tests/wake.rs`
   (phases 04, 05).
10. [core][live-proof: supervisor] On an activated release carrying this plan, on fg-server and fg-server2: cut one
    machine off origin while it holds a running plan, the other takes the claim over after T, and the cut-off machine,
    once back, is refused `claim-lost` on land with its branch intact; recorded in `reports/live-proof.md`.

## Non-goals

- Building fgosd, its connector or its bus, or the fast peer signal (P3(a)); that waits on ds-64l3h22msc and does not
  block this plan (handoff block "Non-goals", "Điểm mở").
- Changing the local holder lock, or pid liveness within one machine (S7 stays as it is).
- A new daemon or a new timer: presence rides the existing `watcher-tick` (D3, handoff "Constraints").
- Deleting a lost-claim machine's work, ever: its branch and commits stay; the new holder decides (D3, P2).
- Fencing `backlog set/link` hard: they stay writable offline; only the fold judges them (D5).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Claim ref carries epoch, handle and machine signature; one held-refusal builder | work-item/backlog-door.v1 | extends `ClaimRef`/`ClaimHolder`; survivor: `refuse_held` in `apps/fgos/src/wiring/backlog_door.rs`; retired: `planner_claim` and the `format!("held-other-machine:…")` copies in `packages/supervision/rust/src/portfolio.rs` and `apps/fgos/src/wiring/head_session/start.rs` |
| Lead-start reads the claim ref | work-item | survivor: `ClaimRef::read_holder`; retired: the frontmatter read in `origin_hold` |
| Land refuses `claim-lost` | land | inside the land wiring's running-plan read; reuses `ClaimRef::read_holder` |
| Item events carry the claim epoch; old-epoch events held out of the fold as review entries | work-item/work-item-events.v1 | optional envelope field; no new event kind |
| Presence record and staleness by observer clock | identity | at: packages/identity/rust/src/presence.rs; pure record and judge, no git |
| Presence ref publish and read on origin (adapter wired by the host) | host-surface | at: apps/fgos/src/wiring/presence.rs; uses: packages/identity/rust/src/presence.rs, packages/git/rust/src/publication.rs; the `GitClaims` pattern |
| Presence ref namespace on origin | git | `refs/fgos/presence/` added to the publication allow-list and fetch refspecs in `packages/git/rust/src/publication.rs` |
| Doctor row: claims held with no presence timer | identity | one warn-only row in `packages/distribution/contracts/doctor-registry.v1.json`, judged by the identity doctor step |
| `identity machine retire <id>` | identity/identity.write.v1 | one more write verb of the identity door |
| Pin and hint facts, `--host`/`--prefer-host` on `backlog set` | work-item/backlog-door.v1 | survivor: plan `host` becomes a fact rendered into the frontmatter; retired: the hand-written frontmatter `host` as the source |
| Takeover after T, `claim --handoff` | supervision | takeover decided in the watcher tick, written through the work-item claim door |
| Takeover threshold `supervisor.claimTakeoverAfterSec` | config | `core/config-standard/supervisor.yaml` + `core/config-schema/supervisor.schema.yaml` |
| `ownerMachine` on coordination events; queue/done/successor filter by machine | supervision | optional field of the `supervision.event-raised` payload (`queue.rs`); the stream contract lists stream types only and does not change; old events without it are owned by the machine of their mirror ref |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 01 | [Claim with epoch, one door](phase-01-claim-epoch-one-door.md) | - | packages/work-item/rust/src/lib.rs, packages/work-item/rust/src/model/artifact.rs, packages/work-item/rust/src/model/event.rs, packages/work-item/rust/src/model/view.rs, packages/work-item/contracts/work-item-events.v1.json, packages/work-item/rust/tests/claim_epoch.rs, packages/work-item/rust/src/model/refusal.rs, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/contracts/work-item-refusals.v1.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/src/wiring/head_session/start.rs, apps/fgos/src/wiring/head_session/vectors.rs, apps/fgos/tests/head_session.rs, apps/fgos/src/wiring/supervision.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/src/fast_lane.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/standing_order_source.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/tests/fast_lane.rs, apps/fgos/tests/supervision_verbs.rs | 1 | draft |
| 02 | [Machine presence and retire](phase-02-presence-and-retire.md) | - | packages/identity/rust/src/presence.rs, packages/identity/rust/src/machine.rs, packages/identity/rust/src/lib.rs, packages/identity/rust/src/provider.rs, packages/identity/rust/tests/presence.rs, packages/identity/contracts/identity.read.v1.json, packages/identity/contracts/identity.write.v1.json, apps/fgos/src/wiring/presence.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/cli_projector.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/rust/src/catalog.rs, packages/git/rust/src/publication.rs, packages/git/rust/tests/publication.rs | 1 | draft |
| 03 | [Two-level fencing](phase-03-fencing.md) | 01 | packages/work-item/rust/src/model/event.rs, packages/work-item/rust/src/model/view.rs, packages/work-item/rust/tests/fold_epoch.rs, packages/work-item/contracts/work-item-events.v1.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/land/refusal.rs, packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs | 2 | draft |
| 04 | [Pin and hint through the work-item door](phase-04-pin-and-hint.md) | 03 | packages/work-item/rust/src/model/item.rs, packages/work-item/rust/src/model/artifact.rs, packages/work-item/rust/src/model/event.rs, packages/work-item/rust/src/model/view.rs, packages/work-item/rust/tests/pin_hint.rs, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/contracts/work-item-events.v1.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_door.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/wake.rs | 3 | draft |
| 05 | [Takeover, handoff and presence on the tick](phase-05-takeover-and-handoff.md) | 02, 04 | apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/backlog_door.rs, packages/work-item/contracts/backlog-door.v1.json, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/presence.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, apps/fgos/src/wiring/mailbox_sync.rs, packages/distribution/contracts/doctor-registry.v1.json, apps/fgos/src/wiring/doctor/identity.rs | 4 | draft |
| 06 | [Owner machine on coordination events](phase-06-event-owner-machine.md) | 05 | packages/supervision/rust/src/queue.rs, packages/supervision/rust/src/supervisor.rs, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/queue.rs, packages/supervision/rust/tests/wake.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs | 5 | draft |
| 07 | [Specs and changelog](phase-07-specs-and-changelog.md) | 06 | docs/platform/work-state/spec.md, docs/platform/supervision/spec.md, docs/platform/identity/spec.md, docs/platform/questions/spec.md, docs/platform/land/spec.md, core/skills/_shared/plan-contract.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, changelog.d/** | 6 | draft |
| 08 | [Integration and closing gate](phase-08-integration.md) | 07 | plans/261221-1051-host-aware-claims/reports/** | 7 | draft |

Phases 01 and 02 run in parallel (disjoint footprints: work-item and its callers vs. identity). The rest is serial,
because `apps/fgos/src/wiring/backlog_door.rs` and the work-item model are one hot file set that phases 01, 03, 04 and
05 each change, and the discussion orders T2 and T4 after T1 and T5 after T4 (§7).

## Validation

2026-12-21, `fgos-coding-validating` in the planner session, first pass **NOT READY - RETURN TO PLANNING**, fixed in
the same session; second pass below. Impact analysis: `fgos dispatch decide --for impact-analysis` answers
`in-process`, not stale, so each phase runs `impact` on every symbol it edits before editing.

| Assumption | Proof required | Evidence | Result |
|---|---|---|---|
| Phase 01 can put the epoch on the claim events | the claim event type is in its footprint | `ArtifactClaimSet` lives in `packages/work-item/rust/src/model/event.rs`; first pass lacked it | fixed: `event.rs`, `view.rs`, `work-item-events.v1.json` added to phase 01 |
| A machine can push `refs/fgos/presence/*` | the git port allows the namespace | `packages/git/rust/src/publication.rs:31-35` lists only events, local-events, branch-events, mail-bodies, claims | fixed: phase 02 adds the namespace and its fetch refspec |
| Every claim-holding machine publishes presence | a timer that every such machine runs | `core/config-standard/watcher.yaml:6` `enabled: false`; project config leaves it off; `mailbox.crossMachine.enabled: true` | fixed: publish from `mailbox-sync` or `watcher-tick`, never-seen is `unknown`, doctor warns (criterion 4) |
| A signed claim cannot be forged for another host | signature bound to the claim's host | `fgos_identity::signing::Signature` carries its own `machine_id` and key, pinned on first sight (`signing.rs` `verify`) | fixed: phase 01 also requires `signature.machine_id == host` |
| The fold can tell an old-epoch writer's machine | writer machine on every event | `Writer.machine` (`model/event.rs`) | pass |
| Successor can filter by asker machine | asker machine readable | `supervisor::Asker` has only `role`, `persona` (`supervisor.rs:216`) | pass with step: phase 06 reads it in `StoreAskers` (`supervision.rs:1896`), in its footprint |
| Lead runs the host steps | permission rows | `packages/session-host/contracts/head-permissions.v1.json:56,61` lead allows `land`, `release check` | pass |
| Scope stays inside the decisions | no feature beyond D1-D5, V20, V21 | first pass added `supervisor queue --all-machines` | fixed: removed (RUL104); refusing to close another machine's event stays, it enforces P5 |

| Presence adapter respects layering | `fgos coding authority check --plan` on its `at:` rows | first try placed the origin adapter under identity (T1) depending on git (T2): `stack/order-downward` | fixed: the adapter is host-surface wiring (`apps/fgos/src/wiring/presence.rs`, entry), the record and judge stay in identity; the check passes |
| New event kinds need registration | where kinds are validated | `queue.rs:149` restricts only `coordination-*` kinds; `event-streams.v1.json` lists stream types, not kinds | fixed: phases 05 and 06 no longer touch the contract or `COORDINATION_KINDS` |
| `backlog set` takes pin/hint on a plan address | the door's flag rule | `backlog-door.v1.json` `set`: on a `plan:` address only `--status`, `--reason`, `--lifts` apply | pass with step: phase 04 widens that rule for `--host`/`--prefer-host` |
| The claim-planner verb's tests move with phase 01 | its test file in the footprint | `apps/fgos/tests/supervision_verbs.rs` tests `claim-planner` | fixed: added to phase 01 |

Verdict after fixes: **READY**. No split children (one plan, phases only); this plan has no claimed work item, so
the item gate (`fgos gate check`) does not apply.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land host-aware-claims/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. The design was settled with the owner in the discussion (D1-D5, V20, V21, criterion marks approved
2026-12-21); no new component (V18), no locked law changed, no new trust boundary: presence and claim refs are refs
on the origin the project already pushes to, signed with the machine key Identity already holds.

### Split
One plan, split by owning component and by the hot file `backlog_door.rs`: identity work runs beside the claim
contract change, then fencing, pin/hint, takeover and event ownership follow one by one, each a single change of its
contract with every caller moved (L10); no staged compatibility releases, because the old claim ref fields stay
readable (the new fields are additive and a missing epoch reads as 0) and the revert path is one revert of the
plan's merge.

## Owner questions

None.

## Risks and rollback

- **Old claim refs on origin.** Refs written before this plan have no epoch, handle or signature. Risk: refused or
  misread after release. Proof point at validating: phase 01 reads a missing epoch as 0 and a missing signature as
  "unsigned, legacy", accepted for read, advance and release; test with a pre-change ref fixture.
- **False takeover** (S2 reboot, S5 lost peer). T defaults to 30 minutes, longer than a reboot; presence is
  origin-based, so a lost peer link never looks stale (D2, D3). A false takeover costs duplicate work only, because
  land is fenced (criterion 2).
- **A machine that runs no timer** would look stale and lose its claims. Presence is published from either existing
  timer, a never-seen presence is `unknown` and is never taken over automatically, and doctor warns (criterion 4).
- **Clock skew** (S9). Staleness is measured on the observer's clock only (criterion 4 test).
- **Presence push cost.** One ref push per machine per watcher tick; if the tick interval is short, the phase 05
  wiring publishes at most once per `max(tick, T/6)`; measured in phase 08's report.
- **Rollback.** Revert the plan's merge commit on main. New refs (`refs/fgos/presence/*`) and new optional fields are
  ignored by the old code; no data migration runs.
