---
contract: plan-v1
title: "Tiers 0-8 late rows: the process judge never equates two unknown namespaces, a land dead before its attempt blocks no one, unit worktrees build into the one land target, plan close lands its leftover report files, tests leave no temp dirs and hide no cases, the staged addon is never rebuilt under a running suite, and a dead user manager is reported"
description: "Follow-up to the stabilization tiers of ds-mqxkeqf44j at the supervisor's request (owner agreement 2026-12-04 11:32, option A): the named rows p-np7smclwwk and p-xeq6vfva6j, plus every unprocessed proposed backlog row that is a stabilization item of a tier already done or in flight (T0-T8) or of the unowned test harness, re-checked on main 2026-12-04 at 53ea23885b by two read-only scouts. Tier-9 rows of the same order went into 261204-0915."
status: running
priority: P1
blockedBy: []
base: 0c20818679460f6d7e5e49ccd989698d0b965e0b
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-3ufw4txiaf
  - p-m5m2gjh2mt
  - p-np7smclwwk
  - p-v5qrb4kymb
  - p-a5t3cpjiec
  - p-xeq6vfva6j
  - p-olifa4mlty
  - p-msgissf743
  - p-pbebee63t6
  - p-xmhizybucq
  - p-lw2ozhscp5
  - p-3rynn6ad5a
  - p-t2dhvgxby5
  - p-y4jpw2klyi
  - p-pif5xjrocn
  - p-jsmlktofj4
  - p-5tgrsqevy3
  - p-gfdhojihyf
  - p-ufhofv22m3
