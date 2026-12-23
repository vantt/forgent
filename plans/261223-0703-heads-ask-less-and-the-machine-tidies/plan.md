---
contract: plan-v1
title: "Heads stop asking to run read verbs, and the keeper does the cleanup no agent should have to request"
status: running
blockedBy: []
footprint:
  - packages/host-runtime/contracts/command-manifest.json
  - test/cli/fgos-manifest.test.mjs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/src/permissions.rs
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/**
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - packages/supervision/rust/src/keep.rs
  - packages/supervision/rust/tests/keeper.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/supervision/**
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/tests/supervision_verbs.rs
  - scripts/git-addon.mjs
  - test/distribution/git-addon-if-stale.test.mjs
  - packages/execution/engine/src/confinement/policy/roots.rs
  - packages/execution/engine/tests/**
  - packages/execution/contracts/confinement-policy/**
  - packages/execution/contracts/confinement-cleanup/**
  - core/instructions/ready-plan-runs-unattended.md
  - core/skills/_shared/owner-communication.md
  - core/skills/fgos-lead/SKILL.md
  - core/skills/fgos-supervisor/SKILL.md
  - docs/platform/session-host/spec.md
  - docs/platform/land/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/agent-confinement/spec.md
  - packages/git/contracts/mutation-census.v1.json
  - AGENTS.md
  - .fgos/instructions/effective/rules.json
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - packages/agent-start-context/goldens/**
  - docs/platform/architecture-map.md
  - changelog.d/261223-0703-heads-ask-less-and-the-machine-tidies.md
  - plans/261223-0703-heads-ask-less-and-the-machine-tidies/**
  - domains/coding/pack.yaml
  - apps/fgos/src/pack_exec.rs
  - packages/host-runtime/contracts/domain-pack.v1.json
  - packages/host-runtime/rust/src/packs.rs
  - packages/host-runtime/rust/tests/packs.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - core/skills/_shared/catchup-self-recovery.md
  - core/skills/_shared/friction-capture.md
  - domains/coding/workflows/cleanup.yaml
  - domains/coding/compiled.json
  - apps/fgos/src/routing.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - core/skills/fgos-secretary/SKILL.md
  - scripts/lib/git-addon-stage.mjs
  - domains/coding/registry.yaml
  - packages/component-authority/model/doors/render-cli-help-from-the-manifest.yaml
  - docs/platform/component-boundary.md
source:
  - p-3attbwpqby
  - p-4hrd4znxmj
lead: head:lead-forgent-261223-0703-heads-5d911
host: fg-server2-jdp2bv
base: ad9732d2913e8a75f419b8c1b1168a0dd8a2756f
created: 2026-12-23
---

# Heads stop asking to run read verbs, and the keeper does the cleanup no agent should have to request

The owner reviewed and approved the outline on 2026-12-23. The outcome, the criteria, the approval and the non-goals below
are the owner's text; the rest is the plan that delivers them.

## Outcome

Reading asks nobody. Cleanup with no judgement in it happens without anyone requesting it. The git path does not change:
only the host writes git, and the head sandbox stays as it is.

## Acceptance criteria

1. [core] Every read-only verb is marked as a read and runs for every head, so it never files an owner question. Private
   stores (transcripts, private data) stay closed as today; the plan lists them before anything is opened.
2. [core] A write verb that no row allows is still asked, as today.
3. [core] The keeper run, through the existing doors only and with no new mechanism: catches main up when origin is ahead
   and it fast-forwards (taking no merge slot when there is nothing new); closes the cases of `done` plans; removes
   delivered worktrees, leaving a dirty or undelivered one and saying so; rebuilds the git addon when it is missing or
   stale.
4. [core] Each cleanup step is harmless when run twice, and one failing step does not stop the others.
5. [core] No head asks anyone for one of these cleanups: not the owner, not the supervisor, not another head. The skills say
   the machine does it. What the keeper leaves alone (a dirty or undelivered worktree) it records where it can be read.
6. [debt-ok] `~/.ssh` and `~/.config/gh` are hidden from heads if no head uses them; if one does, the use is recorded and
   nothing is hidden.
7. [core][live-proof: lead:SUPERVISOR] One week after release the permission window has filed under 5 questions (43 before)
   and no mail has asked for one of these cleanups.

## Non-goals

A network wall, macOS, Windows, replacing the sandbox. The open network is a known risk, recorded in
`plans/reports/research-261223-0641-head-sandbox-and-permission-rethink.md`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `effect: read` or `write` on every verb of the command manifest | `CTR001` | a field of the existing manifest; survivor: `CTR001`; retired: none |
| `closedReads` and the rule "a declared read runs for every head" | `session-host/head-permissions.v1` | extends the one table and its one `decide` |
| `catch_up_if_behind`: a look at origin before the merge slot, for the keeper | `land` | falls through to the existing `catch_up`, which does not change |
| keeper steps: catch-up, cases of done plans, stale addon | `supervision` | rows of the existing sweep-step list; each calls an existing door (`land`, `workflow`, `git`); at: apps/fgos/src/wiring/supervision/tidy.rs |
| the record of what the cleanup left alone | `supervision` | keeper state beside its other ledgers, printed by `keeper run` |
| two more hidden directories, if phase 5 allows it | `agent-confinement` | entries of the existing list `MACHINE_PRIVATE_ROOTS` |

No new component, door or config key.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Every read runs for every head](phase-01-reads-run-for-every-head.md) | - | packages/host-runtime/contracts/command-manifest.json, test/cli/fgos-manifest.test.mjs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/src/permissions.rs, packages/session-host/rust/src/forwarder.rs, packages/session-host/rust/tests/**, packages/run-supervisor/rust/src/head_request.rs, docs/platform/session-host/spec.md, `domains/coding/pack.yaml`, `apps/fgos/src/pack_exec.rs`, `packages/host-runtime/contracts/domain-pack.v1.json`, `packages/host-runtime/rust/src/packs.rs`, `packages/host-runtime/rust/tests/packs.rs`, `packages/run-supervisor/rust/tests/head_request.rs`, `apps/fgos/src/routing.rs`, `packages/run-supervisor/contracts/head-request.v1.json`, `core/skills/fgos-secretary/SKILL.md` | 1 | done |
| 2 | [Catch-up takes no slot when nothing is new](phase-02-catch-up-looks-first.md) | - | packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, docs/platform/land/spec.md | 1 | running |
| 3 | [The keeper catches up, closes cases, and says what it left](phase-03-keeper-catch-up-and-cases.md) | 2 | packages/supervision/rust/src/keep.rs, packages/supervision/rust/tests/keeper.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/supervision/**, apps/fgos/src/wiring/workflow.rs, apps/fgos/tests/supervision_verbs.rs, docs/platform/supervision/spec.md, `apps/fgos/src/wiring/session_write_publish.rs` | 2 | running |
| 4 | [The keeper rebuilds a stale addon](phase-04-keeper-rebuilds-addon.md) | 3 | apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/supervision/**, apps/fgos/tests/supervision_verbs.rs, scripts/git-addon.mjs, test/distribution/git-addon-if-stale.test.mjs, docs/platform/supervision/spec.md, `scripts/lib/git-addon-stage.mjs` | 3 | running |
| 5 | [Hide the owner's git credentials, or record who uses them](phase-05-hide-git-credentials.md) | - | packages/execution/engine/src/confinement/policy/roots.rs, packages/execution/engine/tests/**, packages/execution/contracts/confinement-policy/**, packages/execution/contracts/confinement-cleanup/**, docs/platform/agent-confinement/spec.md | 1 | done |
| 6 | [The skills say the machine cleans up](phase-06-skills-say-the-machine-does-it.md) | - | core/instructions/ready-plan-runs-unattended.md, core/skills/_shared/owner-communication.md, core/skills/fgos-lead/SKILL.md, core/skills/fgos-supervisor/SKILL.md, `core/skills/_shared/catchup-self-recovery.md`, `core/skills/_shared/friction-capture.md`, `domains/coding/workflows/cleanup.yaml`, `domains/coding/compiled.json` | 1 | done |
| 7 | [Integrate and close](phase-07-integrate-and-close.md) | 1, 3, 4, 5, 6 | packages/git/contracts/mutation-census.v1.json, AGENTS.md, .fgos/instructions/effective/rules.json, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, packages/agent-start-context/goldens/**, docs/platform/architecture-map.md, changelog.d/261223-0703-heads-ask-less-and-the-machine-tidies.md, `domains/coding/registry.yaml`, `packages/component-authority/model/doors/render-cli-help-from-the-manifest.yaml`, `docs/platform/component-boundary.md` | 4 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land heads-ask-less-and-the-machine-tidies/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One land at the end: all state the change touches before the land is inside the worktree, so one revert undoes it, and the
skill text is only true once the keeper steps are in the same release.

## Owner questions

None.

## What the owner approved with this outline

Reads open to every head, and the machine closing the cases of `done` plans by itself (the standing grant that
`q-q2u77u7leb` asked about; its one-off close of three cases is still that question's).

## Facts and design

Read in code on 2026-12-23.

**Reads**
- A head's client sends a call to the host only when some persona has a row for it (`route_of`, `apps/fgos/src/routing.rs`).
  Any other call runs inside the cage and works for reads: `metrics runs`, `friction rank`, `workflow records` and
  `config show` all answered from a planner head.
- So the questions come from verbs one persona has a row for and another lacks. `metrics query` has a supervisor row that is
  not marked as a read. `fgos can-i` also says `ask` for reads that would simply run, which tells a head to ask.
- The design therefore changes the decision, not the route. Adding a forwarded row per read would break large answers: the
  relay refused `questions list --all` as `reply-too-large` (667709 bytes over 262144).
- `friction show` is not closed today: no persona has a row for it, so it runs in the caller's cage, where the private store
  is readable. The coach's skill uses it. A coach row routes it to the host, which refuses it to every other head. The
  store's file itself stays readable in a head's cage; the sandbox is a non-goal here, so that is reported, not changed.
- The command manifest has `touchesState` per command, not per sub-verb, so it cannot tell `metrics query` from
  `metrics prune`. That is why `effect` is added.
- Closed reads, the private stores: `session read` (another session's screen) and `friction show` (it returns the private
  detail text). Transcripts are a cage grant, not a verb, and stay the coach's.
- The secretary's deny row on `git status` was "until the owner says so"; the approval below says so.

**Keeper**
- `run_sweep_steps` already gives criterion 4: a failing step raises one event and the next one runs.
- Delivered worktrees are already removed (`worktree-delivered`, idle for an hour or more). Two gaps: a refusal by the door
  is dropped without a word, and the scan does not ask `is_held` on the delivered path, so it named a live lead's fresh
  worktree (row `p-4hrd4znxmj`, closed by this plan).
- A case records no plan. Its link is the directory name of its worktree binding: `<plan dir>-plan` or `<plan dir>-pNN`. All
  16 open cases found on fg-server2, opened since 2026-12-19, have one.
- `catch_up` in `packages/land/rust/src/land.rs` takes the merge slot before it knows whether there is anything to pull.
  A head's write and `land --catch-up` rely on that wait behind a land in flight, so only the keeper looks first.
- `node scripts/git-addon.mjs` always builds. The door that reuses a fresh stage (`ensureStagedOrBuiltGitAddon`) exists but
  has no command-line form.

**Credentials**
- Host git gets its GitHub login from `gh auth git-credential`; the host runs outside the cage, so hiding the directories
  from heads does not touch it. Origin answers a read with no login. Texts loaded for heads and workers do name `gh` (the
  AgentKit rules and `ak-*` skills), so phase 5 rules on each before anything is hidden.

impact-analysis: full (`fgos dispatch decide --for impact-analysis --json` answers `in-process`, 2026-12-23).

## Risks and rollback

- A verb wrongly marked `read` would open a write. A verb that can write under any flag is marked `write`, and phase 1's
  review checks the list verb by verb.
- The keeper runs every minute. The keeper's catch-up never waits for the merge slot (busy means the next run tries), and the addon build runs detached, at most one at a
  time and once per commit, never below the disk floor.
- A closed case cannot be reopened. Only a case whose every binding names a `done` plan with no claim is closed.
- Other active plans write `supervision.rs`, `head-permissions.v1.json`, `command-manifest.json` and `land.rs`
  (`261222-1720`, `261222-1805`, `261222-1321`, `261222-1138`, `261223-0541`). Their changes are met at the rebase.
- Rollback: revert the one land. The keeper's state files under `.fgos/runtime/keeper/` are ignored by older code.
