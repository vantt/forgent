---
contract: plan-v1
title: "The keeper opens the discovery case of a committed item, and at most two discoveries run at once"
status: running
blockedBy: []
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
  - domains/coding/skills/fgos-coding-discovering/SKILL.md
  - .agents/skills/fgos-coding-discovering/SKILL.md
  - plugins/fgOS/skills/fgos-coding-discovering/SKILL.md
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - docs/platform/supervision/spec.md
  - changelog.d/261222-1720-keeper-opens-the-discover-case.md
  - packages/git/contracts/mutation-census.v1.json
  - apps/fgos/src/wiring/run.rs
  - packages/host-runtime/contracts/command-routes.json
  - apps/fgos/src/wiring/backlog_host.rs
source:
  - p-6iycmpub6m
lead: head:lead-forgent-261222-1720-keeper-9eb11
host: fg-server2-jdp2bv
base: 4b3dfac8d2650fbeda861e41c113db6fda81ac04
created: 2026-12-22
---

# The keeper opens the discovery case of a committed item

Mode: standard. Bound row `p-6iycmpub6m`.

## Outcome

A committed item with no plan and no discussion gets its discovery started by the keeper, in pull order, with no event and
no person. At most `supervisor.maxDiscoveries` discoveries (default 2) run at once.

| How a discovery ends | What happens next |
|---|---|
| It has enough information (clear) | a `settled` discussion: the planner takes it |
| It finished, and all it could find is not enough to conclude (unclear) | an `open` discussion with the missing point and the evidence: exploring takes it, run by a shaper |
| It hit an error or did not finish its research | it is continued, or done again; it is never read as unclear |

Discovery never asks the owner anything. An item leaves the limit as soon as its discovery ends, clear or unclear.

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

- Step 5 of `fgos-coding-discovering` contradicts the decisions it serves: it tells the skill to ask an owner question and to
  set the item to `awaiting-human`. The line came with `56b345b905` (2026-12-15).
- Measured on five real rows (plan `261222-1138`, `reports/phase-01-measurement-raw.md`): 39 to 211 seconds, a mean of about
  178,000 non-cached tokens, four clear and one unclear.

Decisions this plan follows, all settled before it:

- `ds-jy5wi6oh3s` D2: clear goes to planning, unclear goes to exploring, and unclear no longer parks in place. D3:
  exploring is where person and machine clarify together. D6: discovery is the machine alone. §5: the owner stopped a
  session with "the design goal of discover is not to ask people".
- `ds-mjoeii6rtx` DB3: the engine chooses the next workflow; the keeper only starts it, within caps. DB4: discover is a case
  that puts out a discussion, `settled` or `open`; a shaper runs `open`, a planner runs `settled`.

Prior art: `ds-mjoeii6rtx` DB4 fixed discover as a case with no owner in it, whose output is a discussion. `ac9c471ae5`
replaced a false `needs-missing` with the present hold. The Work-driven discovery pools were retired with the old
runner; nothing took over their start.

## Decisions

Owner decisions, chat of 2026-12-22:

- **O1.** Discovery has two ways not to be clear. An error: it may be done again or continued. Not enough information to
  conclude: the item goes to exploring.
- **O2.** The limit is 2, and it counts running discoveries only. A finished one, clear or unclear, takes no place.

Planner decisions:

1. **The keeper opens the case, through the host.** The record becomes `needs: {kind: capability, ref:
   coding:discover, maxRounds: 3}`, and the start is `fgos workflow start coding/discover --item <id>`. Rejected: a shaper
   head as conductor; it costs a session per item, needs new grants, and `resolve_discussion` refuses a shaper bound to a
   backlog row (`row-not-shapeable`).
2. **`--item` conducts the case to its end in that one process:** open or continue it, run the judge, write the discussion,
   record effort and risk, close. The discussion is a rendering of the judge's result; the host decides nothing.
3. **An error leaves the case open, and the next start continues that case** with what its ledger already holds. A new case
   is opened only when the old one cannot go on: it is closed, or its frame is spent. Three starts in all, then the step
   raises one `round-cap` event, as every capped step does. Three is a starting value.
4. **Research that did not finish is an error, not unclear.** The judge may answer unclear only when it has looked into
   every open point; otherwise it returns no verdict and says what is left.
5. **The limit is `supervisor.maxDiscoveries`, default 2; 0 turns automatic discovery off.**
6. **Which item goes first is unchanged:** the pull order of D-ADR0095 (one pull order for preparation and admission).
7. **An item that already has a discussion is never given a second one.** The host looks at the start and again right before
   writing. If a shaper opened one meanwhile, the verdict stays in the case, and a clear one still records effort and risk.
8. **Retro and cleanup keep their hold.** The rule is data: a `case` runner that states `maxRounds` is started; one without
   it holds.

## Acceptance criteria

1. [core] An item at `item:init` whose ceiling reaches plan yields a record that needs the capability `coding:discover` with
   `maxRounds: 3` and no hold; a case-run workflow with no `maxRounds` still holds. Proof:
   `cargo test -p fgos-workflow --test all projection`.
2. [core] `fgos workflow start coding/discover --item <id>` ends with the case closed and one discussion on the trunk that
   names the item in `source`: `settled` for a clear verdict; `open` for an unclear one, with the missing point and its
   evidence. It asks no owner question and never sets the item to `awaiting-human`. Proof:
   `cargo test -p fgos --test all workflow_verbs`.
3. [core] A judge that fails, or returns no verdict, writes no discussion and leaves the case open; the next start of the
   item continues the same case. Proof: the same command.
4. [core] An item that has a discussion, at the start or by the time the judge ends, gets no second one. A clear verdict
   records effort and risk with their evidence; an unclear one records neither. Proof: the same command.
