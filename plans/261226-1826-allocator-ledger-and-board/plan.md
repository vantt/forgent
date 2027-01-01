---
contract: plan-v1
title: "One allocator per project gives every phase of every item to a machine, from one ledger and one board"
status: running
blockedBy: []
lead: head:lead-forgent-261226-1826-alloca-7d03b
host: fg-server2-jdp2bv
base: cff11055667bcab462b2d79a478ee8c759667a9f
footprint:
  - plans/261226-1826-allocator-ledger-and-board/**
  - packages/supervision/**
  - packages/workflow/**
  - packages/identity/rust/src/presence.rs
  - packages/identity/rust/tests/presence.rs
  - packages/identity/rust/tests/live.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/git/rust/src/remote.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/tests/publication.rs
  - packages/work-item/rust/src/model/**
  - packages/work-item/rust/tests/**
  - packages/work-item/contracts/**
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/contracts/head-session-refusals.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - packages/component-authority/model/contracts.yaml
  - apps/fgos/Cargo.toml
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/wiring/**
  - apps/fgos/tests/**
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - core/watcher/**
  - core/skills/**
  - domains/coding/workflows/shape.yaml
  - domains/coding/workflows/plan.yaml
  - domains/coding/compiled.json
  - domains/coding/skills/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - test/rust-host/**
  - test/skills/fgos-supervisor-idle-lead.test.mjs
  - docs/platform/**
  - docs/decisions/index.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - Cargo.lock
  - scripts/lib/git-addon-stage.mjs
  - scripts/lib/git-one-door-declarations.v1.json
  - test/distribution/native-addon.test.mjs
  - changelog.d/261226-1826-allocator-ledger-and-board.md
  - packages/identity/rust/src/pins.rs
  - packages/identity/rust/tests/signing.rs
source:
  - plans/discussions/ds-v3czqvjstq-discover-p-6l2wynngvu/DISCUSSION.md
  - p-6l2wynngvu
  - p-cqzv55d2w6
  - p-pfp2bf5vtp
  - p-7mquufufe4
  - p-g7wnbewlde
  - p-tq2ceeukbf
created: 2026-12-26
---

# One allocator per project, one ledger, one board

Mode: high-risk. Flags: claims on origin, a second ref that excludes machines, a stored event shape, a rule that has tests
today (who holds a lead slot), permissions. No smaller lane is honest: a mistake here makes two machines do one phase, or
stops every start. `impact-analysis: full` (GitNexus present on 2026-12-26, index freshness not checked); callers below come
from `git grep` on each symbol, and a phase that moves a symbol asks the tool and cross-checks with grep.

"The discussion" is `plans/discussions/ds-v3czqvjstq-discover-p-6l2wynngvu/DISCUSSION.md`, approved by the owner on 2026-12-26
(`q-knecklra7a`). D1 to D23 are its decisions, §6 its design. Words used here:

- **Entry**: one run of one phase of one item (for execution: of one plan), on one machine. Status `next`, `running`, `paused`,
  `done` or `failed`.
- **Ledger**: the entries, the waits between items, the holds and the allocator's decisions of one project.
- **Seat**: the right to run the allocator, held by one machine at a time.
- **Room**: how many more starts of a kind a machine can take now.

## Outcome

One shared board shows every open item in one order, with its phase, its machine and what it waits for. One allocator per
project writes which item goes to which machine, in every phase. A machine takes only the top of its own list, and still
claims the item on origin before anything starts, so no phase runs on two machines. The owner names a machine once, in plain
words, and can hold or release the system with one sentence.

## Facts found while planning

- **Prior art.** The planner claim (`claim_planner`, `apps/fgos/src/wiring/supervision.rs`), the claim ref (`GitClaims`,
  `backlog_door.rs`), presence (`wiring/presence.rs`), the value order (`owner_lens`), the workflow seam
  (`records_of_item`, `packages/workflow/rust/src/records.rs`) and the keeper's records (`collect_records`) exist and are
  reused. The rule "a waiting plan holds no slot" existed and was removed on 2026-12-02 (`e003b9f21b`, `2220cd616e`) with
  no reason recorded; D12 brings it back for a plan that gave up its room.
- **The one reader and writer of our refs on origin** is `GitClaims::read_doc` and `publish_doc`. Presence already borrows
  them. The seat needs the same two, so they move to one file of their own; nothing is copied.
- **"Released" can be read.** The active release's `manifest.json` carries `sourceRevision`. An item is released on a machine
  when its delivery commit is an ancestor of it. The discussion listed this source as missing.
- **Older releases tolerate the change** (read from code, proven in phases 1, 2, 3 and 7): the event store does not judge a type it
  reads, presence checks its signature over the received bytes, and `validate_workflow` ignores an unknown top-level key. So
  the new workflow key sits at the top level: inside `runner` it would be refused.
- **The pre-land verify does not belong to the heavy steps** (the discussion left this to the planner). 38 recorded runs on fg-server2, 2026-12-19 to
  12-26: 5 overlapping pairs; median 985 s alone, 1,588 s overlapped. Two at once end after about 1,590 s, two in a row after
  about 1,970 s, so a queue would make it slower. The sample is small and the runs differ in size. The alone figure includes four short
  runs, which only hides more of the difference. Heavy steps stay the release gate and the land. Since then main made unit and
  branch verifies share a limited number of build seats (4e50ad2a61, 2026-12-26). So a verify can wait after all, for a seat; its
  ticket says so, its lead keeps the lead slot, and the allocator does not see that wait. The figures above predate it.
- **The limits meet a full house on the first day.** 2026-12-26: 10 approvals wait and about 40 discussions are
  open (limit 3 results), 158 settled discussions wait for a planner (limit 5). Until those fall, one startable item at a time
  gets a new discovery, shaping or plan. All 40 shaper and 23 discover records of the keeper have used up their rounds, so the
  rule must skip them. About 19 plan directories were added per day in the last week, so 158 needs over a week at best.
  The numbers are configuration.
- **Claims on origin today** use the directory form of a discussion's address in all 27 cases held here, always start at epoch 1,
  and are not released when a discussion is settled or paused. Nothing sweeps a machine's own claims.
- **Neighbours.** `ds-ss7bbd5ati` criterion 1 (hold discovery behind 5 settled discussions) is the queue limit of phase 4: its
  planner reuses it and builds none. The order with the Store plan is the section
  "Beside the Store plan".
  `p-2luzfkxkgd` and `p-mqlopr4wm2` own the order inside the gate's queue.

## Beside the Store plan

**Settled, 2026-12-28.** The Store is on main and in the release active on fg-server2. Phases 1 to 7 are on main (`bf61a67b8b`,
point A); 8 to 16 are built on the plan branch. Points B and C became one land (Before releasing). The rest of this section is
kept as the reason for the order of the phases.

`261226-1756-store-fast-front` rebuilds the event store and lands in six points. It changes three things this plan stands on: the lock of
claim refs (its phase 4, point 2), how a ledger is opened and written (its phases 9 to 12, point 3), and supervision's own ledgers
(its phase 13, point 4). Its section "Neighbour" holds the same rules. So this plan does first what that one never touches, and
starts each other part right after the point that settles it:

| Our phases | Start when | Why | Our land point |
|---|---|---|---|
| 1, 3, 4, 6 | now | contracts, workflow and a pure core, in new files; no store call | A |
| 2, 5 | Store point 2 is on main | both rewrite the claim code its phase 4 changes | A |
| 7 | our phase 5 is done | six adapters over doors that stay | B |
| 8 to 11 | Store point 3 is on main | the ledger adapter is written once, on the new door | B |
| 12 to 16 | our phase 11 is done | no store call of their own | C |

- **Point A** already ends double discovery and double shaping, with no allocator yet. Land it before the Store lead begins its phase 10,
  which moves every caller in `apps/fgos` and first merges what is on main.
- **Point B** turns the allocator on together with the board, so whoever sees starts held also sees why.
- **Point C** adds pins in words, holds, policy trials and the documents.
- Store points 4 to 6 are not waited for. After point 5 a decision reaches another machine in seconds; before it, with the git sync.
- **How the lead knows:** `git cat-file -e origin/main:packages/store/rust/open/Cargo.toml` for point 3; the table of ref families in
  `packages/git` for point 2. `blockedBy` is not used: it would wait for the whole Store plan. The lead asks the supervisor once for a
  mail at each point, and meanwhile runs the phases that may start.
- **If the Store plan stops or is withdrawn:** phase 2 goes ahead on the present lock, and phase 8 writes its adapter on the present
  interface. That is one file behind one port, and the ledger then travels and stays as other project events do today.

## Approach

**Chosen.** A pure core in `packages/supervision/rust/src/allocator/`: one snapshot in, decisions out. Seven ports in its own
words, one adapter each in `apps/fgos/src/wiring/allocator/`. The ledger is a fold of `supervision.ledger-*` events in a
ledger of its own, `project:allocation`, a window ledger: git keeps its events of the last 7 days at least, then only the state (owner, 2026-12-28, evening; `../261228-2010-store-window-ledger/design.md`, Owner answers). The keeper's run gains one step: refresh the seat, and if this machine holds it, run the core and
append what changed. Then admission and the keeper start only what this machine's list names. Honours D3, D9, D13 to D23.

Who writes what:

| Fact | Writer | Valid while |
|---|---|---|
| `next`, move, pause, resume | the machine in the seat | the seat's epoch is current |
| `running`, `paused`, `done`, `failed` | the machine that holds the claim | `running` and `paused`: the claim, by its own id, is the present one; ended ones stay |
| a wait, and its end | the session that waits; the end by any machine that sees the condition met | its waiting item has an open entry |
| a hold, and its release | the owner's sentence through Miu, or the verb | until its end time or release |

**Rejected.** Every machine computing the same list (D14 replaced it). A coordinator service (the seat needs none). The seat in
the ledger: the ledger reaches another machine late, so two could each believe they hold it (D22). Claims inside the ledger
(D13). A flag to switch the allocator on: two start paths would live side by side (L10).

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| Two holders of the seat | high | phases 2 and 8: two clones, one bare origin, racing; a live holder whose allocator fails is replaced |
| Every start stops because the list is empty or stale | high | phases 4 and 9: the real figures of 2026-12-26 replayed; seat holder silent, store behind, origin gone; each names its reason on the board |
| Discovery claimed twice after the first ended | high | phase 5: read origin's trunk after the claim is won |
| A process dies and leaves a claim nobody sweeps | high | phase 5: killed after the push, after the record, after the land |
| A paused lead never comes back, or too early | high | phase 10: restart between pause and resume; a wait that ends before the sleep |
| Slot count wrong after a pause | medium | phase 10: the owning `lead_load` tests, changed with the rule |
| A policy breaks a pin or a hold | medium | phase 4: a hostile policy in the test |
| Mixed releases during the rollout | high | the claim keeps its address form (phase 2, both orders); an older release claims neither discovery nor shaping, so neither is assigned until every fresh machine is new (phase 9) |

If a machine dies between the claim and its `running` entry, the claim stands without an entry; its own machine's next keeper
run adopts or releases it, and another machine takes it over once that machine is stale. If it dies between a decision and its effect, the next run reads real state and decides again.

## Acceptance criteria

Numbered as in the discussion, whose wording governs; here each has its proof. "Core tests" are
`cargo test -p fgos-supervision`; "host tests" are `cargo test -p fgos` with the named file.

1. [core] AC1: a discovery start of a row another machine discovers is refused naming it, before a worker, and costs no round. Host tests, `allocator_two_machines.rs`.
2. [core] AC2: a discovery that wins the claim starts nothing when origin's trunk already holds an open, paused or settled discussion for the row. Same file, local trunk behind.
3. [core] AC3: a shaper start on a second machine is refused before a session or worktree; the claim ends when the discussion is settled or paused. Same file.
4. [core] AC4: a pin binds every phase; a hint binds while its machine is fresh with room for that phase; an item a machine cannot take uses no slot and the next is tried in the same run. Core tests, `allocator.rs` and `pull_order.rs`.
5. [core] AC5: a stale machine's unpinned discovery or shaper claim is taken over, a pinned one raised; an ended discovery leaves no claim. Core tests, `watcher.rs`.
6. [core] AC6: one test with two machines and one origin proves criteria 1 to 3; the owning pull and sweep tests are extended for 4 and 5.
7. [core] AC7: the Placement section of `docs/platform/supervision/spec.md` states the one rule for all phases, and the passages it replaces are gone. Read by the phase 15 review.
8. [core][live-proof: supervisor] AC8: in the 24 hours after both machines run the release, no row gets two discovery discussions (before: 26 of 146). Counted from `plans/discussions/*/DISCUSSION.md` on origin.
9. [core] AC9: the pin and hint flags take a short name or an id; an unknown name is refused with the known machines and nothing is written. Host tests, `backlog_door.rs`.
10. [core] AC10: a pin on the row governs its discussion, plan and every later phase; a phase running elsewhere ends there and the answer says so. Host tests, `backlog_door.rs`; core tests, `allocator.rs`.
11. [core] AC11: the answer to a pin, and `backlog show`, say which machine is next, its room or silence, how many items are ahead, and how to undo. Host tests, `backlog_door.rs`.
12. [core] AC12: an item waiting for a silent pinned machine raises one owner notice with the unpin command, claimed or not; a full machine raises none. Core tests, `allocator.rs`.
13. [core] AC13: admission and the preparation pull start only their own machine's list, top first; their own filters and orders are deleted; the same facts give the same assignment on either machine. Core tests, `wake.rs`, `allocator.rs`; the deleted names are absent by `git grep`.
14. [core] AC14: `fgos supervisor board` prints order, phase, machine with its rule, wait, room and its age; `--json` follows `board.v1.json` and with 700 items one answer stays under 60,000 bytes. Host tests, `allocator_board.rs`.
15. [core] AC15: an item added by any caller appears on the board and gets a machine with no caller step. Host tests, `allocator_board.rs`.
16. [core] AC16: the board shows who waits for whom and on what; a wait opens and closes in the ledger only; an unstarted item others wait for goes ahead of every other unstarted one, or the board and one notice say what it lacks. Core tests, `allocator_waits.rs`; host tests, `allocator_board.rs`.
17. [core] AC17: out of room, a waiting running item gives its room to the one it waits for; two items at the release gate or a land go one after the other, the later giving up its lead slot (see Beyond the rule); nothing that waits for nothing is stopped, no started heavy step is cut, and with room left nothing is given up. Core tests, `allocator_waits.rs`; host tests, `supervision_verbs.rs`.
18. [core] AC18: when the wait ends the item heads the list of the machine that holds its branch; a cycle is raised once with its items. Core tests, `allocator_waits.rs`.
19. [core] AC19: `fgos supervisor plans` is the board filtered to execution and names why a plan is held; no second collector is written. Host tests, `supervision_verbs.rs`.
20. [core] AC20: `fgos-work-item` does not depend on `fgos-supervision`; with an empty ledger every work-item verb answers as before; a row under an old claim epoch is neither shown nor acted on. `test/architecture.test.mjs` rule of the model, `backlog_door.rs`, `ledger.rs`.
21. [core] AC21: of two machines, one holds the seat and the other writes no assignment; an assignment of an older seat epoch is ignored. Host tests, `allocator_two_machines.rs`; core tests, `ledger.rs`.
22. [core] AC22: when the seat's machine is silent the others go on with their lists and one takes the seat after `supervisor.claimTakeoverAfterSec`. Host tests, `allocator_two_machines.rs`.
23. [core] AC23: a free slot is filled from `owner_lens` order; a `next` item may move, a `running` or `paused` one keeps its machine; no second ranking exists. Core tests, `allocator.rs`.
24. [core] AC24: the person's capacity counts every project listed with `fgosd` on the allocator's machine, read-only, and the board names them; an item keeps its place while it waits for the person; a free place goes to the project with the fewest, then the longest wait. Core tests, `allocator_limits.rs`; host tests, `allocator_projects.rs`.
25. [core] AC25: a phase whose result goes to a person is held while that queue is full, except the first item of the order; a hold uses no round and asks nothing. Core tests, `allocator_limits.rs`.
26. [core] AC26: two projects on the same machines keep apart: own allocator, seat, order, board, no write into the other. Host tests, `allocator_projects.rs`.
27. [core] AC27: five flat statuses; `failed` carries its reason; ended entries take no slot and leave the view after 24 hours by default, never while an item waits on theirs; a wait on a failed item is raised once. Core tests, `ledger.rs`.
28. [core] AC28: limits belong to the resource: person 3 at work and 3 results waiting, 5 in front of a machine phase, as config defaults; existing keys stay; nearer the end first at equal value; the board names the limit that holds. Core tests, `allocator_limits.rs`.
29. [core] AC29: no phase name of any domain in the allocator, ledger or board; a test domain with a different chain runs with no code change. Core tests, `allocator.rs`, over the sample domain of `packages/workflow/rust/tests/fixtures/domains/`; a test greps the three modules for the coding workflow ids.
30. [core] AC30: one verb holds and one releases, by scope, level and optional end, in this project or every project of the machine; held work does not start, claims stay, starts by a person still start, an endless hold is recalled daily. Core tests, `allocator_holds.rs`; host tests, `allocator_holds.rs`.
31. [core] AC31: the existing skills teach it and no skill is added; a session that read none still cannot start held work. Host tests, `allocator_holds.rs`, plus the phase 15 review.
32. [core] AC32: the core is a pure function behind seven ports, one adapter each, tested on snapshots alone. A test in `allocator.rs` fails on `std::fs`, `std::process`, `std::time`, `fgos_git` `fgos_event_store`, `fgos_store` or `fgos_store_*` in the core.
33. [core] AC33: which item and which machine are two policies chosen by a config key; a hostile policy cannot pass a claim, pin, hold, approval, limit or condition. Core tests, `allocator_policy.rs`.
34. [core] AC34: a policy runs on recorded snapshots and in shadow with no effect; each decision names policy, version and snapshot; a policy that fails leaves the default in charge and raises one notice. Core tests, `allocator_policy.rs`; host tests, `allocator_shadow.rs`.
35. [core] `p-7mquufufe4`: both address forms of a discussion resolve to one item for status reads, the wake view and claims, and the latest status wins. Host tests, `backlog_door.rs`; core tests, `portfolio.rs`.
36. [core] `p-g7wnbewlde` (owner, 2027-01-01): a claim the keeper takes for a shaper or planner whose start then fails is given back, unless a session of it lives or may still be starting; starts that always fail never leave more claims than the cap. Host tests, `supervision_verbs.rs`.
37. [core] `p-tq2ceeukbf` (owner, 2027-01-01): a running plan whose unfinished phases are all parked takes no place in the planner cap, for the keeper and the allocator alike; it still counts for `supervisor.maxLeads`. Core tests, `allocator_limits.rs` and `wake.rs`; the rule is in the supervision spec.

## Non-goals

- Several clones of one project on one machine (U9); remembering which machine did the earlier phase (D4); placement settings
  per machine or goal (D1).
- The gateway route for outside work; telling a machine at once over the bridge.
- What a released running plan does next (`p-7lyi4alivn`); the `host-change-refused` guard (`p-fexngskgm4`).
- Declaring phases for marketing and council: each domain does its own. Closing obsolete rows (`ds-ss7bbd5ati`).
- The order inside the gate's queue; the event store's own redesign.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The allocator's core, ledger fold, waits, limits, holds, policies, board view | `supervision` | at: packages/supervision/rust/src/allocator/mod.rs |
| The ledger's fold and entry rules | `supervision` | at: packages/supervision/rust/src/ledger.rs |
| Ledger event types | `supervision/event-streams.v1` | rows added |
| The ledger's payload shape | `declare: contract allocation-ledger` | read by the board, the gateway later and other machines |
| The board's shape | `declare: contract board` | served as it is by a gateway |
| The recorded snapshot | `declare: contract allocation-snapshot` | read back by a replay |
| One reader and writer of our refs on origin | `work-item/backlog-door.v1` | host wiring; survivor: apps/fgos/src/wiring/origin_ref.rs; retired: the private copies inside `GitClaims` |
| Room per kind in the presence record | `identity` | the lead number stays for older readers |
| When a workflow needs a person | `workflow` | a top-level key of the definition |
| Verbs `supervisor board`, `wait`, `hold`, `release-hold`, `replay` | `supervision` | rows in `session-host/head-permissions.v1` |
| `fgos supervisor plans` as a view | `supervision` | survivor: board; retired: the separate row builder in packages/supervision/rust/src/supervisor.rs |

## Phases

| id | title | depends-on | footprint | status |
| --- | --- | --- | --- | --- |
| 1 | [Contracts, ledger fold and ports](phase-01-contracts-and-ledger.md) | - | packages/supervision/contracts/**, packages/supervision/rust/src/lib.rs, packages/supervision/rust/src/ledger.rs, packages/supervision/rust/src/allocator/**, packages/supervision/rust/tests/all.rs, packages/supervision/rust/tests/ledger.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/contracts/fixtures/repo-differences.v1.json, packages/component-authority/model/contracts.yaml | done |
| 2 | [One door for refs on origin, the seat, one discussion address](phase-02-origin-ref-and-seat.md) | - | apps/fgos/src/wiring/origin_ref.rs, apps/fgos/src/wiring/allocator_seat.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/presence.rs, packages/git/rust/src/remote.rs, packages/git/rust/src/publication.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/tests/portfolio.rs, apps/fgos/tests/backlog_door.rs, packages/git/rust/tests/publication.rs, packages/work-item/rust/src/model/**, packages/work-item/rust/tests/**, packages/work-item/contracts/**, packages/holder-lock/contracts/lock-registry.v1.json | done |
| 3 | [A phase says when it needs a person](phase-03-phase-read.md) | - | packages/workflow/**, domains/coding/workflows/shape.yaml, domains/coding/workflows/plan.yaml, domains/coding/compiled.json, core/skills/fgos-workflow/references/definition-syntax.md | done |
| 4 | [The core: assign, limits, holds, policies](phase-04-core.md) | 1 | packages/supervision/rust/src/allocator/**, packages/supervision/rust/tests/all.rs, packages/supervision/rust/tests/allocator.rs, packages/supervision/rust/tests/allocator_limits.rs, packages/supervision/rust/tests/allocator_holds.rs, packages/supervision/rust/tests/allocator_policy.rs | done |
| 5 | [Discovery and shaping claim on origin](phase-05-start-claims.md) | 2 | apps/fgos/src/main.rs, apps/fgos/Cargo.toml, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/head_claim.rs, apps/fgos/src/wiring/item_discovery.rs, apps/fgos/src/wiring/head_session/**, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/supervision.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/keeper.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/keeper.rs, packages/supervision/rust/tests/wake.rs, packages/supervision/rust/tests/watcher.rs, packages/session-host/contracts/head-session-refusals.v1.json, apps/fgos/tests/allocator_two_machines.rs, apps/fgos/tests/supervision_verbs.rs, apps/fgos/tests/head_session.rs | done |
| 6 | [Waits, giving up room, cycles](phase-06-waits.md) | 4 | packages/supervision/rust/src/allocator/**, packages/supervision/rust/tests/all.rs, packages/supervision/rust/tests/allocator_waits.rs | done |
| 7 | [The adapters that need no store](phase-07-adapters.md) | 1, 3, 5 | apps/fgos/src/wiring/allocator/**, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/presence.rs, packages/identity/rust/src/presence.rs, packages/identity/rust/tests/presence.rs, packages/identity/rust/tests/live.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, apps/fgos/Cargo.toml, apps/fgos/tests/allocator_projects.rs, apps/fgos/tests/allocator_two_machines.rs | done |
| 8 | [The allocator runs, and running work is on the ledger](phase-08-run-and-entries.md) | 6, 7 | packages/supervision/rust/**, apps/fgos/src/wiring/**, apps/fgos/tests/**, packages/supervision/contracts/event-streams.v1.json | done |
| 9 | [Machines start only their own list](phase-09-switch.md) | 8 | packages/supervision/rust/**, apps/fgos/src/wiring/**, apps/fgos/tests/**, core/watcher/** | done |
| 10 | [Pause, resume and the wait verb](phase-10-pause-and-resume.md) | 9 | packages/supervision/rust/**, apps/fgos/src/**, apps/fgos/tests/**, packages/run-supervisor/contracts/head-request-refusals.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, test/rust-host/** | done |
| 11 | [The board and the plans view](phase-11-board.md) | 10 | packages/supervision/**, apps/fgos/Cargo.toml, apps/fgos/src/**, apps/fgos/tests/**, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, test/rust-host/** | done |
| 12 | [Pins in plain words](phase-12-pins-in-words.md) | 11 | packages/supervision/**, packages/identity/rust/src/presence.rs, packages/identity/rust/tests/presence.rs, packages/identity/rust/tests/live.rs, packages/work-item/contracts/**, apps/fgos/src/**, apps/fgos/tests/**, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, test/rust-host/** | done |
| 13 | [Hold and release](phase-13-hold-and-release.md) | 12 | packages/supervision/**, apps/fgos/Cargo.toml, apps/fgos/src/**, apps/fgos/tests/**, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, test/rust-host/** | done |
| 14 | [Trying a policy: replay and shadow](phase-14-replay-and-shadow.md) | 13 | packages/supervision/**, apps/fgos/Cargo.toml, apps/fgos/src/**, apps/fgos/tests/**, packages/distribution/contracts/doctor-registry.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, test/rust-host/** | done |
| 15 | [Specs, skills and changelog](phase-15-specs-and-skills.md) | 14 | docs/platform/**, docs/decisions/index.md, core/skills/**, domains/coding/skills/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, test/skills/fgos-supervisor-idle-lead.test.mjs, changelog.d/261226-1826-allocator-ledger-and-board.md | done |
| 16 | [Integration](phase-16-integration.md) | 15 | plans/261226-1826-allocator-ledger-and-board/**, packages/supervision/**, apps/fgos/src/wiring/**, apps/fgos/tests/**, docs/platform/supervision/spec.md, `packages/identity/rust/src/pins.rs`, `packages/identity/rust/tests/signing.rs` | running |
| 17 | [Rehearse, land, close](phase-17-rehearse-and-land.md) | 16 | plans/261226-1826-allocator-ledger-and-board/** | running |

Each phase names one capability in its file. Phases 8 to 14 are serial on purpose: they share the keeper's wiring and the
verb contracts.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| stage 0, and again before the land: pre-land verify of the plan branch merged with main | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| ask the owner to open the session of the next stage, and park on that question | fgos questions ask --input <file> --ref plan:261226-1826-allocator-ledger-and-board | lead |
| stage 1, on two copies in scratch: the old path beside the allocator, and the way back tried | fgos keeper run --json | owner |
| stage 2, on two hosts with a scratch origin: the seat, the takeover, both boards | fgos supervisor board --json | owner |
| before stage 3: a planner for each of two tiny backlog rows, so two small plans can be approved for the stage | fgos session start planner --name <row> | supervisor |
| before stage 3: both tiny plans pinned to the machine under test | fgos backlog set plan:<dir> --host <machine-id> | supervisor |
| stage 3, only if `q-yfevwdafb2` allows it: one lead slot more, put back after | fgos config set supervisor.maxLeads <n> --reason <text> | owner |
| stage 3: releases switched off for its length, put back after | fgos config set release.apply null --reason <text> | owner |
| stage 3, before and after: land those changes at once, so the main checkout stays clean | fgos land --paths .fgos/config.yaml --message <text> | supervisor |
| stage 3, on one real machine: the branch release is activated, watched and taken back if it fails | fgos supervisor board --json | owner |
| the one land, after stages 0 to 3 pass | fgos land allocator-ledger-and-board/plan | lead |

`owner` means one ordinary agent session that the owner opens in a terminal, outside a head's cage. Stages 1 to 3 build and
activate a release (`cargo build`, `fgctl`, `bwrap`); no head may do that, and no `fgos` door does it for a branch. The argv in
those rows is the reading that decides the stage; the full commands are in `release-rehearsal.md`. `release` is a protected key, so
no head can change it either.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New grants in the head permission table: a head may write a wait for its own item (`supervisor wait`); the secretary may write a hold and a release (`supervisor hold`, `release-hold`); every head may read the board | q-dkut2zvzed |
| The allocator reads, never writes, the questions and ledgers of the other projects listed with `fgosd` on its machine | q-dkut2zvzed |
| A decision's snapshot stays on the allocating machine, 50 MB at most, oldest out first, so an old decision can no longer be made again after that | q-dkut2zvzed |
| `supervisor hold --every-project` writes a hold, and its release, into the other projects on the machine, on the owner's order through the secretary | q-dkut2zvzed |
| The standing order no longer starts a planner by itself: its steps take their place in the value order. The cap of two planners and leads per machine stays | q-dkut2zvzed |
| Criterion 17, narrower: the pre-land verify gets no queue, because two at once finish sooner than two in a row; an item queued at the release gate or a land gives up its lead slot but keeps its session | q-dkut2zvzed |
| Criterion 30, narrower: a `pause` lets a running discovery finish, since it is one short run with no session to stop | q-dkut2zvzed |
| While one machine still runs the older release, the new one starts no discovery and no shaping | q-dkut2zvzed |
| The ledger is a window ledger from its first event: git holds a recent window of 7 days, ended ids older than the window are forgotten, and the allocator lands only after the store has the class (on main since 16c8697cf9). This replaces the whole-history form approved in `q-qbz6gixpgl`: the owner chose it later the same day, recorded in `../261228-2010-store-window-ledger/design.md`, "Owner answers", decisions 1, 3, 4 and 5. The class is set at birth, so a land as `git, forever` could never be undone | q-qbz6gixpgl, then the owner's answers in that design, 2026-12-28 |
| If the Store plan stops, this plan goes on over the present store with no new question | q-dkut2zvzed |
| Stages 1 to 3 of the rehearsal run in a session the owner opens outside a head's cage; stage 3 activates a release built from the plan branch on one real machine before the land, restarts the idle heads of that machine, and switches releases off meanwhile | q-qbz6gixpgl |

### Split

One plan branch. Point A is on main; everything else lands once, after stages 0 to 3 (owner, 2026-12-27), because a start path
switched on before it was seen working would stop every machine if wrong. No shim: at each land one start path exists. The way
back is a revert of that land and the previous release; older releases ignore the seat ref and the new events.

## Before releasing

[release-rehearsal.md](release-rehearsal.md) stages the test of real coordination: branch proofs, the old path beside the
allocator on a copy, two hosts with stubs, one machine with a tiny plan, both machines; with the way to stop and go back. The
owner chose on 2026-12-27: the Store is released first, and the allocator stays on its branch, synced with main, until stages 0
to 3 have passed. Stage 4 begins with the land. The limits of stages 3 and 4 are with the owner as `q-yfevwdafb2`; without a yes,
stage 3 waits for a free lead slot. The model tier stays as configured.

**2026-12-29:** phase 16 has a second round, the ledger as a window ledger (its file). Stage 0 runs again after it, and stage 1 is asked
again with the new commit; `q-4o66uldbsi` named an older build and was withdrawn.

What is left is phase 16 (code and proof) and phase 17 (rehearsal, land, close). Two things in it came from main after the branch was built:

- Main now mails an idle lead with unfinished phases to go on (82b0c70d7e). A lead the allocator told to pause, or one on an open
  wait, is idle on purpose, and that mail would undo the pause.
- Both sides added one doctor row, so the merged count is 128 where git keeps 127.

## Owner questions

- `q-dkut2zvzed`: approval of this plan and of every item under Beyond the rule, answered `Approve` by the owner on 2026-12-26. Run
  frame: dispatches=40, mutatingDispatches=24, rigorFloor=high.
- `q-qbz6gixpgl`: approval of what is left (phases 16 and 17), of the rehearsal outside a head's cage, and of the ledger staying on
  git, answered `Approve` by the owner on 2026-12-28. Same run frame: dispatches=40, mutatingDispatches=24, rigorFloor=high.
- `q-yfevwdafb2`, asked by the lead on 2026-12-28: one more lead slot during stage 3 and one discovery during stage 4.

## Reality check

Reader: two fresh agents that did not write the plan, on 2026-12-26, for the first draft (14 phases); two others on 2026-12-28 for
what is left: one checked the amendment against main and the branch, one tried to break it. Nobody has read the corrections made
from their findings.
Worst case: on the data of 2026-12-26 about 50 results stand before the owner (limit 3) and 158 settled discussions before planning
(limit 5), so one item at a time gets new discovery, shaping or planning until the owner answers and over 150 plans are
written. With origin gone, no new phase starts.
For what is left: stage 3 goes wrong on a real machine and is taken back, which restarts that machine's idle heads twice.
Not checked: anything on fg-server; two real machines; which item is first in the value order today (the answer is too large for
a head); how long one allocator run takes on the host; whether old releases accept the changed claim event. No build or test was run.
On 2026-12-28 also not checked: anything on fg-server, a real merge (a hook refused it), going back with `fgctl upgrade --from` on a
converted store (stage 1 tries it), and the scratch recipes.

| finding | disposition |
|---|---|
| Claims under the short discussion address would let an old and a new release plan one discussion | accepted: the ref keeps the directory form; both orders tested (phase 2) |
| Only the first item passes the limits, and it may be running, held, out of rounds or pinned to a silent machine: nothing starts | accepted: the first item that could start now; rounds are a filter; waited-for items pass too (phase 4) |
| A claim's epoch restarts at 1, so an old entry reads as current; the seat has the same fault | accepted: a claim id; the seat starts above the ledger's highest epoch and its ref is never deleted (phases 1, 2) |
| The fold drops ended entries once their claim is released | accepted: the rule covers `running` and `paused` only (phase 1) |
| A live holder whose allocator fails keeps the seat | accepted: the seat carries the last run that succeeded (phases 2, 8) |
| A killed discovery leaves a claim nobody sweeps, or a ref no record names | accepted: adoption, release of own dead claims, sweep of origin's refs, kill tests (phase 5) |
| A refused detached start cannot give its round back | accepted: the keeper claims before it records the start (phase 5) |
| Releasing on `settled` or `paused` would do nothing, and could end a planner's claim; planner claims are never given up | accepted: `backlog_host.rs` added, shaper claims only, planner claims end with the plan (phase 5) |
| An inherited pin is unseen by claim, take-over and sweep | accepted: one pin-in-force function (phase 5) |
| The existing sleep never reaches a lead and wakes it too early | accepted: phase 10 rewritten |
| Queued behind the release gate, a head cannot sleep; the pre-land verify is left out of the heavy steps | accepted: it gives up its lead slot only; both named in Beyond the rule |
| Deleting `PLAN_CAP` undoes an owner order | accepted: the cap stays, number and count unchanged (phases 4, 9) |
| Work running at activation has no entry | accepted: each keeper run adopts its claims (phase 8) |
| `released` is judged on the wrong machine and never true in other projects | accepted: judged where the waiting item is, refused where it cannot be measured (phase 7) |
| A hold stops restarts and the secretary, and lets any agent's hand start pass | accepted: new entries only; a person or the owner's order passes (phase 13) |
| Projects can yield the person's place to a dead one | accepted: a request that expires (phase 4) |
| `hold --every-project` and pausing a discovery were not declared | accepted: Beyond the rule |
| Fast-lane order, jump reports, case activities and `supervisor plans` between phases were not covered | accepted: phases 4, 8, 9 |
| Phase 8's pass conditions could not be met; the 5 s target had no basis | accepted: reworded; 15 s after measuring (phases 7, 9) |
| Phases 7, 8 and 10 were too big | accepted: split; 16 phases |
| Footprint gaps | accepted: added, except `core/config-standard/runner.yaml`: a worker has no need of the board |
| Seat reads could wait 10 s in the keeper run | accepted: 500 ms, a busy lock skips the run (phase 2) |
| Rows `p-kfum2f3mo3`, `p-ygiuqi3y2e`, `p-3zmm5jihmg` are related | deferred: they stay rows of their own; the lead reads them at the plan check before delivery |
| 2026-12-28: `fgctl repair` refuses a converted store, so stage 3 had no way back | accepted: back with `fgctl upgrade --from <recorded release>`, tried in stage 1; the release recipe has the same fault, row `p-7exrmgg4yg` |
| A lead mailed once stays silent after its wait ends; a wait on a failed item or in a circle silences it for good | accepted: phase 16, steps 2 and 3 |
| Paused planners and shapers are rotated; an unreadable ledger wakes a paused lead | accepted: phase 16, step 2 |
| A requested release replaces the build under test | accepted: `release.apply` is null during stage 3 |
| Activation restarts idle heads, against "running work untouched" | accepted: heads listed first, pass condition reworded, in Beyond the rule |
| Nobody creates the two tiny plans | accepted: Host steps; the second runs after the first ends |
| The scratch box sees host processes; stage 2's key opens the account | accepted: own process space, a key for one repository |
| Stage 1 leaves out what makes a copy's store answer | accepted: named in stage 1; a hook that refuses it stops the stage |
| Phase 16 waits for the owner while holding a slot | accepted: phase 17, parked between stages |
| Five files of the branch and `packages/supervision/**` were outside the footprint | accepted: added |
| Criterion 7 is proven by review; tests return early in a cage; doctor reports drift in stage 3 | accepted: phase 16 and stage 3 say so |
| "Owner 2026-12-28", the ledger stays on git, has no question id | accepted: confirmed in the approval question; replaced the same evening, see Beyond the rule |
| 2026-12-29, lead: `kept.rs` says the allocation fold is mergeable, but its `merge` knows no allocation key, so another clone's rows would be dropped as soon as a snapshot is merged | accepted: phase 16, round 2 |
| 2026-12-29, plan check unit-run-1798482612808-756012a0: forgetting by a time horizon is not associative and loses a hold written while away; the `entries.rs` id repeats; store spec and changelog were not in the phase's files | accepted: phase 16, round 2 rewritten; a forgotten record is known by its event number. The plan stayed `running`, since only the text the lead added that day was wrong and nothing was built from it |
| 2026-12-29, plan check unit-run-1798482976881-3f2dc857: with event numbers an open record can still outlive its forgotten end | accepted: phase 16, round 2 rewritten; no record absorbs another any more, and forgetting is an event |
| 2026-12-29, plan check unit-run-1798501705680-d16dd137: letting entries go by age stops the allocator after one fast clock, loses a pause and depends on order | accepted: the rule is dropped. Forgetting is an event the seat writes, naming the records; checked with a model before the plan check |
| 2026-12-29, plan check unit-run-1798503699980-8ecd7000: a copied disk gives two events one number, so a forgetting by number removes the wrong record; reopening a done plan could lose its claim | accepted: events name themselves by line and count, the model has copied disks; only a claim older than the closing status is given back |
| 2026-12-29, the owner asked whether closing work always ends its claim: two ways leave one behind, and 34 old ones stand on origin | accepted: phase 16, round 2, step 8; the keeper gives back every claim of closed work |
| 2026-12-31, lead: each claim checked on origin writes and flushes the machine's pinned key again, although it is pinned; 50 flushes in one allocator step, which on a busy disk took 13.8 s of the 15 s. `packages/identity/rust/src/pins.rs` was outside the footprint | accepted: the owner chose in the lead's chat on 2026-12-31 to fix it in this plan; only that file and its test `tests/signing.rs` were added |

## Risks and rollback

- **Work seems to stop on the first day.** Expected, from the queue limits above. The board names the limit; raising a number in
  `supervisor.limits` acts on the next run.
- **Origin unreachable.** No new phase starts and nothing uses a round; running work goes on. Today it would run and might double.
- **The list is up to a few minutes old.** Each machine lists slightly more than it has room for, and checks its own room again.
- **The branch waits while main moves.** Each merge can bring a rule that acts on heads and does not know a pause, as the idle-lead
  mail did. After each merge the lead reads what main changed in the keeper's tending rules (`tend_on_keep`) before it verifies.
- **The ledger forgets.** Three rules by which each clone judged age for itself were refuted. Now the seat writes down what is
  forgotten, record by record, and nothing open ever is. Phase 16, round 2, proves it.
- **Rollback, in this order.** Release every hold and resume every paused plan (the older release knows neither), revert the merge
  commit, activate the previous release on each machine with `fgctl upgrade --from <its path>` (`fgctl repair` refuses a converted store). The seat ref and the `supervision.ledger-*` events stay and nothing
  reads them; claims keep their form.
