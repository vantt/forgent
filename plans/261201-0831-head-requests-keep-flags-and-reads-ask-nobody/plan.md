---
contract: plan-v1
title: "Head requests carry every flag or refuse it by name, read verbs never file an owner question, and mailbox list shows each head's role"
description: "Step 1b of the order of all work (D4 of ds-mqxkeqf44j, owner order 2026-11-30 evening): the confined head's request frames for run and session stop stop dropping flags silently, a read verb a persona lacks is refused locally instead of filing an owner question, and fgos mailbox list prints the role of each head so a head can find the secretary and the supervisor."
status: running
priority: P1
blockedBy: []
base: 076b0d9b065c57778b6e399cc104a71348a40513
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-hrdctochba
  - p-v5on3imj3d
  - p-u6bhpvo7h5
  - p-psn35hzcfi
created: 2026-12-01
footprint:
  - plans/261201-0831-head-requests-keep-flags-and-reads-ask-nobody/**
  - apps/fgos/src/routing.rs
  - src/session-host/head-request.mjs
  - test/session-host/head-request.test.mjs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/session-host/rust/src/permissions.rs
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/permissions.rs
  - packages/session-host/rust/tests/forwarder.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - apps/fgos/src/wiring/mailbox_verbs.rs
  - apps/fgos/src/wiring/mailbox_identity.rs
  - packages/mailbox/rust/core/src/report.rs
  - packages/mailbox/rust/core/tests/report.rs
  - packages/mailbox/contracts/frame.v1.txt
  - apps/fgos/tests/mailbox_routes.rs
  - docs/platform/run-supervisor/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/agent-mailbox/spec.md
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - changelog.d/261201-0831-head-request-flags-and-reads.md
lead: head:lead-forgent-261201-0831-head-r-e05fe
host: fg-server2-jdp2bv
---

# Head requests carry every flag or refuse it by name, read verbs never file an owner question, and mailbox list shows each head's role

Step 1b of the order of all work, items 4 (the request socket keeps every flag) and the two rows the secretary tagged
Step 1b (`p-u6bhpvo7h5`, `p-psn35hzcfi`). Source: discussion `ds-mqxkeqf44j` D4 and §7 `#task-blockers`, the owner
order of 2026-11-30 evening in `plans/standing-orders.md`, and the scan evidence `scan-ring.md` causes 8 and 14.
The three tasks share one plan because they all sit on the confined head's request path (client frame builder,
permission table, host request handler); split into plans they would collide on `head-permissions.v1.json` and
`head_request.rs` at land. Items 1-3 of Step 1b (rotation onto a new release, one login per head, machine capacity)
are a separate plan (`261201-0831-heads-follow-new-release-and-own-login`) or another discussion's
(`ds-sk6z2kthec`, capacity).

No `host`: neither the discussion nor the owner names a machine.

## Outcome

1. A confined head's `fgos run` and `fgos session stop` reach the host with every flag the head typed, or are refused
   before anything runs with a code that names the flag. No flag is dropped without a word (`p-hrdctochba`, merged
   `p-v5on3imj3d`).
   - Carried for `run`: `--sync`, `--plan`, `--phase`, `--timeout`, `--effort` (plus the five carried today).
   - Carried for `session stop`: `--wake-at`, `--plan`, `--phase` (the host already accepts them, `stopVerb`).
   - Refused by name for `run` from a head: `--override` and `--account`. Both pin an executor or a login, which the
     standing order of 2026-11-30 11:01 keeps owner-only ("`fgos run --override` ... is gathered into ONE request
     for the plan"); carrying them would widen a trust boundary no owner answer covers. The refusal text says the
     owner runs that argv from their own shell. Any other flag the host `run` verb accepts and the frame does not
     carry is refused the same way (`flag-not-forwarded:<flag>`).
2. A verb that some persona holds as a read row (`read: true`) and the caller's persona lacks answers a local
   refusal (`read-not-granted`), never `ask`, so no owner question is filed by a read (`p-u6bhpvo7h5`). The table
   marks the read rows that lack it today: `supervisor queue`, `supervisor plans`, `slots`, `session read`.
3. `fgos mailbox list` prints each registered head's role (from its Identity entry `roles`), so a head finds the
   secretary's and the supervisor's address without guessing (`p-psn35hzcfi`).

## Acceptance criteria

1. [core] Every row of every persona in `head-permissions.v1.json` whose route builds a frame is walked with every
   flag its host verb accepts; each flag is either present in the frame or the call is refused with
   `flag-not-forwarded:<flag>` (extended table-walk test in `apps/fgos/src/routing.rs`,
   `cargo test -p fgos routing`).
2. [core] `run "<p>" --sync main --plan <d> --phase <n> --timeout <m> --effort <e>` from a lead reaches the host
   argv with all five; `run ... --override claude` from any head is refused naming `--override` before a ticket
   exists (`cargo test -p fgos-run-supervisor --test head_request`, `node --test test/session-host/head-request.test.mjs`).
3. [core] `session stop <persona> --name <n> --wake-at <t> --plan <d> --phase <n>` from a head reaches `stopVerb`
   with `wakeAt`, `plan`, `phase` (`node --test test/session-host/head-request.test.mjs`).
4. [core] `packages/run-supervisor/contracts/head-request.v1.json` lists the keys each frame carries, and the Node
   `exactKeys` lists match it (the same tests).
5. [core] A shaper's `fgos supervisor queue` answers `read-not-granted` and files no question; a lead's `fgos
   supervisor queue` likewise; a non-read row the caller lacks still answers `ask` as before
   (`cargo test -p fgos-session-host --test permissions`, `cargo test -p fgos-session-host --test forwarder`).
6. [core] `fgos mailbox list` prints the role of each head that has one; a pane with no head role prints none
   (`cargo test -p fgos --test mailbox_routes`, `cargo test -p fgos-mailbox-core --test report`).
7. [debt-ok] `docs/platform/run-supervisor/spec.md`, `docs/platform/session-host/spec.md` and
   `docs/platform/agent-mailbox/spec.md` state the three behaviours; `core/skills/fgos-lead/SKILL.md` says an
   override run is the owner's argv; `changelog.d/261201-0831-head-request-flags-and-reads.md` exists;
   `npm run build:skills` leaves no diff.
8. [core] `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
   <integration worktree>`).

## Non-goals

- Letting a head pin an executor or account (`--override`, `--account`) with an owner-approval token. That is a new
  trust mechanism; if wanted it is its own backlog row and an owner question.
- Changing which persona holds which verb, beyond marking existing read rows `read: true`.
- `fgos mailbox send --to secretary` resolving a bare persona word (the row's alternative). Printing the role meets
  the row's Done-when and adds no new name-resolution rule that could shadow a pane name.
- Flags of other framed verbs beyond what criterion 1's walk finds; if the walk finds another dropped flag, the same
  carry-or-refuse rule applies to it in phase 1 (same file), no new mechanism.

## Authority map

`fgos authority locate` answered `session-host/head-permissions.v1` (contract) for the frame and read-row sentences
and `agent-mailbox` (component) for the list sentence. The request frame contract is
`packages/run-supervisor/contracts/head-request.v1.json`, owned by `run-supervisor`.

| New thing | Model row | Note |
|---|---|---|
| Carry-or-refuse rule for flags in a head request frame | session-host/head-permissions.v1 | survivor: the `flag_outside` refusal `release run` already uses in `apps/fgos/src/routing.rs`; retired: the silent drop in the `run` and `session stop` builders |
| Refusal code `flag-not-forwarded:<flag>` | session-host/head-permissions.v1 | same refusal family as `flag_outside`; no new mechanism |
| New keys in the `run` and `session stop` frames | run-supervisor | edits `head-request.v1.json`; `stopVerb` already accepts its keys |
| `read-not-granted` instead of `ask` for a read row the caller lacks | session-host/head-permissions.v1 | uses the existing `read: true` field of a row; survivor: `decide` in `permissions.rs` |
| Role column in `fgos mailbox list` | agent-mailbox | reads Identity `roles` through the existing directory read; no new record |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Frames carry every flag or refuse it by name](phase-01-frames-carry-every-flag.md) | - | apps/fgos/src/routing.rs, src/session-host/head-request.mjs, test/session-host/head-request.test.mjs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs | 1 | ready |
| 2 | [Read verbs never file an owner question](phase-02-read-verbs-never-ask.md) | - | packages/session-host/rust/src/permissions.rs, packages/session-host/rust/src/forwarder.rs, packages/session-host/rust/tests/permissions.rs, packages/session-host/rust/tests/forwarder.rs, packages/session-host/contracts/head-permissions.v1.json | 1 | ready |
| 3 | [Mailbox list shows each head's role](phase-03-mailbox-list-shows-role.md) | - | apps/fgos/src/wiring/mailbox_verbs.rs, apps/fgos/src/wiring/mailbox_identity.rs, packages/mailbox/rust/core/src/report.rs, packages/mailbox/rust/core/tests/report.rs, packages/mailbox/contracts/frame.v1.txt, apps/fgos/tests/mailbox_routes.rs | 1 | ready |
| 4 | [Specs, lead skill, changelog](phase-04-specs-skill-changelog.md) | 1, 2, 3 | docs/platform/run-supervisor/spec.md, docs/platform/session-host/spec.md, docs/platform/agent-mailbox/spec.md, core/skills/fgos-lead/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, changelog.d/261201-0831-head-request-flags-and-reads.md | 2 | ready |
| 5 | [Integrate and gate](phase-05-integrate-and-gate.md) | 1, 2, 3, 4 | plans/261201-0831-head-requests-keep-flags-and-reads-ask-nobody/reports/** | 3 | ready |

Phases 1-3 share no file and run at once. Phase 4 is the one writer of the specs, the skill source and the generated
skill surfaces (hot files regenerated by `npm run build:skills`, never edited by hand). Capabilities: phases 1-4
`code:implement`, phase 5 `code:test`. Footprint overlap checked with `fgos resource-check --plan
plans/261201-0831-head-requests-keep-flags-and-reads-ask-nobody` (2026-12-01): accept, 5 units, 0 findings; waves 1: 1, 2, 3; 2: 4; 3: 5. `node scripts/plan-contract-check.mjs` passes.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. Refusing `--override` and `--account` from a head keeps the trust boundary where the standing order of
2026-11-30 11:01 put it; marking existing read rows `read: true` grants nothing new (it turns an `ask` into a
refusal). No new component, decision kind, grant or irreversible step.

### Split

Parallel phases by file boundary in one release: each phase is reversible by reverting its merge, and none touches
state outside its worktree before it lands.

## Owner questions

None. The one judgement call (refuse `--override` from heads rather than carry it) follows the existing standing
order of 2026-11-30 11:01 and is reported here, not asked.

## Risks and rollback

- **A head relied on a silently dropped flag.** After phase 1 a lead's `run ... --override X` is refused instead of
  running on the default pool. That is the intended change (it never did what was typed); the refusal text names the
  owner path. Proof: criterion 2.
- **Coordinator `tier` override.** `secretaryRunArgv` builds its own `--override {"tier":...}` from `tier`. Phase 1
  keeps that path unchanged and refuses a raw `--override` from coordinators too, so the two never meet.
- **`--sync` on a ticketed route.** The head route always returns a ticket. `--sync <ref>` is a run flag: the runner
  merges the ref into the unit's worktree first, and it requires `--writes`
  (`packages/execution/rust/src/run_request/mod.rs` lines 403-420), so carrying it does not make the route wait and
  the host run door keeps its own checks.
- **A read row marked wrongly.** Marking a mutating verb `read: true` would silence a real ask. Phase 2 marks only
  verbs whose host handler writes no state, and says for each in its report which handler it read.
- **Rollback.** Each phase is one branch; revert its merge commit on main. No data migration.
