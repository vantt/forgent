---
contract: plan-v1
title: "The keeper opens the discovery case of a committed item, and one limit bounds how much is prepared ahead"
status: draft
blockedBy:
  - 261222-1138-value-facts-intake-discover
footprint:
  - plans/261222-1720-keeper-opens-the-discover-case/**
  - domains/coding/workflows/discover.yaml
  - domains/coding/compiled.json
  - packages/workflow/rust/src/records.rs
  - packages/workflow/rust/tests/projection.rs
  - packages/workflow/rust/tests/definition.rs
  - docs/platform/workflow/spec.md
  - apps/fgos/src/wiring/workflow_start.rs
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/src/wiring/item_discovery.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/main.rs
  - apps/fgos/tests/workflow_verbs.rs
  - packages/host-runtime/contracts/command-manifest.json
  - domains/coding/task-specs/judge-ambiguity.md
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - docs/platform/supervision/spec.md
  - changelog.d/261222-1720-keeper-opens-the-discover-case.md
  - packages/git/contracts/mutation-census.v1.json
source:
  - p-6iycmpub6m
base: 4b3dfac8d2650fbeda861e41c113db6fda81ac04
created: 2026-12-22
---

# The keeper opens the discovery case of a committed item

Mode: standard. Bound row `p-6iycmpub6m`.

## Outcome

A committed item with no plan and no discussion gets its discovery started by the keeper, in pull order, with no event
and no person. Discovery leaves a short discussion, so the item moves to its next hop: `settled` goes to a planner,
`open` goes to a shaper. At most `supervisor.discoverAhead` items (default 3) are prepared ahead at one time.

## Current state (read 2026-12-22 at `4b3dfac8d2`)

- `records_of_item` (`packages/workflow/rust/src/records.rs`) gives a workflow with runner kind `case` only
  `hold: case-runner:<id>`. The project has 298 such records, all `coding/discover`.
- The keeper can already start a capability need as a detached host run (`capability_run_args` and `start_run`,
  `apps/fgos/src/wiring/supervision.rs`), but only for a case that exists: `fgos run --case <item> --activity <step>`.
- `fgos workflow start coding/discover` opens a conductor case, which has no process: something must run its activity.
- `discover.yaml` declares `discussion:settled` or `discussion:open` as output, and no code or skill writes it. Without
  that file an item would stay at `item:init` and be discovered again.
- The judge runs confined and read-only. It returns its verdict; whoever dispatched it writes the facts (decision D10 of
  plan `261222-1138`).
- A lead or planner start is capped (`lead-cap`, `at-cap`); a capability start is limited only by free worker lanes.

Prior art: `ds-mjoeii6rtx` DB4 fixed discover as a case with no owner in it, whose output is a discussion. `ac9c471ae5`
replaced a false `needs-missing` with the present hold. The Work-driven discovery pools were retired with the old
runner; nothing took over their start.

## Decisions

1. **The keeper opens the case, through the host.** The record becomes `needs: {kind: capability, ref:
   coding:discover, maxRounds: 2}`, and the start is `fgos workflow start coding/discover --item <id>`. Rejected:
   a shaper head as conductor. It costs a whole session per item, needs new grants for `workflow start` and `run`, and
   `resolve_discussion` refuses a shaper bound to a backlog row (`row-not-shapeable`). Also rejected: sending the bare
   item to a planner, which would undo DB4.
2. **`--item` conducts the case to its end in that one process:** open, run the judge, write the discussion, record
   effort and risk, close. The text it writes is a rendering of the judge's result; the host decides nothing.
3. **The limit counts what the machine is preparing, never what waits on the owner.** It counts the items with a discovery
   in flight, the open and settled discussions the pull feeds, and the `ready` plans. A limit on running discoveries alone
   would work through all 298 items and leave a pile of facts that go stale. An open discussion with an open owner
   question frees its place until the answer comes: one hanging question must not stop the preparation of other items
   (product priority order, 2). When the answer comes it counts again; the count may then pass the limit, and no new
   discovery starts until it drops.
4. **The limit is `supervisor.discoverAhead`, default 3, and 0 turns automatic discovery off.** Three keeps the leads of
   this project fed (`maxLeads` is 3 here). It is a starting value, not a measured one.
5. **Which item goes first is unchanged:** the pull order of D-ADR0095 (one pull order for preparation and admission).
6. **Retro and cleanup keep their hold.** They have the same runner kind, but their routes ask for judgement first, and
   nothing conducts them yet. The rule is data: a `case` runner that states `maxRounds` is started; one without it holds.
7. **An item that already has a discussion is never given a second one.** Discovery is skipped when one exists at the start.
   When a shaper opens one while the judge runs, the host writes no discussion: it keeps the verdict in the case and
   still records effort and risk for a clear verdict. The link is the item id in the discussion's `source`, read from the
   main checkout.
8. **An unclear verdict goes to a shaper, not to the owner.** The host writes the open discussion with the judge's question
   and evidence in its open list. The keeper then starts the shaper, which scouts, settles what the evidence settles and
   asks the owner only what is left, batched, through the question store. The host itself asks nothing and does not park
   the item: that would ask the same question twice, once before anyone had tried to answer it.
9. **A failed discovery is tried twice**, then raises one `round-cap` event, as every capped step does.

## Acceptance criteria

1. [core] An item at `item:init` whose ceiling reaches plan yields a record that needs the capability
   `coding:discover` with `maxRounds: 2` and no hold; a case-run workflow with no `maxRounds` still holds. Proof:
   `cargo test -p fgos-workflow --test all projection`.
2. [core] `fgos workflow start coding/discover --item <id>` ends with the case closed and one discussion that names the
   item in `source`, on the trunk, with status `settled` for a clear verdict and `open` for an unclear one, whose
   open list holds the judge's question; no owner question is asked. Run again
   for the same item it writes no second discussion, and neither does a run during which another discussion naming the item
   appeared. Proof: `cargo test -p fgos --test all workflow_verbs`.
3. [core] A clear verdict records effort and risk with their evidence; an unclear one records neither. A judge that fails
   or returns no verdict writes no discussion. Proof: the same command.
4. [core] With five waiting items and `discoverAhead: 3`, one keeper pass starts the first three in pull order and holds
   the others with reason `discover-ahead-cap`, raising no `needs-judgement`. A waiting discussion or a `ready` plan
   takes one of the three places, an open discussion with an open owner question takes none, and 0 starts none. Proof: `cargo test -p fgos discover_ahead`.
5. [core] A discovery still running is not started again after the start window has passed. Proof: the same command.
6. [core] `supervisor.discoverAhead` is in the config standard and the schema, and both specs describe the start and the
   limit. Proof: `fgos config check` and `rg -n "discoverAhead" core/config-standard core/config-schema docs/platform`.
7. [core] `fgos release check --worktree <path>` reports `noNewRed` on the combined tree.
8. [core][live-proof: supervisor] In the 24 hours after a release carrying this plan is activated, at least one item moves
   from `item:init` to a discussion with no hand start, and never more than `discoverAhead` items are prepared ahead.

## Non-goals

- Who conducts retro and cleanup.
- What discovery judges and how it rates effort and risk (plan `261222-1138`).
- The pull order, the planner cap, `PLAN_CAP`, and any limit on shapers of their own.
- A new head persona, a new grant, or a new event kind.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A case-run hop with a round cap is a capability need | `workflow` | inside `records_of_item`; reuses the need form of the scheduling record; at: packages/workflow/rust/src/records.rs |
| `fgos workflow start --item`: a case opened for a backlog item and conducted to its end | `workflow` | extends the existing start verb with a host wiring module; survivor: workflow start; retired: the `case-runner:coding/discover` hold |
| The discover-ahead limit and its config key | `supervision` | beside the lead and planner slots of the keeper's start hold |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The record asks for the discovery](phase-01-record-asks-for-discovery.md) | - | domains/coding/workflows/discover.yaml, domains/coding/compiled.json, packages/workflow/rust/src/records.rs, packages/workflow/rust/tests/projection.rs, packages/workflow/rust/tests/definition.rs, docs/platform/workflow/spec.md | 1 | draft |
| 2 | [The host conducts a discovery for an item](phase-02-host-conducts-discovery.md) | 1 | apps/fgos/src/wiring/workflow_start.rs, apps/fgos/src/wiring/workflow.rs, apps/fgos/src/wiring/item_discovery.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, apps/fgos/tests/workflow_verbs.rs, packages/host-runtime/contracts/command-manifest.json, domains/coding/task-specs/judge-ambiguity.md | 2 | draft |
| 3 | [The keeper starts it within the limit](phase-03-keeper-starts-within-limit.md) | 2 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, docs/platform/supervision/spec.md, changelog.d/261222-1720-keeper-opens-the-discover-case.md | 3 | draft |
| 4 | [Integration and close](phase-04-integration-and-close.md) | 3 | packages/git/contracts/mutation-census.v1.json, plans/261222-1720-keeper-opens-the-discover-case/reports/** | 4 | draft |

The phases are serial because each uses the one before it: the record names the start, the start is a verb, the keeper
calls the verb. They land together: phase 1 alone would make the keeper ask for a case that does not exist.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch, not before 2026-12-23T03:25Z | fgos land 261222-1720-keeper-opens-the-discover-case/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One land of four serial phases, because no part is useful or safe alone; the way back is one `git revert`, and before that
`supervisor.discoverAhead: 0` stops new starts at once.

## Owner questions

None. The limit's value is reported to the owner and can be changed in config at any time.

## Risks and rollback

- **Ordering.** `261222-1138` changes what the judge returns, and phase 2 reads that result, so this plan waits for it.
  `261222-1351` also edits `records.rs`, in another function: expect a small rebase.
- **The wake measure.** The 24-hour measure of plan `261219-2355` runs until 2026-12-23T03:25Z, and this plan changes what
  the keeper does, so the lead checks `date -u` before the land.
- **Owner questions can pile up**, because a waiting discussion frees its place. The shaper settles what it can and batches
  the rest; if the pile still grows, lowering `supervisor.discoverAhead` slows it.
- **A discussion that does not name its item is invisible to the pull**, so that item would be discovered beside its
  shaper. On 2026-12-22 no
  open discussion was found that belongs to an item without naming it, so nothing needs repair.
- **Worker text reaches the trunk without a person reading it.** It is data in a discussion file, rendered as quoted
  text, never as a command, and a planner treats a discussion as untrusted input.
- Rollback: `git revert` of the land. Discussions already written stay valid.
