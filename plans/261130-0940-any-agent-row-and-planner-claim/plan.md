---
contract: plan-v1
title: "Any head creates its own backlog row through one door; a settled discussion's planner is claimed on origin before it starts"
description: "fgos backlog add, granted to every head, creates one backlog row end to end (caps, near-duplicate check, minted id, createdBy from the caller's Identity, one paths land). session start planner first lands planner and host into the settled discussion's frontmatter, through the same reach-origin-or-undo publish admission uses, so one machine plans one topic."
status: running
priority: P1
blockedBy: []
base: de6c8e3b1e9421733c4ecfd620eade5badebcd9f
source:
  - plans/discussions/ds-ftk574w4tc-any-agent-row-and-planner-claim/DISCUSSION.md
  - p-f75u7xnkp5
  - p-w2ixr4lyqh
created: 2026-11-30
footprint:
  - plans/261130-0940-any-agent-row-and-planner-claim/**
  - packages/agent-context-engine/rust/src/store.rs
  - packages/agent-context-engine/rust/src/check.rs
  - packages/agent-context-engine/rust/tests/**
  - apps/fgos/src/wiring/context_engine.rs
  - apps/fgos/src/wiring/context_engine/**
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/rust/tests/discussion_source.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/supervision_verbs.rs
  - src/session-host/head-start.mjs
  - test/session-host/head-start.test.mjs
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/tests/portfolio_check.rs
  - apps/fgos/tests/backlog_add.rs
  - packages/portfolio/contracts/backlog-item.schema.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-route-annotations.json
  - packages/host-runtime/rust/src/catalog.rs
  - src/cli/command-registry.mjs
  - test/rust-host/command-routes.test.mjs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - docs/platform/supervision/spec.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-secretary/SKILL.md
  - core/skills/fgos-lead/SKILL.md
  - core/skills/fgos-shaping/SKILL.md
  - domains/coding/skills/fgos-coding-planning/SKILL.md
  - domains/coding/skills/fgos-coding-shaping/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - changelog.d/261130-0940-backlog-add-door.md
  - changelog.d/261130-0940-planner-claim-on-origin.md
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/forwarder.rs
  - test/cli/subcommand-flag-drift.test.mjs
  - test/rust-host/vectors/envelope/version.json
  - test/session-host/head-request.test.mjs
  - packages/execution/contracts/confinement-request/request.v1.json
lead: head:lead-forgent-261130-0940-any-ag-a3fb6
host: fg-server2-jdp2bv
---

# Any head creates its own backlog row through one door; a settled discussion's planner is claimed on origin before it starts

Answers the settled discussion `ds-ftk574w4tc` (decisions D1-D8, owner answer A to q-qohzndl7cb). Two independent
tasks share one plan because they share the verb wiring files (`apps/fgos/src/main.rs` and the command route
contracts) and the paths-land publisher in `apps/fgos/src/wiring/`; splitting them into two plans would make those
hot files collide at land instead of being ordered here. No `host`: neither the discussion nor the owner names a
machine (D8 and the planning skill's rule), so any machine may admit it.

## Outcome

1. Every head (secretary, supervisor, lead, planner, shaper and any later persona) records a backlog row itself with
   `fgos backlog add --input <file|->`, with no mail to the secretary. The host caps and checks the text, refuses a
   near duplicate by naming the open row to extend, mints the id with `fgos identity mint backlog`, writes the file
   through the existing `create_item` with `status: proposed`, `created` = today (UTC) and `createdBy` = the caller's
   Identity (role and handle), and lands that one file with the paths land, which regenerates `plans/backlog.md` in
   the same commit (D1-D5). Supervisor and secretary create rows through the same door; their `session write` on
   `plans/backlog/*` stays for edits (D2).
2. `fgos session start planner` for a settled discussion first lands `planner: <head name>` and `host: <machine id>`
   into that discussion's frontmatter, through the same reach-origin-or-undo publish admission uses. A discussion
   claimed by another machine gets no planner here and answers `held-other-machine:<host>`; a gone planner's claim is
   never taken over (D6, D7). The plan the planner writes does not inherit that host (D8).

## Acceptance criteria

Row door (`#task-backlog-add`):

1. [core] `fgos backlog add` exists as one `head` row in `packages/session-host/contracts/head-permissions.v1.json`
   (every persona inherits it) and creates, checks and lands one row file; `plans/backlog.md` changes in the same
   commit; `create_item` no longer defaults `created` to a fixed date (`cargo test -p fgos --test backlog_add`,
   `cargo test -p fgos --test portfolio_check`, `cargo test -p fgos-session-host --test permissions`).
2. [core] Refusals, each with its own code: a missing or empty section (`section-missing`), over-cap text
   (`text-over-cap`), a status other than `proposed` (`status-not-proposed`), P0 from anyone but the secretary
   (`priority-owner-only`), a near duplicate naming the row (`near-duplicate`); with the search unavailable the row
   is created and the answer carries `dup-check-skipped` (`cargo test -p fgos --test backlog_add`,
   `cargo test -p fgos-agent-context-engine`).
3. [core] `createdBy` comes from the caller's Identity, never from the input text (a `createdBy` key in the input is
   dropped); the text never reaches a shell (`cargo test -p fgos --test backlog_add`).
4. [core] A confined head (a shaper persona) creates a row through its request socket without the secretary
   (`cargo test -p fgos-run-supervisor --test head_request`).
5. [core] `core/skills/fgos-supervisor/SKILL.md` and `core/skills/fgos-secretary/SKILL.md` create new rows with
   `fgos backlog add` and keep `session write` only for edits (read the two files; `npm run build:skills` leaves no
   diff).
6. [debt-ok] The secretary, supervisor, lead, planner and shaper skills say "open your own row with `fgos backlog
   add`; mail only for a row that needs the owner's own wording" (read the skill files).
7. [core] `docs/platform/supervision/spec.md` states the door (verb, caps, refusal codes, `createdBy`,
   `dup-check-skipped`); `changelog.d/261130-0940-backlog-add-door.md` exists (read the files).

Planner claim (`#task-planner-claim`):

8. [core] Before the planner session is placed, `fgos session start planner` for a settled discussion lands one paths
   commit writing `planner` and `host` into the discussion's frontmatter; that commit reaches origin or is undone and
   the bytes restored (`cargo test -p fgos --test supervision_verbs`, `node --test test/session-host/head-start.test.mjs`).
9. [core] Two clones of one bare remote starting the planner of the same settled discussion end with one claim on
   origin and one planner start; the loser reads the winner's host (`cargo test -p fgos --test supervision_verbs`).
10. [core] A discussion claimed by another machine is never given a planner here and answers
    `held-other-machine:<host>`; a claim whose planner is gone is not taken over (`cargo test -p fgos --test
    supervision_verbs`, `node --test test/session-host/head-start.test.mjs`).
11. [core] The discussion source still reads `settled` after the claim commit: no flip and no second
    `discussion-settled` record (`cargo test -p fgos-supervision --test discussion_source`).
12. [debt-ok] The supervisor skill's "Settled discussion" section and `docs/platform/supervision/spec.md` section 1.2
    state the claim; `changelog.d/261130-0940-planner-claim-on-origin.md` exists (read the files).

Whole plan:

13. [core] `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
    <integration worktree>`).

## Non-goals

- Editing or closing rows through the new door; that stays `session write` for the supervisor and secretary.
- Rows from unit workers: RUL45 discovery reports stay their path.
- An agent raising a row above P1 (only the secretary, relaying the owner, may write P0).
- The plan inheriting the planning machine as its `host`; admission stays as plan 261127-1535 decided (D8).
- Taking over a gone planner's claim automatically; a person changes `host` by hand (D7).
- A new lock or a new push mechanism (L10, RUL104): both doors reuse the paths land publisher and its undo.

## Authority map

`fgos authority locate` answered `portfolio/backlog-item.schema.v1` (contract, score 4) for the row file,
`session-host/head-permissions.v1` for the grant, and `supervision` / `admission` (component, 3001) for the claim.
As plan 261127-1535 recorded, the `admission` row is documentation admission, so plan and planner placement is read
as `supervision`. The near-duplicate search sentence returned no owning row above noise; the search engine is the
context engine's (`agent-context-engine/rule-unit.v1` and its crate), extended here, not copied.

| New thing | Model row | Note |
|---|---|---|
| Verb `fgos backlog add` (host verb, creates one row) | portfolio/backlog-item.schema.v1 | wired in `apps/fgos/src/wiring/portfolio.rs` around the existing `create_item`; no new component |
| Optional `createdBy` key on a backlog row | portfolio/backlog-item.schema.v1 | additive optional property; the schema already allows extra keys |
| `backlog add` row in the base `head` persona | session-host/head-permissions.v1 | the only grant change (discussion constraint) |
| Near-duplicate search over open backlog rows | agent-context-engine/rule-unit.v1 | survivor: the rule writer's `nearest` and `check_nearest`; retired: none. The search is generalised to a named corpus, the rule path keeps working through it |
| Planner claim (`planner`, `host` in a settled discussion's frontmatter) | supervision | extends `portfolio/discussion.schema.v1` frontmatter with two optional keys |
| Shared "edit frontmatter, publish, restore on refusal, catch up" publish step | supervision | survivor: `HostAdmission::admit` in `apps/fgos/src/wiring/supervision.rs`; retired: its inline copy, moved into one helper both claims call |
| Refusal `held-other-machine:<host>` on a planner start | supervision | reuses admission's reason code family; no new mechanism |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Near-duplicate search over backlog rows](phase-01-near-duplicate-search-over-backlog-rows.md) | - | packages/agent-context-engine/rust/src/store.rs, packages/agent-context-engine/rust/src/check.rs, packages/agent-context-engine/rust/tests/**, apps/fgos/src/wiring/context_engine.rs, apps/fgos/src/wiring/context_engine/** | 1 | done |
| 2 | [Planner claim on origin](phase-02-planner-claim-on-origin.md) | - | packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/discussion_source.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/supervision_verbs.rs, src/session-host/head-start.mjs, test/session-host/head-start.test.mjs, apps/fgos/src/main.rs | 1 | done |
| 3 | [The backlog add door](phase-03-the-backlog-add-door.md) | 1, 2 | apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/tests/portfolio_check.rs, apps/fgos/tests/backlog_add.rs, packages/portfolio/contracts/backlog-item.schema.v1.json, apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-route-annotations.json, packages/host-runtime/rust/src/catalog.rs, src/cli/command-registry.mjs, test/rust-host/command-routes.test.mjs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/run-supervisor/rust/tests/head_request.rs, `packages/run-supervisor/rust/src/head_request.rs`, `packages/session-host/rust/src/forwarder.rs`, `packages/session-host/rust/tests/forwarder.rs` | 2 | done |
| 4 | [Doctrine: spec, skills, changelog](phase-04-doctrine-spec-skills-changelog.md) | 2, 3 | docs/platform/supervision/spec.md, core/skills/fgos-supervisor/SKILL.md, core/skills/fgos-secretary/SKILL.md, core/skills/fgos-lead/SKILL.md, core/skills/fgos-shaping/SKILL.md, domains/coding/skills/fgos-coding-planning/SKILL.md, domains/coding/skills/fgos-coding-shaping/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, changelog.d/261130-0940-backlog-add-door.md, changelog.d/261130-0940-planner-claim-on-origin.md | 3 | parked |
| 5 | [Integrate and gate](phase-05-integrate-and-gate.md) | 1, 2, 3, 4 | plans/261130-0940-any-agent-row-and-planner-claim/reports/**, `test/cli/subcommand-flag-drift.test.mjs`, `test/rust-host/vectors/envelope/version.json`, `test/session-host/head-request.test.mjs`, `packages/execution/contracts/confinement-request/request.v1.json` | 4 | parked |

Phases 1 and 2 share no file and run at once. Phase 3 waits for phase 1 (it calls the generalised search) and for
phase 2 (both write `apps/fgos/src/main.rs`, and phase 3 calls the publish helper phase 2 extracts). Phase 4 is the
one writer of the skill sources and the generated skill surfaces (`.agents/skills/**`, `plugins/fgOS/skills/**`,
`.claude/skills/**`, hot files regenerated by `npm run build:skills`, never edited by hand). Capabilities: phases 1-3
`code:implement`, phase 4 `code:implement` (doctrine), phase 5 `code:test`. Footprint overlap checked with
`fgos resource-check --plan plans/261130-0940-any-agent-row-and-planner-claim`: same-wave pairs are disjoint.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. The only grant change (one `head` row) and the two optional frontmatter keys were approved with the shape
(owner A on q-qohzndl7cb); no new component, decision kind, trust boundary beyond that row, or irreversible step.

### Split

Parallel phases by file boundary (1 and 2 at once, 3 after both because of `main.rs` and the shared publish helper),
one release: every step is reversible by reverting its merge, and no step touches state outside the worktree before
it lands.

## Owner questions

None. The shape, the marks and the unavailable-search behaviour were answered A on q-qohzndl7cb (2026-11-29).

## Risks and rollback

- **The search index is rule-shaped (phase 1).** `RuleIndex::nearest` maps pkm tree paths to rule ids through a
  `RuleFile` corpus and asks by note, not by text, because a text query is rescored (best hit 1.0). A new row has no
  note yet. Proof point: phase 1 asks by note after writing the candidate row to its final path inside the main
  checkout, before any commit, and removes it on refusal; if pkm cannot index `plans/backlog` beside the rule roots,
  the phase opens the store over the backlog root through the same `open`, and says which in its report. A text
  query with the rule threshold is rejected (the scores are not comparable).
- **Threshold carried over (D5).** The rule threshold (`audit.implicit.min`) was measured on rule text. Rows are
  longer; a false `near-duplicate` blocks a real row. The refusal names the row, so the caller extends it; the
  phase-5 report records the scores seen on the live backlog so a later change can tune it with evidence.
- **Claim inside `session start` (phase 2).** Putting the claim in the start verb makes it one door that the
  supervisor, the secretary and a person all pass; the cost is that a start of a planner for a discussion not yet on
  origin now needs the network. A start without network is refused with the paths land's own code, never started
  unclaimed.
- **Planner rotation.** A successor of the same planner on the same machine finds `host` equal to this machine and
  `planner` equal to its own name: no commit, the start goes on. Proof in phase 2's tests.
- **Rollback.** Each phase is one branch; revert its merge commit on main. Reverting phase 2 leaves `planner`/`host`
  keys in discussion frontmatter, which the old reader ignores. Reverting phase 3 removes the verb and the grant row
  together; rows already created stay valid files (`createdBy` is an optional key).
