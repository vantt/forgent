---
contract: plan-v1
title: "Tier 8 closes: admission sees parked phases and the standing order, the watcher wakes only when it should, the land door closes only what is done, the keeper and queue reach their targets, runner and work-state drop their small defects, and the T8 model rows and specs say what the code is"
description: "Step 9, tier 8, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of T8-delivery (supervision, runner, work-state, documentation, document-identity, write-door) that no other plan owns and that need no owner pick or live-only proof, re-checked on main 2026-12-04 at 2e7a1b9abf. Phases 1-8 and 10 share no file with running tier 7; phase 9 holds on tier-7 phase 3."
status: running
priority: P1
blockedBy: []
base: fab8640bf936d647b03d1c6e4b0960574b27f810
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-8.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-7.md
  - plans/standing-orders.md
  - p-qo6dsjzbfu
  - p-24daj7rjgg
  - p-tr2u3bdlce
  - p-du3gbevrs5
  - p-xpeg4jshiu
  - p-ogziciqtrb
  - p-eiach6wsc2
  - p-c34xgdfike
  - p-x27xexadzk
  - p-xdgjxoqluw
  - p-cufo443yoe
  - p-zhytdzq7x6
  - p-a5m3ezs4v4
  - p-nyqgn6nfwl
created: 2026-12-04
footprint:
  - plans/261204-0825-tier-8-delivery/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/**
  - core/config-standard/supervisor.yaml
  - core/config-schema/supervisor.schema.yaml
  - core/watcher/**
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - src/runner/work-compat.mjs
  - test/runner/work-unit-for.test.mjs
  - docs/platform/runner/spec.md
  - docs/platform/runner/subcomponents/h-2e032393add1/spec.md
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-lead/SKILL.md
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - test/architecture.test.mjs
  - docs/platform/supervision/spec.md
  - docs/platform/work-state/spec.md
  - docs/platform/documentation/subcomponents/document-identity/spec.md
  - docs/platform/documentation/subcomponents/write-door/spec.md
  - docs/platform/distillery/spec.md
  - src/state/frontier.mjs
  - plans/backlog/p-qo6dsjzbfu-*.md
  - plans/backlog/p-24daj7rjgg-*.md
  - plans/backlog/p-tr2u3bdlce-*.md
  - plans/backlog/p-du3gbevrs5-*.md
  - plans/backlog/p-xpeg4jshiu-*.md
  - plans/backlog/p-ogziciqtrb-*.md
  - plans/backlog/p-eiach6wsc2-*.md
  - plans/backlog/p-c34xgdfike-*.md
  - plans/backlog/p-hzs2roh4y3-*.md
  - plans/backlog/p-x27xexadzk-*.md
  - plans/backlog/p-xdgjxoqluw-*.md
  - plans/backlog/p-cufo443yoe-*.md
  - plans/backlog/p-zhytdzq7x6-*.md
  - plans/backlog/p-a5m3ezs4v4-*.md
  - plans/backlog/p-nyqgn6nfwl-*.md
  - plans/backlog/p-g7yn3j7q4x-*.md
  - plans/backlog/p-47dtc3qfi5-*.md
  - plans/backlog/p-u4gmg3dqfx-*.md
  - plans/backlog/p-pijh7txeft-*.md
  - plans/backlog/p-qvgaqip4tj-*.md
  - plans/backlog/p-po4nkcyzfq-*.md
  - plans/backlog/STR73-*.md
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/tests/portfolio_check.rs
  - src/session-host/head-request.mjs
  - src/session-host/head-plan.mjs
  - test/session-host/head-request.test.mjs
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/run-supervisor/contracts/head-request.v1.json
  - Cargo.lock
  - .agents/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - docs/platform/component-boundary.md
  - docs/platform/README.md
  - docs/platform/system-overview/spec.md
  - docs/platform/architecture-map.md
lead: head:lead-forgent-261204-0825-tier-8-3db8d
host: fg-server2-jdp2bv
---

# Tier 8 closes: the delivery layer admits, wakes, lands and reads what it should

This is step 9, tier 8, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-04,
with tier 6 done and tier 7 (`261204-0552`) running. Tier 8 is the stack value `T8-delivery`. The model now puts seven
components there: `supervision`, `runner`, `work-state`, `documentation`, `document-identity`, `write-door` and
`learning-docs-registry`. `scan-tier-8.md` was written when supervision was the only T8 component, so the
runner and work-state items come from `scan-tier-7.md` and the backlog, re-checked here. `learning-docs-registry` has
one T8 per-file exception (`src/report/knowledge-resolver.mjs`) and its rows go to tier 9 with that directory.

**Scope.** Every open backlog row whose fix site sits in a T8-owned file, crossed with both scans and the closing
reports of tiers 0-7, re-checked on main at `2e7a1b9abf` (2026-12-04) by three read-only scouts. Rows earlier tiers
handed to tier 8: p-qo6dsjzbfu and p-a5m3ezs4v4 (named by tiers 2-4 and the ops-blockers plan; every tier plan since
works around p-qo6dsjzbfu), p-g7yn3j7q4x part (2) and DF4's `work-compat.mjs:45` literal (tier 7), and
`work_source.rs:366` (tier 5). Option A of the standing order sends p-x27xexadzk (supervision) here; p-rx55njw5fq
(git) is tier 2's.

Rows this plan works on but does not close (each stays open with a named reason in the closing report, so they are
not in `source`, which the land door closes on plan done): p-g7yn3j7q4x (parts 1 and 3 are owner picks),
p-47dtc3qfi5 (a live release check, recorded at close if a release runs).

Rows closed with evidence at close, no code: p-u4gmg3dqfx (every plan carries a vocabulary status; one `fgos
supervisor plans` read confirms the unreadable count), STR73 (the skills it names are gone; superseded by
p-eiach6wsc2), p-po4nkcyzfq (no twin file left, `92a633d514`), p-pijh7txeft and p-qvgaqip4tj (overlap only warns since
`2b6d62f18f`; closed as stale unless phase 4 finds a real wrong warning).

Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-sejldapfcy (cargo test in the land gate), D3 (`CARGO_TARGET_DIR` hard-coded in `land.rs`) | both change the `land` gate config, a `protectedConfigPaths` key; owner pick |
| p-nqftk5hypy (confined land gates), p-k264v7n6an (periodic review socket and reads), p-xnu3jnds2u (Miu and supervisor powers) | grants or confinement policy; beyond the rule |
| p-5iq6tnsjdl (widen waits and rebases), p-kvqp2ih4mf (capacity-driven concurrency), p-u45wrvmnre (urgent yield), p-sdwybf7yre (failure ladder), p-r3qqgwtcai (merge queue), p-lfvyehvvx7 (rename the upper layer), p-bck5j3zmu5, p-lkzx3oygy4 (plan contract additions) | new mechanisms or undecided rules (RUL104); owner picks |
| D5 (two plan readers: `portfolio.rs` and `plan-contract-check.mjs`) | one door means a new native binding for the Node script; owner pick |
| p-bmrmckasdn ("attention queue" rename) | a text rename across the secretary's and supervisor's skills, `core/agents/secretary.yaml`, five agent-start-context goldens (T3) and the generated command manifest; no behaviour; listed for the owner to place |
| p-vxklimatrs (hourly periodic review fails) | disarm or keep is an owner pick, and the proof is live provider runs |
| p-52uy2agwoq (stabilize first), p-xwlnza4fsz (277 unreconciled rows), p-2qle2tjflb (HARDEN next round) | a standing order, a backlog-wide triage, a discussion first; not T8 code |
| p-rk25cfw4ct (`landRunnerItem` keeps its own landing path) | Node cannot reach the `land.rs` use case without a new binding; owner pick. Draft `261125-2137` also names `merge.mjs` |
| p-c6au2dlxpt (split runner by role), p-gd3rm7rbvw (fanout out of the checkout), wf-physical-rename, p-99592f2a (anti-loop and RUL29), p-nnbfsrxcss, p-bjmoxexuwi, ds-qwsd77h3dx (Iron Law levels), DF2 | owner picks, locked laws or new features |
| p-xzc4voe4zh (`loop.test.mjs` too slow) | splitting the file adds Node test files, which `test/node-files-baseline.txt` forbids; owner pick on the route |
| p-fgi5l7xhzn, p-ate7pcs23w, p-wqmjucpx44, p-vev2ruylen, p-z5swnbvzm2, p-qkrdwo5xj6, p-24dxhwq7zr, p-2jadgugfkp | fix site is unowned config, T2, T4 or T5, or the proof is live only |
| `operation-choice.mjs:196,198` uncapped run.json/result.json reads | no row yet; the closing report asks the secretary for one |
| work-state feature rows: STR69b, STR70b, STR71, STR62, STR27, STR36, p-28dd950c, p-ed6pdv7kgn, p-xnycgqbmkn, p-tnxbnqboeb, p-wgbzcazoak | the Work store is frozen as history (D-ADR0082 §6); each is a new feature or waits on the Work batch. STR70a is superseded by `02dd11f59b`; the owner confirms its close |
| `work_source.rs:366` `.unwrap_or("coding")` | the same choice as DF4's `DEFAULT_DOMAIN`, which tier 7 left to the owner |
| p-auqwzzpp4x (legacy gate-bypass file) | the code delete is S, but it waits for every repository holding only the legacy file to migrate (live, other machines) |
| p-ixrbglli5o item 6, plan `261127-1003` phase 5 status drift | owned by draft plan `261127-1003`; its phase 6 waits on retrospective items the frozen store will not make; owner pick |
| p-4vjneux6wv (`distill.mjs` url newline), DF6 ownership of `core/skills/distill/`, `docs/distillery/` | no component owns these since the distillery row was deleted (`a6b3605d22`); which row takes them is an owner pick. This plan only fixes the spec's stale pointers |
| plans `261117-1430` (superseded), `261020-1757` (stale running), leftover branches (`heads-stable-and-able/p07d`, `work-data-model/p06b`, `shape/*`, `any-agent-row-and-planner-claim/p02`, `h2-step2-core-write-door/p01`-`p06b`), open discussions done on main (ds-ah5r4zn2ab, ds-5gvfie2lge, ds-izwfo6f267, ds-xjmfky7ich, ds-jy5wi6oh3s) | step-0 cleanup, the supervisor's (`cleanup-list.md`); phase 3's branch deletion covers future landed branches only |

## Outcome

1. **Admission sees parked phases, ranks by the standing order and names its refusal.** A ready plan whose phase table
   holds a parked phase is admitted when nothing else holds it, and a real change to `plan.md` between read and publish
   still refuses `admission-plan-stale` (p-qo6dsjzbfu). At one priority, admission ranks by the origin-month rule of
   the 2026-11-30 10:05 standing order, read from one supervisor config key (p-24daj7rjgg). A failed admission
   publication records the item and the rule, not only the code (p-tr2u3bdlce part 1).
2. **The watcher wakes only when it should.** The unhandled-event fallback skips kinds whose action is not
   `wake-supervisor` (p-du3gbevrs5); a plan or discussion status commit makes the next tick a full one (p-xpeg4jshiu);
   `session-no-result` has a written rule (p-ogziciqtrb).
3. **The land door closes only what is done and deletes what it merged.** A plan close leaves a source row open when
   the row or plan says it stays open, or refuses and names the rows (p-eiach6wsc2); a landed, fully merged phase
   branch is deleted through the Git door, and an unmerged one is reported (p-c34xgdfike).
4. **The contract check reads acked questions and catches done sources.** It reads answered and acked questions
   through a call the host accepts and reports a failed read (p-hzs2roh4y3); a ready plan whose `source` cites a `done`
   row is flagged by name (p-tr2u3bdlce part 2).
5. **Runner drops its two small defects and its stale doc.** `buildPrompt` refuses by name instead of building
   `.claude/skills/null/SKILL.md` (p-g7yn3j7q4x part 2); the coding execute check reads the execute step's skill from
   the registry, not the literal `'fgos-coding-implement'` (DF4 at `work-compat.mjs:45`); the subcomponent spec's
   Open Gaps lose settled items (DF5).
6. **A freed lane opens the next planner; the lead skill is current.** On a `plan-done` or `lane-freed` wake the
   supervisor skill reads the newest standing order and starts the planner for the next unplanned step, at most two
   plans in total (p-x27xexadzk). The lead skill no longer says "rebase onto the trunk tip" (p-xdgjxoqluw F1); G7 is
   checked.
7. **The keeper reaches the right session, the queue pages, widens stop flooding main.** A reference with no mailbox
   target resolves to the owning session or skips with a reason, decided in the keeper, not in the wiring
   (p-cufo443yoe, scan D10); a refused send keeps its stdout code. `supervisor queue` pages, so a confined supervisor
   drains any queue (p-zhytdzq7x6). Repeated widens of one phase collapse into one main commit, or ride the phase's own
   land (p-a5m3ezs4v4).
8. **Clippy is clean on supervision.** `cargo clippy -p fgos-supervision -- -D warnings` is clean; CI already runs
   the workspace clippy with `-D warnings` and is the gate (p-nyqgn6nfwl).
9. **The T8 model rows say what the code is.** Supervision: `land.rs` carries the hexagon it has (it spawns `sh`), plan
   admission is named in `owns`, `mustNotOwn` no longer contradicts the land door, `scripts/plan-contract-check.mjs`
   and the uncovered supervision files under `core/` are owned as tier 7 settled for `core/`; work-state owns
   `docs/platform/work-state/` and its per-file hexagon tags match the code; documentation's reason no longer names a
   draft plan as active; the nine stale "path prefix did not cover" notes in `contracts.yaml` go.
10. **The T8 specs say what the code is.** Supervision spec: the missing hold code `lead-role-unavailable`, the two
    stale "(planned)" marks, and this plan's behaviours. Work-state spec: the store is frozen (D-ADR0082 §6).
    Document-identity and write-door header lines and the pkm version match main. The distillery spec points at the
    skill's source, not the projection. `frontier.mjs:238` names no missing file (DF3).

## Acceptance criteria

1. [core] `apps/fgos/tests/supervision_verbs.rs` has one owning test: a ready plan with a parked phase is admitted,
   and an edit between read and publish refuses `admission-plan-stale`. `packages/supervision/rust/tests/portfolio.rs`
   proves the origin-month order at one priority with the config default, and `tests/wake.rs` proves a failed
   publication records the item and the rule. `cargo test -p fgos-supervision` and `cargo test -p fgos --test
   supervision_verbs` pass.
2. [core] `tests/watcher.rs` drives an unhandled `session-idle` row with action `none` and shows no wake, and a true
   idle lead still reaches the supervisor (checked with p-4uqiyjwrtd's case); another case shows a plan status commit
   makes the next tick full while the idle interval holds when nothing changed. The `session-no-result` rule is written
   in its definition file or the watcher README.
3. [debt-ok] The 24-hour re-measure of `session-idle` wakes (p-du3gbevrs5) and the `session-no-result` count
   (p-ogziciqtrb). Debt-ok: both need the release carrying phase 2 activated and a day of live wakes; the closing report
   records them or names the wait as debt.
4. [core] `tests/land.rs` shows a plan close leaving a row open that the plan marks as staying open (or refusing and
   naming it), and deleting a fully merged phase branch while reporting an unmerged one; `cargo test -p
   fgos-supervision --test land` passes.
5. [core] `test/scripts/plan-contract-check.test.mjs` shows a ready plan citing a done row is flagged by name (the
   acked-question read, p-hzs2roh4y3, moved to tier 9 by owner q-jtbidjexpx A); `node --test
   test/scripts/plan-contract-check.test.mjs` passes.
6. [core] `test/runner/work-unit-for.test.mjs` shows a step with no skill refused by name and the coding execute
   capability chosen from the registry; `rg -n "'fgos-coding-implement'" src/runner/work-compat.mjs` finds nothing;
   `node --test test/runner/work-unit-for.test.mjs test/runner/spawn-worker.test.mjs` passes.
7. [core] `core/skills/fgos-supervisor/SKILL.md` names the lane-freed step (read the newest standing order, start the
   planner for the next unplanned step through the existing verb, at most two plans); `core/skills/fgos-lead/SKILL.md`
   has no "rebase onto the trunk tip"; the report records G7's state. `npm test` render checks for skills pass.
8. [debt-ok] A live lane free that opens the next planner with no human push (p-x27xexadzk). Debt-ok: it needs a real
   plan-done with an unplanned next step after the release is activated; the closing report names the first one or the
   wait.
9. [core] `tests/keeper.rs` shows a run-id reference resolving to its lead or skipping with a named reason without
   raising `needs-judgement`, and a refused send keeping its stdout code; the run-id-to-session decision is in
   `packages/supervision/rust/src/`, not in `wiring/supervision.rs`. `tests/queue.rs` or `supervision_verbs.rs` shows
   a queue larger than one reply read in pages to the end. A test shows two widens of one phase produce one main
   commit (or none until the phase lands).
10. [debt-ok] The next main-notes-outrun-code hour shows widen commits no longer the largest note kind, and the
    closing report answers whether planners under-trace footprints (p-a5m3ezs4v4). Debt-ok: it is measured on live
    main traffic after activation.
11. [core] `cargo clippy -p fgos-supervision --all-targets -- -D warnings` is clean on the merged tree; CI's
    workspace step (`.github/workflows/ci.yml:415`, `--workspace --all-targets -D warnings`) is the gate that keeps it
    so (no land gate change).
12. [core] `components.yaml`, `contracts.yaml` as in Outcome 9; `node --test test/architecture.test.mjs
    test/scripts/doc-health.test.mjs` passes with no violation in T8 paths.
13. [core] The specs as in Outcome 10; `node --test test/scripts/doc-health.test.mjs` passes; `rg -n 'entropy.mjs'
    src/state/frontier.mjs` finds nothing.
14. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report;
    the closed-with-evidence rows above are closed with their evidence. `npm test` and `cargo test --workspace` are
    green on the merged tree (`fgos release check --worktree <integration worktree>`).

## Non-goals

- Every item in the table above.
- New Node files. `test/node-files-baseline.txt` only shrinks.
- Any change to the `land` gate config or another `protectedConfigPaths` key, any grant, any confinement change.
- New supervision mechanisms (waits, capacity gates, merge queues, yield). p-x27xexadzk is a skill rule over the
  wakes that already exist, not a new keeper mechanism.
- Changing the hexagon rule (report-only by `q-rvwbfgqkyh` A).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Origin-month admission order | supervision | survivor: `order` in `portfolio.rs`; the rule's floor is one key in `core/config-standard/supervisor.yaml`; retired: the priority lowering workaround described in the standing order |
| Parked-aware admission compare | supervision | survivor: `attach_parked` (`portfolio.rs`); retired: the bare `read_plan` compare in `wiring/supervision.rs` |
| Keeper wake-target resolution | supervision | survivor: the keeper decides (spec says so); retired: `successor` deciding in `wiring/supervision.rs` |
| Merged branch deletion | supervision | survivor: the Git door `delete_ref` (`packages/git/rust/src/refs.rs`); nothing new in git |
| Lane-freed planner start | supervision | survivor: the existing `lane-freed`/`plan-done` wakes and the planner start verb; added: one skill rule |
| Null skill refusal, registry-read execute skill | runner | survivor: `skillForStep` and the domain registry; retired: the `'fgos-coding-implement'` literal |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Admission sees parked phases, ranks by the standing order, names its refusal](phase-01-admission.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/wake.rs, core/config-standard/supervisor.yaml, core/config-schema/supervisor.schema.yaml, `apps/fgos/src/wiring/session_write_publish.rs`, `apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/tests/portfolio_check.rs` | 1 | done |
| 2 | [The watcher wakes only when it should](phase-02-watcher-wakes.md) | - | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, core/watcher/** | 1 | done |
| 3 | [The land door closes only what is done and deletes what it merged](phase-03-land-close-and-branches.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs | 1 | done |
| 4 | [The contract check reads acked questions and catches done sources](phase-04-contract-check.md) | - | scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs | 1 | done |
| 5 | [Runner drops its two small defects and its stale doc](phase-05-runner-small-defects.md) | - | src/runner/work-compat.mjs, test/runner/work-unit-for.test.mjs, docs/platform/runner/subcomponents/h-2e032393add1/spec.md, docs/platform/runner/spec.md | 1 | done |
| 6 | [A freed lane opens the next planner; the lead skill is current](phase-06-supervisor-and-lead-skills.md) | - | core/skills/fgos-supervisor/SKILL.md, core/skills/fgos-lead/SKILL.md | 1 | done |
| 7 | [The keeper reaches the right session, the queue pages, widens stop flooding main](phase-07-keeper-queue-widen.md) | 1 | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/supervision/rust/src/keeper.rs, packages/supervision/rust/src/queue.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/tests/keeper.rs, packages/supervision/rust/tests/queue.rs, packages/supervision/rust/tests/portfolio.rs, `src/session-host/head-request.mjs`, `src/session-host/head-plan.mjs`, `test/session-host/head-request.test.mjs`, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json`, `packages/host-runtime/contracts/command-routes.json`, `packages/run-supervisor/contracts/head-request.v1.json`, `Cargo.lock` | 2 | done |
| 8 | [Clippy is clean on supervision](phase-08-supervision-clippy.md) | 1, 2, 3, 7 | packages/supervision/rust/** | 3 | done |
| 9 | [The T8 model rows say what the code is](phase-09-model-rows.md) | 1, 2, 3, 4, 5, 6, 7, 8 | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, test/architecture.test.mjs | 4 | done |
| 10 | [The T8 specs say what the code is](phase-10-specs.md) | 1, 2, 3, 4, 5, 6, 7, 8 | docs/platform/supervision/spec.md, docs/platform/work-state/spec.md, docs/platform/documentation/subcomponents/document-identity/spec.md, docs/platform/documentation/subcomponents/write-door/spec.md, docs/platform/distillery/spec.md, src/state/frontier.mjs, `.agents/skills/fgos-supervisor/SKILL.md`, `plugins/fgOS/skills/fgos-supervisor/SKILL.md` | 4 | done |
| 11 | [Integrate, gate, close the rows](phase-11-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 | plans/261204-0825-tier-8-delivery/reports/**, plans/backlog/p-qo6dsjzbfu-*.md, plans/backlog/p-24daj7rjgg-*.md, plans/backlog/p-tr2u3bdlce-*.md, plans/backlog/p-du3gbevrs5-*.md, plans/backlog/p-xpeg4jshiu-*.md, plans/backlog/p-ogziciqtrb-*.md, plans/backlog/p-eiach6wsc2-*.md, plans/backlog/p-c34xgdfike-*.md, plans/backlog/p-hzs2roh4y3-*.md, plans/backlog/p-x27xexadzk-*.md, plans/backlog/p-xdgjxoqluw-*.md, plans/backlog/p-cufo443yoe-*.md, plans/backlog/p-zhytdzq7x6-*.md, plans/backlog/p-a5m3ezs4v4-*.md, plans/backlog/p-nyqgn6nfwl-*.md, plans/backlog/p-g7yn3j7q4x-*.md, plans/backlog/p-47dtc3qfi5-*.md, plans/backlog/p-u4gmg3dqfx-*.md, plans/backlog/p-pijh7txeft-*.md, plans/backlog/p-qvgaqip4tj-*.md, plans/backlog/p-po4nkcyzfq-*.md, plans/backlog/STR73-*.md, `docs/platform/component-boundary.md`, `docs/platform/README.md`, `docs/platform/system-overview/spec.md`, `docs/platform/architecture-map.md` | 5 | parked |

Phases 1-6 share no file and may run at once. Phase 7 follows phase 1 (both write `wiring/supervision.rs`,
`portfolio.rs` and `supervision_verbs.rs`). Phase 8 runs after every phase that writes supervision Rust. Phases 9 and
10 describe the final code. Waves state only what may run together; the lead starts no more phases at once than the
machine's capacity allows (one release gate per machine). Capabilities: phases 1-10 `code:implement`, phase 11
`code:test`. Land phase 3 early if the lead can: the plan's own close (phase 11) runs through the land door, and the
fixed close applies only once a release carrying it is activated (see Risks).

**Dependence on tier 7 (`261204-0552`).** Phases 1-8 and 10 do not depend on it: no tier-7 phase writes supervision,
runner, work-state or documentation files, the skills named here, or the contract check. Phase 5 reads the domain
registry through its existing functions; tier 7 changes only that file's model row and tests. So the supervisor may
admit this plan into the second slot while tier 7 runs. Phase 9 holds, written as `draft` with a Hold line (not
parked, p-qo6dsjzbfu): it shares `components.yaml`, `contracts.yaml` and `test/architecture.test.mjs` with tier-7 phase
3, and it follows tier 7's answer on whether `core/` paths count. It lifts once tier-7 phase 3 has landed. Phase 11
closes the tier only after it, so tier 8 is checked after tier 7's code lands (D4). The running late-rows plan
`261203-1922` shares no file with this plan.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261204-0825-tier-8-delivery` and `fgos resource-check
--plan plans/261204-0825-tier-8-delivery`.

Prior art reused: `attach_parked` and the parked reader in `portfolio.rs`; the admission-plan-stale check; the
watcher's action table; `close_cited_items_in` in `land.rs`; the Git door `delete_ref`; the existing `lane-freed` and
`plan-done` wakes; `skillForStep` and the domain registry; the CI clippy step (`ci.yml:414-415`). Missing and added:
one supervisor config key for the origin-month floor, one skill rule, and paging on one read verb.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change, no new component, no `protectedConfigPaths` key: `supervisor` and
`watcher` are not protected (`packages/session-host/contracts/head-permissions.v1.json:11` lists `land`, which this
plan does not touch). The new supervisor key goes through `core/config-standard` and `core/config-schema`. Branch
deletion deletes only branches fully merged into main and reports the rest, as the row's Done-when says, so it needs
no owner question. Every step reverts with its merge.

### Split

Parallel phases by file boundary, landed as one plan. The model phase holds on a named tier-7 landing rather than
blocking the plan. Each phase is internal code and text with no state outside the repository, except phase 3's branch
deletion, whose reverse path is that a deleted branch was fully merged (its commits are on main) and can be recreated
from its tip, which the land door logs. The reverse path of every other phase is a revert of its merge.

## Owner questions

None asked here. The closing report lists for the owner, with reason and benefit (RUL104): p-sejldapfcy and D3 (land
gate config), p-nqftk5hypy, p-k264v7n6an, p-xnu3jnds2u (grants and confinement), p-5iq6tnsjdl, p-kvqp2ih4mf,
p-u45wrvmnre, p-sdwybf7yre, p-r3qqgwtcai, D5, p-bmrmckasdn, p-vxklimatrs, p-rk25cfw4ct, p-xzc4voe4zh, p-c6au2dlxpt,
p-g7yn3j7q4x parts 1 and 3, DF4's `DEFAULT_DOMAIN` with `work_source.rs:366`, STR70a's close, p-ixrbglli5o item 6,
and the owner of `core/skills/distill/` (DF6, p-4vjneux6wv).

## Risks and rollback

- **The plan's own close runs through today's land door.** Until a release carrying phase 3 is activated, a plan close
  marks every `source` row done. So `source` lists only rows this plan expects to close; rows it keeps open
  (p-g7yn3j7q4x, p-47dtc3qfi5) are cited in the body only. If a debt-ok remainder keeps a source row open, the lead
  reopens that row in the same land and names it.
- **Admission order change admits a different plan first.** The default floor reproduces the 2026-11-30 10:05 order;
  the test pins it. Changing the floor is a config edit, not code.
- **The watcher stops waking for a real idle lead.** Criterion 2 checks p-4uqiyjwrtd's case in the same test.
- **Branch deletion deletes work.** Only branches whose tip is on main are deleted; the test shows an unmerged branch
  reported, not deleted.
- **Clippy fixes change behaviour.** Phase 8 runs after the code phases and changes no assertion; `cargo test -p
  fgos-supervision` must stay green.
- **Held phase.** If tier 7 stalls, phases 1-8 and 10 still land; phase 9 waits and the closing report names the wait.
  Nothing is half-done on main.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
