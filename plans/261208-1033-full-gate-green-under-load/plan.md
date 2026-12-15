---
contract: plan-v1
title: "A full gate that is green in one run: fix or bound every test that fails only under full-suite load, a clean gate environment, cheap refusals before the gate, and a lead close step that makes a branch land-ready"
status: done
priority: P1
blockedBy: []
base: 567e1765023955ad8b03d8f23cc4695d316a1bf3
keepOpen:
  - p-lkankv25yz
  - p-gjurdvd6a7
source:
  - p-llul5d2tzw
  - p-uasaspfcmd
  - p-r6xet7742u
  - p-zeudjtunww
  - p-3s3x2sjk7e
  - p-xzc4voe4zh
  - p-lkankv25yz
  - p-k4tf5aerpc
  - p-wwegrs5c6e
  - p-vqwpkam4be
  - p-5d2e1c9a
  - p-ancvomg2vt
  - p-oltzcvhioi
  - p-gjurdvd6a7
  - p-xwlnza4fsz
  - plans/reports/scan-261208-0930-stability-sweep.md
created: 2026-12-08
footprint:
  - plans/261208-1033-full-gate-green-under-load/**
  - test/runner/loop.test.mjs
  - test/runner/loop-worker-fixture.helper.mjs
  - test/runner/loop/**
  - test/holder-lock/**
  - packages/holder-lock/rust/**
  - test/scripts/mailbox-live-confined.test.mjs
  - apps/fgos/tests/mailbox_routes.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/execution/engine/src/confinement/**
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/rust/tests/gate_*.rs
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/worktree.rs
  - docs/platform/run-supervisor/spec.md
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land*.rs
  - docs/platform/supervision/spec.md
  - test/rust-host/fgctl-upgrade.test.mjs
  - test/rust-host/fgctl-init-download-sources.test.mjs
  - test/rust-host/fgctl-init.test.mjs
  - test/runner/dispatch.test.mjs
  - packages/execution/engine/src/unit_run/**
  - packages/execution/engine/tests/unit_run.rs
  - core/skills/fgos-lead/**
  - docs/history/backlog-execution-reconciliation/RECONCILIATION.md
  - changelog.d/261208-1033-full-gate-green-under-load.md
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/dispatch_subs/tests.rs
  - domains/coding/AGENTS.md
  - .agents/skills/fgos-lead/SKILL.md
  - plugins/fgOS/skills/fgos-lead/SKILL.md
  - .fgos/config.yaml
  - apps/fgos/src/wiring/unit_run_host/mod.rs
  - apps/fgos/src/wiring/unit_run_host/tests/mod.rs
  - apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs
  - .fgos/config.yaml
  - packages/process/rust/src/platform/linux.rs
  - packages/git/contracts/mutation-census.v1.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
lead: head:lead-forgent-261208-1033-full-g-42050
host: fg-server2-jdp2bv
---

# A full gate that is green in one run

Group G1 of `plans/reports/scan-261208-0930-stability-sweep.md` (trustworthy, fast full gate), assigned to this
planner by the supervisor on the owner's order of 2026-12-08 (mail 889be8c7313d379e): the bound row p-llul5d2tzw,
the three new P1 rows p-uasaspfcmd, p-r6xet7742u and p-zeudjtunww, and the G1 rows of the sweep. Plan
261207-1719 (the umbrella) left out p-3s3x2sjk7e and p-xzc4voe4zh and has landed on main (supervisor mail
b97a45461d901738 asks to close it); this plan absorbs both rows rather than widening a finished plan.

## Evidence this plan starts from

Read 2026-12-08 from the release logs on fg-server2 (`.fgos/runtime/head-tickets/<head>/<ticket>.log`, machine-local)
and the source at `base`:

| Failure under load | Seen in | Owning row | Phase |
|---|---|---|---|
| `test/runner/loop.test.mjs` SIGKILLed at 600 s (603 s, 602 s), 72 of 94 cases reported; leaves 60-90 `fgos-loop-test-*` temp dirs each time (the "temp-dir leak ERROR") | supervisor c-3840904, c-4157250; lead 1853 c-1180 | p-xzc4voe4zh, p-llul5d2tzw | 1 |
| loop.test.mjs:2204 driver-loop scout case fails `event-store-io: Git: git-spawn-failed` after 26.8 s (npm 2497/2498) | lead 1853 c-9788 | p-lkankv25yz, p-llul5d2tzw | 1 |
| `packages/holder-lock/rust/tests/multiprocess.rs:166` "round 13: acquired while the gate ... was still alive" | lead 1853 c-9788 | p-llul5d2tzw | 2 |
| holder-lock borrow cases with `killWaitMs: 2000` (npm 1513) | supervisor mail b97a45461d901738 (fg-server log) | p-llul5d2tzw | 2 |
| `mailbox-live-confined.test.mjs:292` "ending a confined run leaves no process" left pid 1183728 (npm 3723/3693; 3893 on fg-server) | supervisor c-3840904, lead 1853 c-1180 | p-vqwpkam4be, p-llul5d2tzw | 3 |
| two-head pair case in the same file | PR run 43736170525 | p-wwegrs5c6e | 3 |
| cargo `an_interrupt_of_the_host_ends_the_bridge_child_and_everything_it_started` (`apps/fgos/tests/cli_tests.rs:3746`) and `mailbox_routes.rs` cases failing `ssh-keygen-missing` | supervisor mail (fg-server) | p-llul5d2tzw | 3 |
| `apps/fgos/tests/questions_head.rs:983` EventStoreLockTimeout; run-test-canary / run-tests real-run cases | tier-2 closing report | p-lkankv25yz | 3 (questions_head), 1 (re-measure the rest) |
| `fgos worktree create` marks the 13 tracked `.fgos` files skip-worktree and strips them (`packages/git/rust/src/worktree.rs:995-1014`); a gate run in such a worktree sees them missing | supervisor mail | p-uasaspfcmd | 4 |
| a `CLAUDE_CONFIG_DIR` inherited from the calling session breaks `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node`; the head-request child inherits `cfg.env` and removes only `CLAUDE_PROJECT_DIR` and three fgOS names (`head_request.rs:4489-4509`) | supervisor mail | p-uasaspfcmd | 4 |
| the gate seat refuses `gate-lane-busy` after 1800 s without naming its holder | events 0753f9a9125d6d80, ed95a311ddce83b7 | p-oltzcvhioi | 4 |
| `land --test x.rs` fed to node (`ERR_UNKNOWN_FILE_EXTENSION`) after a full cycle; `{tests}` is substituted unchecked (`packages/supervision/rust/src/land.rs:1604`) | supervisor mail | p-r6xet7742u | 5 |
| `fgctl-upgrade.test.mjs:716` gc case fails on an unreadable unrelated process in the real `/proc` scan | p-k4tf5aerpc row | p-k4tf5aerpc | 6 |
| 17 fgctl fixture cases fail under umask 002; dispatch test reads machine config | p-5d2e1c9a row (measured 2026-10-22, not re-run) | p-5d2e1c9a | 6 |
| a writer unit settled pass and committed an unparsable `.mjs` | p-ancvomg2vt row | p-ancvomg2vt | 7 |
| every fg-server branch needed merge main, census regeneration (conflict each time) and `cargo fmt` before land | supervisor mail | p-zeudjtunww | 8 |
| `scripts/check-backlog-reconciliation.mjs` red: 226 problems today (211 rows with no section, 15 sections whose row is no longer proposed) | run 2026-12-08 at `base` | p-xwlnza4fsz | 9 |
| merge-gate no-wait 5 s bound | c-1384952 | p-3s3x2sjk7e | already fixed by fa5fe80ec3 (2026-12-07 23:02, after that run); phase 10 confirms and closes |

## Outcome

On an idle machine, `fgos release check --worktree <integrated tree>` is green twice in a row. Every test named in the
evidence table either passes under the release recipe's concurrency or has a proven cause and a fix; none is
skipped, retried blind or given a longer timeout without a measured reason. A gate cannot go red because of the
caller's environment or a stripped worktree. A `--test` path the runner cannot run, and a writer unit whose
committed source does not parse, are refused cheaply before any gate. A caller refused by the gate seat learns who
holds it. A lead's close step leaves a branch that lands without a merge-main/census/fmt round trip.

## Acceptance criteria

1. [core] `test/runner/loop.test.mjs` is split or cut so that every resulting file runs alone in under 300 s
   (`node scripts/run-tests.mjs test/runner/loop.test.mjs test/runner/loop/*.test.mjs`, times in the phase report), the case count across the
   files is at least 94 with no case deleted unless its behaviour is owned elsewhere (named), and a watchdog kill
   no longer leaves `fgos-loop-test-*` trees (`run-tests` reports no temp-dir leak for these files).
2. [core] The driver-loop scout case no longer fails `git-spawn-failed` under load: its cause is proven from a
   reproduction under `--test-concurrency=6` plus load, and fixed in the fixture or the production spawn path.
3. [core] `cargo test -p fgos-holder-lock --test multiprocess` passes 20 consecutive runs under parallel load; if
   "acquired while the gate was still alive" is a real ordering bug it is fixed in `packages/holder-lock/rust/src`,
   otherwise the test's own race is fixed; the cause is written in the phase report. The `killWaitMs: 2000` borrow
   cases pass 20 runs under the same load.
4. [core] `test/scripts/mailbox-live-confined.test.mjs` (both named cases), `an_interrupt_of_the_host_ends_the_bridge_child_and_everything_it_started`,
   the `mailbox_routes.rs` cases and `questions_head.rs` lock-busy case each pass 20 consecutive runs under load,
   or the cause is proven and fixed; no proof is weakened.
5. [core] A gate never runs in a checkout whose tracked `.fgos` files are absent, and the head-request gate child
   starts with the calling session's agent variables (`CLAUDE_CONFIG_DIR` and the rest of the agent-session
   set) removed; one test per behaviour in `packages/run-supervisor/rust/tests/head_request.rs` or
   `packages/git/rust/tests/worktree.rs`.
6. [core] A refusal or wait on the gate seat names the holder (role and ticket) and since when; proven in
   `packages/run-supervisor/rust/tests/head_request.rs`.
7. [core] `fgos land` refuses a `--test` path the configured `{tests}` gate cannot run, by name, before any gate
   runs; proven in `packages/supervision/rust/tests/`.
8. [core] A writer unit whose committed `.mjs`/`.js` file fails `node --check` cannot settle `pass`; proven in
   `packages/execution/engine/tests/unit_run.rs`.
9. [core] `core/skills/fgos-lead/SKILL.md` loads the plan's domain doctrine (`domains/<domain>/AGENTS.md`;
   `coding` when the plan names no domain) before its close step, and `domains/coding/AGENTS.md` carries the coding
   land-ready close step: merge of the target, on a conflict in a file `land.regenerate` rewrites take the target's
   copy and regenerate (never hand-merge), `cargo fmt --all`, the configured `land.regenerate` command, then the
   configured `land.gates` locally before the push; every command is read from the config, never copied. (Rewritten
   by owner answer q-f6t2isjmw3, option A.)
10. [core] Two consecutive `fgos release check --worktree <integrated tree>` runs on an idle machine are green;
    both ticket ids and durations are in the closing report.
11. [debt-ok] The fgctl gc case passes beside an unreadable unrelated process by running its gate in a PID
    namespace the test owns (no production scan option); and the suite is green under umask 002 and 022 with one
    run of each recorded. Where user namespaces are unavailable, the remainder is named debt.
12. [debt-ok] `node scripts/check-backlog-reconciliation.mjs` exits 0 on the integrated tree without weakening
    its rule.
13. [debt-ok] Two gates started together are observed (the second waits or refuses `gate-lane-busy` naming the
    holder, both build into the shared land target, no check checkout left) and the warm `npm test` time is
    recorded next to the cold 1435 s (p-gjurdvd6a7).

14. [core] `fgos land` refuses before an expensive gate runs when a cheap gate already in `land.gates`
    (`cargo fmt --all --check`, the mutation census, the door count) is red, and the refusal names the command that
    repairs it; proven in `packages/supervision/rust/tests/`. No new verb or mechanism beyond the cheap gates already
    configured. Done in phase 5 (same `land.rs`). (Added by owner answer q-f6t2isjmw3, option A.)

## Non-goals

- No flake register, automatic rerun of a red test, or new "known flaky" classification: RUL104 makes that a new
  mechanism the owner must pick (listed under "Ideas, not done" below).
- No change to the gate recipe's concurrency, the per-file 600 s limit or test timeouts as a fix in itself.
- Root-disk guard and sweep (p-inh62ci72t), ghost tickets, idle-head wake, the two-machine plan guard and the
  Release workflow are other groups of the sweep; not here.
- No process-table port or scope option for the git gate's quiesce scan (owner answer q-hpop5mji6y keeps that a
  separate decision).

## Authority map

No new component, door or contract: every change extends an existing owner in place.

| New thing | Model row | Note |
|---|---|---|
| loop test split, load-proof fixtures, temp-dir hygiene | runner | test-only; split files go under `test/runner/loop/` |
| holder-lock predecessor-gate ordering under load | holder-lock | fix in place if the race is real |
| confined-run end leaves no process; host interrupt ends the bridge tree | execution-core | fix in `packages/execution/engine/src/confinement/**` only if the leak is real |
| gate child environment scrub; gates never run on a stripped checkout; gate seat names its holder | run-supervisor | survivor: run-supervisor head-request gate path; retired: none |
| land refuses a `--test` path its runner cannot run | supervision | extends the land gate's `{tests}` substitution |
| writer unit cannot settle pass on unparsable committed source | execution-core | extends unit-run settle |
| lead close step makes a branch land-ready | supervision | skill text only; reuses `land.regenerate` and `land.gates` from config, no new verb |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [loop test split and load-proof fixtures](phase-01-loop-test-split.md) | - | test/runner/loop.test.mjs, test/runner/loop-worker-fixture.helper.mjs, test/runner/loop/** | 1 | done |
| 2 | [holder-lock under load](phase-02-holder-lock-under-load.md) | - | test/holder-lock/**, packages/holder-lock/rust/**, `packages/process/rust/src/platform/linux.rs` | 1 | done |
| 3 | [confined runs, host interrupt and mailbox routes under load](phase-03-confined-mailbox-interrupt.md) | - | test/scripts/mailbox-live-confined.test.mjs, apps/fgos/tests/mailbox_routes.rs, apps/fgos/tests/cli_tests.rs, packages/execution/engine/src/confinement/** | 1 | done |
| 4 | [clean gate environment and a gate seat that names its holder](phase-04-gate-env-and-seat.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/rust/tests/gate_*.rs, packages/git/rust/src/worktree.rs, packages/git/rust/tests/worktree.rs, docs/platform/run-supervisor/spec.md | 1 | done |
| 5 | [land refuses an unrunnable --test path and a red cheap gate early](phase-05-land-test-path.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land*.rs, docs/platform/supervision/spec.md, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/dispatch_subs/tests.rs`, `apps/fgos/src/wiring/unit_run_host/mod.rs`, `apps/fgos/src/wiring/unit_run_host/tests/mod.rs`, `apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs` | 1 | done |
| 6 | [fgctl fixtures: own PID namespace and explicit modes](phase-06-fgctl-fixtures.md) | - | test/rust-host/fgctl-upgrade.test.mjs, test/rust-host/fgctl-init-download-sources.test.mjs, test/rust-host/fgctl-init.test.mjs, test/runner/dispatch.test.mjs | 1 | done |
| 7 | [a writer unit cannot pass with unparsable source](phase-07-unit-pass-syntax.md) | - | packages/execution/engine/src/unit_run/**, packages/execution/engine/tests/unit_run.rs | 1 | done |
| 8 | [lead close step makes a branch land-ready](phase-08-lead-close-step.md) | - | core/skills/fgos-lead/**, `domains/coding/AGENTS.md`, `.agents/skills/fgos-lead/SKILL.md`, `plugins/fgOS/skills/fgos-lead/SKILL.md` | 1 | done |
| 9 | [backlog reconciliation green](phase-09-backlog-reconciliation.md) | - | docs/history/backlog-execution-reconciliation/RECONCILIATION.md | 1 | done |
| 10 | [integrate, two green gates, measure and close](phase-10-integrate-and-close.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9 | plans/261208-1033-full-gate-green-under-load/**, changelog.d/261208-1033-full-gate-green-under-load.md, `.fgos/config.yaml`, `packages/git/contracts/mutation-census.v1.json`, `packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json` | 2 | done |

Footprints were checked with `fgos resource-check --plan` and `--portfolio` before `ready` (results in
`reports/resource-check.txt`). Phase 1's split files go under the new `test/runner/loop/` directory so they never overlap phase 6's `test/runner/dispatch.test.mjs`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree, first run | fgos release check --worktree <integrated worktree> | lead |
| full gate on the integrated tree, second run | fgos release check --worktree <integrated worktree> | lead |
| land the integrated branch | fgos land <integrated branch> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Nine independent lanes in one wave, one per owning file set, because each flaky test lives in its own file and the
cost of waiting (35 min per red gate, six gates a night) is far higher than the cost of a wrong lane, which its own
focused test catches; one integration phase proves the combined tree twice.

## Owner questions

- q-f6t2isjmw3 (answered A, 2026-12-08): the land-ready close step moves to the coding domain doctrine, the lead loads
  it; criterion 9 rewritten, criterion 14 added (phase 5); footprint widened with `domains/coding/AGENTS.md`.
- q-5gejrw2neo (answered A, 2026-12-08): an unconfined seat runs the 20x load loops for criteria 1-4 and 11.

## Ideas, not done (RUL104)

- A flake register that marks a red on a registered test as "known under load" and reruns it alone. Problem: a red
  gate today needs a human to judge whether a red is a flake. Benefit: fewer full reruns. Not done: it is a new
  mechanism, and fixing the causes (this plan) removes the need; reconsider only if phase 10's two gates are not
  green for a reason outside this plan.

## Risks and rollback

- A lane proves its test is red because of a real product bug (holder-lock ordering, confined-run leak). That is
  the point of the lane: fix in place, inside its footprint; a fix needing files outside it goes to `needsWrites`
  and phase 10.
- The two idle-machine gates may be red on a test outside this plan. Phase 10 records it, opens a backlog row with
  the log line, and runs the gate again only after that cause is understood (never a blind rerun).
- Rollback: each phase lands as its own commits on the integration branch; revert the phase's commits. Nothing
  touches state outside the worktree before land.