created: 2026-12-04
footprint:
  - plans/261204-1134-tiers-0-8-late-rows/**
  - packages/process/rust/src/facts.rs
  - packages/process/rust/src/control.rs
  - packages/process/rust/tests/judge_vectors.rs
  - packages/process/contracts/process-facts.judge.v1.json
  - packages/execution/engine/src/accounts/state.rs
  - packages/execution/engine/tests/accounts.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/tests/recovery_matrix.rs
  - packages/execution/checkout/src/create.rs
  - packages/execution/checkout/tests/checkout.rs
  - test/session-host/head-start.test.mjs
  - .github/workflows/process-containment.yml
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - scripts/run-tests.mjs
  - test/scripts/run-tests.test.mjs
  - packages/run-supervisor/rust/tests/support/herdr.rs
  - packages/run-supervisor/rust/tests/release_slot_step.rs
  - packages/run-supervisor/rust/src/head_client.rs
  - packages/event-store/rust/tests/read_head_children.rs
  - apps/fgos/src/wiring/mailbox_identity.rs
  - apps/fgos/src/wiring/session_rotation_hook.rs
  - packages/session-host/rust/src/rotation/**
  - scripts/lib/git-addon-stage.mjs
  - test/distribution/native-addon.test.mjs
  - test/helpers/hold-lock-in-child.mjs
  - test/event-store/background-seal.test.mjs
  - test/helpers/workflow-runner-fixture.mjs
  - test/helpers/config-fixture.test.mjs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - core/watcher/**
  - .fgos/config.yaml
  - packages/execution/engine/src/unit_run/**
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/engine/src/accounts/rotation.rs
  - packages/execution/engine/src/assignment/**
  - packages/execution/engine/tests/assignment.rs
  - packages/execution/rust/src/outcome/mod.rs
  - packages/run-result/rust/src/lib.rs
  - packages/run-result/rust/tests/**
  - packages/run-supervisor/rust/src/lanes.rs
  - packages/run-supervisor/rust/src/controller/launch.rs
  - packages/run-supervisor/rust/tests/lanes.rs
  - packages/run-supervisor/rust/tests/controller_launch.rs
  - apps/fgos/src/wiring/execution_routes.rs
  - core/config-standard/workerSlots.yaml
  - changelog.d/**
  - plans/backlog/p-3ufw4txiaf-*.md
  - plans/backlog/p-m5m2gjh2mt-*.md
  - plans/backlog/p-np7smclwwk-*.md
  - plans/backlog/p-v5qrb4kymb-*.md
  - plans/backlog/p-a5t3cpjiec-*.md
  - plans/backlog/p-xeq6vfva6j-*.md
  - plans/backlog/p-olifa4mlty-*.md
  - plans/backlog/p-msgissf743-*.md
  - plans/backlog/p-pbebee63t6-*.md
  - plans/backlog/p-xmhizybucq-*.md
  - plans/backlog/p-lw2ozhscp5-*.md
  - plans/backlog/p-3rynn6ad5a-*.md
  - plans/backlog/p-t2dhvgxby5-*.md
  - plans/backlog/p-y4jpw2klyi-*.md
  - plans/backlog/p-pif5xjrocn-*.md
  - plans/backlog/p-jsmlktofj4-*.md
  - plans/backlog/p-qetjbjkmwr-*.md
  - plans/backlog/p-dc785743-*.md
  - plans/backlog/p-5tgrsqevy3-*.md
  - plans/backlog/p-gfdhojihyf-*.md
  - plans/backlog/p-4cwsrjwf5f-*.md
  - plans/backlog/p-ufhofv22m3-*.md
  - plans/backlog/p-atqxw6gly4-*.md
  - plans/backlog/p-xfydaawll4-*.md
  - .fgos/config.yaml
  - packages/execution/checkout/src/provision.rs
  - packages/execution/checkout/src/work_create.rs
  - scripts/test-select-mutate.mjs
  - packages/execution/checkout/src/orphan.rs
  - packages/execution/engine/src/steps/settle_attempt.rs
  - packages/execution/engine/tests/settlement.rs
  - packages/execution/rust/src/run_result/writer.rs
  - packages/run-supervisor/rust/src/supervise.rs
  - packages/run-supervisor/rust/tests/fixtures/pi-stream-sample.jsonl
  - packages/git/rust/tests/land_crash_matrix.rs
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - test/session-rotation/handoff-store.test.mjs
  - scripts/lib/codex-auth-guard.mjs
  - test/scripts/codex-auth-guard.test.mjs
  - test/scripts/mailbox-live-confined.test.mjs
  - scripts/ort-static.mjs
  - test/scripts/ort-static.test.mjs
  - scripts/run-rust-dev-host.mjs
  - test/rust-host/closing-block.test.mjs
  - test/install/install-ps1.test.mjs
  - apps/fgctl/tests/git_wal_activation_gate.rs
  - packages/holder-lock/rust/src/status.rs
  - test/runner/loop.test.mjs
  - packages/component-authority/model/doors/temp-file-name-of-a-node-write-then-rename.yaml
lead: head:lead-forgent-261204-1134-tiers-f3bc3
host: fg-server2-jdp2bv
---

# Tiers 0-8 late rows: stabilization rows that arrived after their tier

The supervisor's order of 2026-12-04 (relaying the owner's agreement at 11:32) places a set of rows into the
stabilization tiers of `ds-mqxkeqf44j` by component tier (option A): rows of tier 9 amend `261204-0915`, which is ready
and not admitted; rows of tiers already done go to one late-rows plan like `261203-1922`. The owner also asked for a
sweep of every unprocessed proposed backlog row for stabilization items that belong with these. This is that plan.

**Scope.** Of 304 proposed rows on main at `53ea23885b`, 54 were cited by no plan (draft, ready, running or done). Each
was read; 25 that are stabilization items (a defect that stalls or reddens the machine, not a feature, a measurement or
a rule) were re-checked on main by two read-only scouts, and the claims behind each phase were spot-checked in the
code. Placement by the owning component's stack tier: T0 process (phase 1), T2 git (phase 2), T3 session-host
(phase 4), T4 run-supervisor (phase 5), T5 execution checkout (phase 3: `p-np7smclwwk`'s fix site is worktree
provisioning in `packages/execution/checkout`, not packaging), T8 supervision (phases 6 and 11: tier 8 is running, so
its late rows hold on its phases rather than amend a running plan), and the test harness, which no component owns
(phases 7-10). Tier 9's rows went into `261204-0915` (p-ces4w7vbsi, p-blcw4nn6pl, p-k4tf5aerpc).

**The named rows of the order.** p-np7smclwwk: phase 3. p-xeq6vfva6j: phase 6. p-ces4w7vbsi: tier-9 plan phase 14.
p-qo6dsjzbfu: already owned by tier-8 phase 1 (running), nothing to add. The provider-quarantine row Miu opened is
p-5tgrsqevy3 (seat-binding; fix site the account door's state in `packages/execution/engine/src/accounts/`, T5):
phase 13.

**Amended 2026-12-04 12:3x** with two owner decisions the supervisor relayed (owner confirmed in its chat at 12:2x):
(1) p-gfdhojihyf: exactly one new `land.gates` entry running `node scripts/check-decision-citation-drift.mjs` when a
landed path matches `plans/backlog/**` or `docs/**`, its run time measured once (phase 14). `land.gates` is a
`protectedConfigPaths` key, so the decision is recorded as question `q-bazhsottln` for the secretary to answer from the
owner's chat; the owner answered A (add exactly this one gate entry) on 2026-12-04, so the plan is `ready`. (2) p-4cwsrjwf5f: no
council, option A in Rust; first a read-only phase (15) reports where the CLI's per-call time goes for `move` and
`settle` and whether both sit in the Work store frozen as history (D-ADR0082 section 6). On **go** the planner adds the
Rust move as a following phase; on **stop** the secretary asks the owner. p-4cwsrjwf5f stays open either way, so it is
not in `source`.

**Amended 2026-12-04 14:3x** with the owner's order the supervisor relayed (14:2x): unit run reliability is reviewed in
this plan. Fewer than half the runs since 2026-11-28 succeed (`fgos metrics runs --since 2026-11-28`: claude 416/574,
deepseek 89/364, gemini 33/424, glm 0/28), the work got done mostly by failing over to claude, and on 2026-12-04
failover never reached claude. Miu's row p-ufhofv22m3 (runner, T5) carries it: a read-only diagnosis (phase 16) of
(a) gemini `provider_limited` or unbound, (b) deepseek and glm failures, (c) what claude's 104 `blocked` runs are, and
(d) failover and the lane pool, then the fixes it names (phase 17). The open rows p-atqxw6gly4 (deepseek on long briefs)
and p-xfydaawll4 (gemini model table; a stale name is already ruled out) were unplaced and belong to the same
diagnosis; they are worked here but stay out of `source`, closed at phase 12 only when phase 17 meets their done-when.
p-vxklimatrs (hourly review fails on gemini) stays with tier 8 as an owner pick; phase 16 reads it as evidence.

**Claude first for `code:implement` since 2026-12-04** (`ce8a0f00dc`, q-ndntnkx57f option A, until the deepseek route
finishes long briefs). Phase 16 reads runs from before and after that change separately; phase 17 restores the earlier
order through `runner.modelPolicies` once its deepseek fix is proven, or names why not; criterion 18 compares ok rates
per route, never the overall rate, which claude first lifts on its own. 

**Draft until the contract check can read the question store.** q-bazhsottln is answered A and acked. Tier-9 phase 15
(`6eae1b0a72`) moved the check from `questions list --acked` to `questions list --all --json`, but on this store that
reply is about 171 KB and the host refuses it `reply-too-large` (limit 60000), so the check still cannot read the
question and refuses the plan as `ready`. Once the check reads the store within the reply limit, the planner sets this
plan to `ready` with no other change.

Closed with evidence at close, no code: p-jsmlktofj4 (architecture case A4 is green under `npm test`: its cause is the
addon staging the suite does at start, `plans/261121-2110-component-authority-doors/reports/delete-source.md:97`; full
gate c-27509 at `2eb846e9e3` green). Dropped as obsolete at close: p-dc785743 (`bee` was removed in `e999986332`; no
code names its control root). Worked on but not closed: p-qetjbjkmwr (part 2 here; part 1, a memory limit for heavy
runs, is an owner pick on the budget; part 3's `/tmp/fgos-release-*` is a Rust test leak fixed in phase 7 and
`/dev/shm/ci-*` has no writer in the repository).

Left out on purpose (rows of the sweep that are not stabilization items, or that need the owner or a live check):

| Item | Why not here |
|---|---|
| p-rruuyqwz3o (a lead cannot be typed into) | the mail half is fixed (`b27137deca`); the typing half needs a live `fgos session type` into a lead first, which the supervisor can run |
| p-q7rjys3wgu (EDQUOT on /tmp), p-2ti4sg4kph (projections under `.fgos` in a worktree) | the row asks the owner to pick a direction; the first changes the `release` config, a `protectedConfigPaths` key |
| p-xd3yfovkgm (`bash` lower-case tool calls) | no repository source: all attributed calls came from a Sonnet subagent model; the fix is the model choice or a name map, an owner pick |
| p-255ethjzzt, p-j3hk6ybfvs | Windows and macOS builds; no runner |
| p-6ewcirmom5 (CI repeats the suite), p-ufct7fpugf, p-j6xjp7vyzm, p-5t2dc4k7va, p-f5cdjbk5lq, p-ppwz4ticiu | new mechanisms, features or refactors (RUL104) |
| p-2la4xozwby, p-3xlj2ihxxu, p-at4duwbwe3, p-gjurdvd6a7, p-oisgk74z6a, p-e2leza4slj | measurements, mostly live |
| p-jfa2jsuhil, p-ibsx7yqgzw, p-ivmvh7y2hf, p-56oslt7ejt, p-58f890f3, STR80, STR81 | rule, spec and skill text, not stabilization; the secretary places them |
| p-782e25aa, p-b822cf9f, p-gd4clo7tkn, p-yd5xulzrqm | outside repositories, other machines, or main-checkout housekeeping of tracked settings and the live pin |
| p-kit7zjkw55, p-slv7twfhtz, p-cf1280a6, p-ftn2uvbz6i, p-z5cxep5x6h, p-hbpacxb3mw | tooling outside fgOS or a one-off, a test-quality wish, or an unverified list |
| p-srf5nqbodo | this program's own row |

## Outcome

1. **The process judge never equates two unknown namespaces.** Two unreadable pid namespaces judge as unknown, not the
   same (p-3ufw4txiaf), in `judge` and in `out_of_scope`.
2. **A land that died before its attempt step blocks no one.** When the prior chain belongs to another writer that the
   process judge finds dead, the land records it abandoned before attempt and goes on, instead of refusing every other
   writer with `land-abandoned-writer-mismatch` until someone runs `fgos git recover` (p-m5m2gjh2mt).
3. **Unit and phase worktrees build into the one land target.** A worktree made through the checkout door builds into
   `fgos_git::LAND_CARGO_TARGET` through the same constant the land door uses, with no second path (p-np7smclwwk).
4. **The inline `--settings=` branch of head start is tested** (p-v5qrb4kymb).
5. **CI builds the host before the head-request test that needs it** (p-a5t3cpjiec).
6. **Plan close lands its leftover report files.** When a plan turns done, every untracked file under its
   `reports/` (patches, handoffs) is landed in the same commit and named; nothing is deleted (p-xeq6vfva6j).
7. **Tests leave no temp dirs and the suite says so.** The Rust tests that make temp dirs by hand remove them on
   success and failure (including `fgos-release-*`); the suite's leftover check counts every prefix tests use, not
   only `fgos-`, and fails a run that leaves one (p-olifa4mlty, p-msgissf743); the `.fgos` witness ignores the
   dev door's own run directories (p-pbebee63t6).
8. **A test file whose cases vanish fails.** The suite compares each file's reported case count with its declared
   cases (p-xmhizybucq).
9. **The staged addon is never rebuilt under a running suite.** A rebuild goes to a new digest-keyed directory and the
   old one stays while used (p-lw2ozhscp5); building the host captures its stderr (p-3rynn6ad5a); a script that builds
   the addon says so first (p-t2dhvgxby5).
10. **Test helpers die with their parent and catch a stale `prefer`.** The lock-holder child exits when its parent
    dies (p-y4jpw2klyi); the workflow fixture refuses a `prefer` entry that names no registered executor
    (p-pif5xjrocn).
11. **A dead user manager is reported.** While any head is alive, the watcher raises an event within one interval when
    `user@<uid>.service` is gone, reading the state the doctor row `no-user-manager` already reads (p-qetjbjkmwr
    part 2).
12. **A re-logged-in account leaves quarantine by itself.** A passing account probe, or a login store newer than the
    quarantine, clears a provider-capacity quarantine (including `manual-clear`) through the account door; a
    still-failing probe keeps it (p-5tgrsqevy3).
13. **A backlog row or doc that breaks the citation-drift check cannot land.** One `land.gates` entry runs the check
    for `plans/backlog/**` and `docs/**`, through both `fgos land --paths` and `session write` (p-gfdhojihyf).
14. **The CLI's per-call time for move and settle is located,** with a go or stop verdict on moving that path to Rust
    (p-4cwsrjwf5f, read only).
15. **A slow or limited route gives the unit up fast and the next route gets it.** Why each route fails is named with
    run evidence (phase 16), and the fixes inside the rule are applied: failover reaches a route that works, the lane
    pool does not refuse a wave for seats held by units that gave up, `blocked` counts only real blockers, and the live
    bind walks the routes `dispatch explain` shows (p-ufhofv22m3, phase 17).

## Acceptance criteria

1. [core] `packages/process/rust/tests/judge_vectors.rs` and the judge contract vectors carry a case with two
   unreadable namespaces judged unknown; `cargo test -p fgos-process` passes.
2. [core] `packages/git/rust/tests/land.rs` (or `recovery_matrix.rs`) shows a land whose prior chain belongs to a dead
   writer that never reached attempt going on, and one whose writer is alive still refusing; `cargo test -p fgos-git`
   passes.
3. [core] `packages/execution/checkout/tests/checkout.rs` shows two worktrees created through the door sharing the land
   target, by the same constant; `cargo test -p fgos-checkout` passes.
4. [debt-ok] The disk no longer fills from per-worktree targets. Debt-ok: it shows only in live runs after activation;
   the closing report records the targets directory size a day later or names the wait.
5. [core] `test/session-host/head-start.test.mjs` has a `--settings=<json>` case; `node --test
   test/session-host/head-start.test.mjs` passes.
6. [core] `.github/workflows/process-containment.yml` builds `fgos` before `cargo test`. [debt-ok] part: the next
   ubuntu CI run green on that job, recorded in the closing report or named as the wait.
7. [core] `packages/supervision/rust/tests/land.rs` shows a plan-done land with an untracked patch under the plan's
   `reports/` landing it in the same commit and naming it; `cargo test -p fgos-supervision --test land` passes.
8. [core] `test/scripts/run-tests.test.mjs` shows a leftover with a non-`fgos-` test prefix failing the run, a dev door
   run directory not counted as a `.fgos` leak, and a file whose reported cases fall short of its declared ones
   failing; the Rust tests named in phase 7 pass and leave nothing in their temp root.
9. [core] `test/distribution/native-addon.test.mjs` shows a rebuild landing in a new digest-keyed directory while the old
   one stays, the host build's stderr captured on failure, and a build line printed before an addon build.
10. [core] The lock-holder helper exits when its parent dies (a test in `background-seal.test.mjs`); the workflow
    fixture refuses an unregistered `prefer` (a test in `config-fixture.test.mjs`).
11. [core] `packages/supervision/rust/tests/watcher.rs` shows the event raised when the user manager reads gone while
    a head is alive, and none when no head is alive; `cargo test -p fgos-supervision --test watcher` passes.
12. [core] Each source row is set `done` with its commit; p-jsmlktofj4 closed with its evidence; p-dc785743 dropped
    with `e999986332`; p-qetjbjkmwr stays open naming part 1; `npm test` and `cargo test --workspace` are green on the
    merged tree (`fgos release check --worktree <integration worktree>`).
13. [core] `packages/execution/engine/tests/accounts.rs` shows a quarantined account cleared after a passing probe
    and after a fresh login, and kept after a failing probe; `cargo test -p fgos-execution-engine --test accounts`
    passes.
14. [core] `.fgos/config.yaml` `land.gates` holds the one new entry and no other change; the phase report records the
    script's median and slowest run time over five runs and its refusal of a row citing an unglossed local id on a
    scratch copy.
15. [core] The phase-15 report holds the time split for `move` and `settle` at 1, 10 and 20 sessions, the frozen-store
    answer with file and line, and a one-line go or stop verdict.
16. [core] `reports/phase-16-run-reliability.md` answers (a) to (d) of p-ufhofv22m3 each with unit run ids and file and
    line, splits claude's `blocked` runs by reason code, and ends with a fix list marking each fix in or out.
17. [core] Every in fix of that list is applied with a test that fails before it and passes after (named in the phase-17
    report); `cargo test -p fgos-execution-engine`, `cargo test -p fgos-run-supervisor` and `cargo test -p
    fgos-run-result` pass; one real unit per changed route finished, its id recorded. Out fixes are named in the closing
    report and handed to the secretary, never done here.
18. [debt-ok] The same metrics over a later window show a higher ok rate per route (each route on its own: claude
    first since `ce8a0f00dc` lifts the overall rate without any fix). Debt-ok: it needs a day of live runs
    after activation; the closing report records the counts or names the wait, and p-ufhofv22m3 stays open on it.

## Non-goals

- Every item in the table above, and p-qetjbjkmwr part 1.
- New Node files. `test/node-files-baseline.txt` only shrinks.
- Any change to the `land` or `release` config beyond phase 14's one owner-approved gate entry, another
  `protectedConfigPaths` key, a grant or confinement.
- The Rust move of the CLI path itself: written only after phase 15's verdict.
- Deleting a report file at plan close: it is landed, never removed.

## Authority map

`fgos authority locate` ranks by word overlap only (backlog p-peokivdmox); each row id below is the model row whose
`owns` names the job, and every id is in the model. The test-harness phases (7-10) change files outside
`coverage.roots` (`scripts/`, `test/`) and add no contract.

| New thing | Model row | Note |
|---|---|---|
| Unknown namespaces judge unknown | process | survivor: `judge` (`facts.rs`) and `out_of_scope` (`control.rs`); nothing new |
| Abandoned-before-attempt for a dead other writer | git | survivor: the prior-chain loop in `land.rs` and the process judge; retired: the unconditional `land-abandoned-writer-mismatch` refusal |
| Worktrees share the land target | execution-core | survivor: `fgos_git::LAND_CARGO_TARGET`; retired: the per-worktree default target |
| Plan close lands leftover report files | supervision | survivor: the plan-done branch of `land.rs`; nothing new |
| Quarantine cleared by a passing probe or fresh login | seat-binding | survivor: the account door's quarantine record (`accounts/state.rs`, `is_quarantined`); retired: the hand clear |
| Citation-drift land gate | supervision | survivor: the land door's `land.gates` (both doors run matching entries); added: one config entry, no code |
| Route give-up, failover, lane release, outcome class | execution-core, run-supervisor, run-result | survivors: the unit run's limits (`unit_run/`), the route walk (`assignment/`, `execution_routes.rs`), the lane pool (`lanes.rs`), the classifier (`run-result`); only what phase 16 names changes, nothing new |
| Dead user manager event | supervision | survivor: the watcher's tick and the doctor's `no-user-manager` reading; added: one event kind through the watcher's action table |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The process judge never equates two unknown namespaces](phase-01-process-judge-unknown-namespaces.md) | - | packages/process/rust/src/facts.rs, packages/process/rust/src/control.rs, packages/process/rust/tests/judge_vectors.rs, packages/process/contracts/process-facts.judge.v1.json | 1 | done |
| 2 | [A land dead before its attempt blocks no one](phase-02-land-dead-writer-before-attempt.md) | 1 | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/recovery_matrix.rs, `packages/git/rust/tests/land_crash_matrix.rs` | 2 | done |
| 3 | [Unit and phase worktrees build into the one land target](phase-03-worktrees-share-land-target.md) | - | packages/execution/checkout/src/create.rs, packages/execution/checkout/tests/checkout.rs, `packages/execution/checkout/src/provision.rs`, `packages/execution/checkout/src/work_create.rs`, `packages/execution/checkout/src/orphan.rs`, `packages/git/rust/src/worktree.rs`, `packages/git/rust/tests/worktree.rs` | 1 | done |
| 4 | [The inline settings branch of head start is tested](phase-04-head-start-inline-settings-test.md) | - | test/session-host/head-start.test.mjs | 1 | done |
| 5 | [CI builds the host before the head-request test](phase-05-ci-builds-host-first.md) | - | .github/workflows/process-containment.yml | 1 | done |
| 6 | [Plan close lands its leftover report files](phase-06-plan-close-lands-leftover-reports.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs | 1 | done |
| 7 | [Tests leave no temp dirs and the suite says so](phase-07-tests-leave-no-temp-dirs.md) | - | scripts/run-tests.mjs, test/scripts/run-tests.test.mjs, packages/run-supervisor/rust/tests/support/herdr.rs, packages/run-supervisor/rust/tests/release_slot_step.rs, packages/run-supervisor/rust/src/head_client.rs, packages/event-store/rust/tests/read_head_children.rs, apps/fgos/src/wiring/mailbox_identity.rs, apps/fgos/src/wiring/session_rotation_hook.rs, packages/session-host/rust/src/rotation/** | 1 | done |
| 8 | [A test file whose cases vanish fails](phase-08-vanished-cases-fail.md) | 7 | scripts/run-tests.mjs, test/scripts/run-tests.test.mjs | 2 | done |
| 9 | [The staged addon is never rebuilt under a running suite](phase-09-addon-staging.md) | - | scripts/lib/git-addon-stage.mjs, test/distribution/native-addon.test.mjs, `scripts/test-select-mutate.mjs` | 1 | done |
| 10 | [Test helpers die with their parent and catch a stale prefer](phase-10-test-helpers.md) | - | test/helpers/hold-lock-in-child.mjs, test/event-store/background-seal.test.mjs, test/helpers/workflow-runner-fixture.mjs, test/helpers/config-fixture.test.mjs | 1 | done |
| 11 | [A dead user manager is reported](phase-11-dead-user-manager-event.md) | - | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, core/watcher/**, `apps/fgos/src/wiring/supervision.rs` | 1 | done |
| 12 | [Integrate, gate, close the rows](phase-12-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16, 17 | plans/261204-1134-tiers-0-8-late-rows/reports/**, changelog.d/**, plans/backlog/p-3ufw4txiaf-*.md, plans/backlog/p-m5m2gjh2mt-*.md, plans/backlog/p-np7smclwwk-*.md, plans/backlog/p-v5qrb4kymb-*.md, plans/backlog/p-a5t3cpjiec-*.md, plans/backlog/p-xeq6vfva6j-*.md, plans/backlog/p-olifa4mlty-*.md, plans/backlog/p-msgissf743-*.md, plans/backlog/p-pbebee63t6-*.md, plans/backlog/p-xmhizybucq-*.md, plans/backlog/p-lw2ozhscp5-*.md, plans/backlog/p-3rynn6ad5a-*.md, plans/backlog/p-t2dhvgxby5-*.md, plans/backlog/p-y4jpw2klyi-*.md, plans/backlog/p-pif5xjrocn-*.md, plans/backlog/p-jsmlktofj4-*.md, plans/backlog/p-qetjbjkmwr-*.md, plans/backlog/p-dc785743-*.md, plans/backlog/p-5tgrsqevy3-*.md, plans/backlog/p-gfdhojihyf-*.md, plans/backlog/p-4cwsrjwf5f-*.md, plans/backlog/p-ufhofv22m3-*.md, plans/backlog/p-atqxw6gly4-*.md, plans/backlog/p-xfydaawll4-*.md, `test/session-rotation/handoff-store.test.mjs`, `scripts/lib/codex-auth-guard.mjs`, `test/scripts/codex-auth-guard.test.mjs`, `test/scripts/mailbox-live-confined.test.mjs`, `scripts/ort-static.mjs`, `test/scripts/ort-static.test.mjs`, `scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`, `scripts/lib/git-addon-stage.mjs`, `test/distribution/native-addon.test.mjs`, `scripts/run-rust-dev-host.mjs`, `test/rust-host/closing-block.test.mjs`, `test/install/install-ps1.test.mjs`, `apps/fgctl/tests/git_wal_activation_gate.rs`, `packages/holder-lock/rust/src/status.rs`, `test/runner/loop.test.mjs`, `packages/component-authority/model/doors/temp-file-name-of-a-node-write-then-rename.yaml` | 3 | draft |
| 13 | [A re-logged-in account leaves quarantine by itself](phase-13-quarantine-cleared-on-relogin.md) | - | packages/execution/engine/src/accounts/state.rs, packages/execution/engine/tests/accounts.rs | 1 | done |
| 14 | [The land door runs the citation-drift check on backlog and docs paths](phase-14-citation-drift-land-gate.md) | - | .fgos/config.yaml | 1 | done |
| 15 | [Where the CLI's per-call time goes for move and settle (read only)](phase-15-cli-time-where-it-goes.md) | - | plans/261204-1134-tiers-0-8-late-rows/reports/phase-15-cli-time.md | 1 | done |
| 16 | [Why fewer than half the unit runs succeed (read only)](phase-16-unit-run-reliability-diagnosis.md) | - | plans/261204-1134-tiers-0-8-late-rows/reports/phase-16-run-reliability.md | 1 | done |
| 17 | [The fixes phase 16 names: a slow or limited route gives the unit up fast](phase-17-unit-run-reliability-fixes.md) | 13, 14, 16 | packages/execution/engine/src/unit_run/**, packages/execution/engine/tests/unit_run.rs, packages/execution/engine/src/accounts/rotation.rs, packages/execution/engine/src/accounts/state.rs, packages/execution/engine/tests/accounts.rs, packages/execution/engine/src/assignment/**, packages/execution/engine/tests/assignment.rs, packages/execution/rust/src/outcome/mod.rs, packages/run-result/rust/src/lib.rs, packages/run-result/rust/tests/**, packages/run-supervisor/rust/src/lanes.rs, packages/run-supervisor/rust/src/controller/launch.rs, packages/run-supervisor/rust/tests/lanes.rs, packages/run-supervisor/rust/tests/controller_launch.rs, apps/fgos/src/wiring/execution_routes.rs, .fgos/config.yaml, core/config-standard/workerSlots.yaml, `packages/execution/engine/src/steps/settle_attempt.rs`, `packages/execution/engine/tests/settlement.rs`, `packages/execution/rust/src/run_result/writer.rs`, `packages/run-supervisor/rust/src/supervise.rs`, `packages/run-supervisor/rust/tests/fixtures/pi-stream-sample.jsonl` | 2 | running |

Phases 1, 3-7, 9, 10, 13, 14, 15 and 16 share no file and may run at once. Phase 2 follows phase 1: closing another writer's chain
on a wrong "dead" would drop live work. Phase 8 follows phase 7 (both write `scripts/run-tests.mjs`). Phase 17 follows phase 16, whose fix list is its scope, and phases 13 (`accounts/state.rs`) and 14 (`.fgos/config.yaml`; phase 17 changes only `runner.modelPolicies` and `runner.roles` there, never a `protectedConfigPaths` key). Waves state only
what may run together; the lead starts no more phases at once than the machine's capacity allows. Capabilities:
phases 1-11, 13, 14 and 17 `code:implement`, phases 15 and 16 `code:review`, phase 12 `code:test`. Phase 14's
question `q-bazhsottln` is answered (A).

**Dependence on running plans.** Two phases hold, written as `draft` with a Hold line (not parked, p-qo6dsjzbfu):
phase 6 writes `packages/supervision/rust/src/land.rs` and `tests/land.rs`, which tier-8 phases 3 and 8 write, and
phase 11 writes `watcher.rs`, `tests/watcher.rs` and `core/watcher/`, which tier-8 phases 2 and 8 write; each lifts once
those tier-8 phases have landed. No other phase shares a file with tier 8 (`261204-0825`, running), tier 9
(`261204-0915`, ready) (the late-rows plan `261203-1922` closed while this plan was written). Tier 9 gave this plan its `scripts/lib/git-addon-stage.mjs` work (p-t2dhvgxby5), so only phase 9
writes that file. The plan has no `blockedBy`: the supervisor admits it under the two-plan cap like any ready plan.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261204-1134-tiers-0-8-late-rows` and `fgos resource-check
--plan plans/261204-1134-tiers-0-8-late-rows`.

Prior art reused: the process judge and its vector contract; the land prior-chain loop and `AbandonedBeforeAttempt`;
`LAND_CARGO_TARGET`; the plan-done branch of the land door; `leftoverTempPrefixes`, `sweepDeadRunTemps`, `stopStrays`
and the `.fgos` witness in `run-tests.mjs`; `scripts/lib/js-source-lexer.mjs`; `cargoBuildAddon`'s `captureStderr`;
the doctor's `no-user-manager` reading. Missing and added: one watcher event kind.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |
| land the untracked report files that closed plans left in the main checkout, once phase 6 is activated | fgos land --paths <each closed plan's reports dir with untracked files> --message "docs(plans): land leftover report files of closed plans" | supervisor |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| One new `land.gates` entry (`protectedConfigPaths` key): the citation-drift check for `plans/backlog/**` and `docs/**` (phase 14) | q-bazhsottln |

Nothing else: no grant, sandbox or global config change, no new component, no other `protectedConfigPaths` key. Phase 2 closes
another writer's chain only when the process judge (fixed first, phase 1) finds that writer dead and the chain never
reached its attempt step, which is the row's own Done-when; nothing is deleted. Phase 6 lands files, never removes them.
Every step reverts with its merge.

### Split

Parallel phases by file boundary, landed as one plan; two phases hold on named tier-8 landings rather than blocking the
plan. Every phase is code and text inside the repository, so the reverse path of each is a revert of its merge; the
supervisor's host step lands report files, reversible by a revert commit.

## Owner questions

- q-bazhsottln: Record your chat decision: add one land gate running the citation-drift check on plans/backlog/** and
  docs/** Answered A (add exactly this one gate entry), 2026-12-04.

No other question asked here. The closing report lists for the owner, with reason and benefit (RUL104): p-qetjbjkmwr part 1 (a
memory budget for heavy runs), p-q7rjys3wgu and p-2ti4sg4kph (their rows' two directions), p-xd3yfovkgm (the subagent
model or a name map), and the new-mechanism and feature rows of the table above.

## Risks and rollback

- **The plan's own close runs through today's land door.** A plan close marks every `source` row done; `source` lists
  only rows this plan expects to close. If a remainder keeps one open, the lead reopens it in the same land and names
  it.
- **A false "dead" closes a live land.** Phase 2 runs after phase 1 and its test keeps a live writer refused.
- **A shared target makes builds wait.** Concurrent builds now wait on cargo's own lock on the one target; that is the
  owner-approved trade (ds-e6j4mqobei option C) against the disk filling.
- **The leftover check turns the suite red on old leaks.** It counts only entries created during the run, as the
  `fgos-` check does today.
- **Held phases.** If tier 8 stalls, every other phase still lands; phases 6 and 11 wait and the closing report names
  the wait.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