5. [core] With five waiting items and `maxDiscoveries: 2`, one keeper pass starts the first two in pull order and holds the
   others with reason `discover-cap`, raising no `needs-judgement`. Open and settled discussions and `ready` plans take no
   place. 0 starts none. Proof: `cargo test -p fgos max_discoveries`.
6. [core] A discovery still running is not started again after the start window has passed. Proof: the same command.
7. [core] `fgos-coding-discovering` and its task spec say what O1 and decision 4 say, and nothing in them asks the owner or
   parks the item. Check: `rg -n "awaiting-human|questions ask" domains/coding/skills/fgos-coding-discovering
   domains/coding/task-specs/judge-ambiguity.md` finds nothing.
8. [core] `supervisor.maxDiscoveries` is in the config standard and the schema, and both specs describe the start, the three
   endings and the limit. Proof: `fgos config check` and `rg -n "maxDiscoveries" core/config-standard core/config-schema docs/platform`.
9. [core] `fgos release check --worktree <path>` reports `noNewRed` on the combined tree.
10. [core][live-proof: supervisor] In the 24 hours after a release carrying this plan is activated, at least one item moves
    from `item:init` to a discussion with no hand start, and never more than two discoveries run at once.

## Non-goals

- Who conducts retro and cleanup.
- How discovery rates effort and risk (plan `261222-1138`).
- How exploring works, and how many shapers may run at once.
- The pull order, the planner cap and `PLAN_CAP`.
- A new head persona, a new grant, or a new event kind.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A case-run hop with a round cap is a capability need | `workflow` | inside `records_of_item`; reuses the need form of the scheduling record; at: packages/workflow/rust/src/records.rs |
| `fgos workflow start --item`: a case opened for a backlog item and conducted to its end | `workflow` | extends the existing start verb with a host wiring module; survivor: workflow start; retired: the `case-runner:coding/discover` hold |
| The limit on running discoveries and its config key | `supervision` | beside the lead and planner slots of the keeper's start hold |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The record asks for the discovery](phase-01-record-asks-for-discovery.md) | - | domains/coding/workflows/discover.yaml, domains/coding/compiled.json, packages/workflow/rust/src/records.rs, packages/workflow/rust/tests/projection.rs, packages/workflow/rust/tests/definition.rs, docs/platform/workflow/spec.md | 1 | running |
| 2 | [The host conducts a discovery for an item](phase-02-host-conducts-discovery.md) | 1 | apps/fgos/src/wiring/workflow_start.rs, apps/fgos/src/wiring/workflow.rs, apps/fgos/src/wiring/item_discovery.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/main.rs, apps/fgos/tests/workflow_verbs.rs, packages/host-runtime/contracts/command-manifest.json, domains/coding/task-specs/judge-ambiguity.md, domains/coding/skills/fgos-coding-discovering/SKILL.md, .agents/skills/fgos-coding-discovering/SKILL.md, plugins/fgOS/skills/fgos-coding-discovering/SKILL.md, `apps/fgos/src/wiring/run.rs`, `packages/host-runtime/contracts/command-routes.json`, `apps/fgos/src/wiring/backlog_host.rs` | 2 | running |
| 3 | [The keeper starts it within the limit](phase-03-keeper-starts-within-limit.md) | 2 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, docs/platform/supervision/spec.md, changelog.d/261222-1720-keeper-opens-the-discover-case.md | 3 | running |
| 4 | [Integration and close](phase-04-integration-and-close.md) | 3 | packages/git/contracts/mutation-census.v1.json, plans/261222-1720-keeper-opens-the-discover-case/reports/** | 4 | ready |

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
`supervisor.maxDiscoveries: 0` stops new starts at once.

## Owner questions

None open. O1 and O2 were answered in chat on 2026-12-22.

`q-fehn5s65kr`, answered by the owner on 2026-12-23 (option A): after plan `261222-1138` is done, one case may be opened for
the repair in `reports/slices.json`, with at most 8 runs, 3 of them writing, at rigor `high`. It writes only in this plan's
worktree and footprint. Past that frame, or for a change of outcome or acceptance, stop and ask again.

`q-fvkoe5mo2v`, answered by the owner on 2026-12-23 (option A): the case starts now, before plan `261222-1138` is done. Only the
start condition of `q-fehn5s65kr` changes. The code of that plan is on the trunk since `f550e5d586`.

## Risks and rollback

- **Ordering.** `261222-1138` changes what the judge returns, and phase 2 reads that result. Its code is on the trunk
  since `f550e5d586`; the branch is refreshed on that commit or later before the repair.
  `261222-1351` also edits `records.rs`, in another function: expect a small rebase.
- **The wake measure.** The 24-hour measure of plan `261219-2355` runs until 2026-12-23T03:25Z, and this plan changes what
  the keeper does, so the lead checks `date -u` before the land.
- **Work can pile up at exploring.** All 298 items will be discovered in turn. At the measured one unclear in five that
  is about 60 items for shapers, from a sample of five only, and no limit on shapers exists except free worker lanes. The
  findings of the rest can also grow old before a planner takes them. The owner accepted a limit on running discoveries
  only; lowering it slows the flow.
- **A discussion that does not name its item is invisible to the pull**, so that item would be discovered beside its
  shaper. On 2026-12-22 no
  open discussion was found that belongs to an item without naming it, so nothing needs repair.
- **Worker text reaches the trunk without a person reading it.** It is data in a discussion file, rendered as quoted
  text, never as a command, and a planner treats a discussion as untrusted input.
- Rollback: `git revert` of the land. Discussions already written stay valid.
