---
contract: plan-v1
title: "A red pre-land verify reruns only what it must, and two verifies can run at once"
status: draft
blockedBy: []
footprint:
  - domains/coding/AGENTS.md
  - domains/coding/skills/fgos-coding-delivering/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/release.rs
  - domains/coding/rust/src/**
  - domains/coding/rust/tests/verify.rs
  - domains/coding/rust/tests/test_verbs.rs
  - core/config-standard/verify.yaml
  - core/config-schema/verify.schema.yaml
  - core/config-standard/release.yaml
  - core/config-schema/release.schema.yaml
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - packages/convention/**
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/rust/tests/head_ticket_verb.rs
  - .fgos/config.yaml
  - docs/platform/run-supervisor/spec.md
  - docs/platform/convention/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/session-host/spec.md
  - changelog.d/261229-1515-verify-in-minutes-and-two-verify-seats.md
  - plans/261229-1515-verify-in-minutes-and-two-verify-seats/**
source:
  - p-ly3lpnt4xk
  - p-bipmnlr7uh
keepOpen:
  - p-ly3lpnt4xk
  - p-bipmnlr7uh
created: 2026-12-29
lead: lead:CLOSE
host: fg-server2-jdp2bv
base: a4279ae63976ce8873f02917f0e6d6fa215cd11e
---

# A red pre-land verify reruns only what it must, and two verifies can run at once

Mode: high-risk (it changes what the pre-land verify runs and where gates build).

## Outcome

- A red check that names no failing test is not run again at the branch point: the verdict cannot change.
- A red check that names failing tests runs again over the same crates as on the branch, not the whole workspace, in a
  build directory that keeps the dependencies.
- A moved main costs only the checks its new commits can affect (opt-in per project).
- Two gate seats are safe, and a project turns them on by configuration.
- Every tool is generic. A project sets it in its own `.fgos/config.yaml`; defaults live only in `core/config-standard`
  and `core/config-schema`.

Not reached: a green verify "in minutes" when the branch reaches the large crates. A green run costs what its selected
tests cost (8 to 57 minutes here).

## Facts measured 2026-12-29 on fg-server2

Source: head tickets `.fgos/runtime/head-tickets/*/c-*.json` and their logs, verb `coding verify`, from 2026-12-26.

| Where the wall time went (31 runs with check data) | hours |
|---|---|
| wall | 25.0 |
| the checks themselves (`tests` is nearly all of it) | 14.6 |
| waiting for the one gate seat (estimated from overlapping tickets) | 2.6 |
| after the checks in red runs: the rerun at the branch point | 7.2 |
| other, green runs | 0.6 |

- Rerun cost of a red test run: 21 to 57 minutes. A red `citations` alone: 1.5 to 2.8 minutes.
- Why the rerun is slow (code and logs):
  1. It runs `coding test run --base <mergeBase>` in a checkout of the merge base. No diff there, so the plan is "the
     trunk tip itself, so the whole suite" (`test/plan.rs:160`): `cargo test --workspace` with a name filter, while the
     branch ran 2 or 3 crates.
  2. It sets `CARGO_TARGET_DIR=<checkout>/target` (`verify.rs:215`): every dependency compiles again, and the directory
     is deleted afterwards.
  3. A red with no failing name (a compile error) gives an empty name list, so the whole suite runs unfiltered (run of
     29/12 01:44: tip red in 0.6 min, rerun 54 min). The answer can only be `introduced` or `incomplete`; both fail the
     branch (`release.rs`, `mark_origins`).
- A moved main. The land door asks for a new verify only when the target changed a path the branch also changed. 181
  land tickets since 26/12, one mentions `land-base-overlap`. A second whole verify is what `domains/coding/AGENTS.md`
  step 4 asks once the lead merges again. Why the trial lead merged was not checked.
- Two seats. After plan 261229-1159 a verify builds in `gate-<worktree>`, so two worktrees are already apart. Still
  shared: the release checks' and stage directory (`head_request.rs:2819`), and one worktree asked twice. Two gates each
  get `memoryPercent` 60 of RAM per step.
- A second seat does not speed up a suite-sized run (100 node files or 6 crates): those queue on the machine
  `full-suite` lock.

## What is hardcoded today

| Where | Hardcoded | In this plan |
|---|---|---|
| `domains/coding/rust/src/verify.rs:215` | `CARGO_TARGET_DIR`, `<checkout>/target` for the rerun | phase 5: config and toolchain adapter |
| `domains/coding/rust/src/cli.rs:399` | `<project>-worktrees/verify-base-<pid>` | phase 5: Convention path |
| `domains/coding/rust/src/verify.rs:35` | evidence directory | stays: fgOS-owned runtime path |
| `packages/run-supervisor/rust/src/head_request.rs:2819,2828` | `CARGO_TARGET_DIR`, one `release` directory for every gate | phase 6 |
| `head_request.rs:2522` | 90 min step timeout | not touched; open a row |
| `head_request.rs:2906` | gate ceiling default 1 | already config (`release.gate.*`) |
| `packages/session-host/rust/src/release.rs:980` | failing names read only from cargo and node TAP lines, at most 20 | not touched (other plans edit it); see Non-goals |
| `domains/coding/rust/src/test/run.rs:30-49,104` | suite size 100 files or 6 crates, 3 cargo slots, jobs = cores/3, rerun limit 10 | not touched; machine limits, open a row |
| `domains/coding/rust/src/test/select.rs:13` | defer a test over 20 s (`--defer-over` overrides) | not touched |
| `domains/coding/rust/src/test/toolchain.rs` | Rust and Node adapters only | stays: the adapter port is the generic seam |
| Already config | `verify.checks`, `verify.moments`, `verify.regenerate`, `verify.tests.*`, `release.gate.*`, `cleanup.*` | reused |

## The tools

| Tool | Contract (input to output) | Config key, neutral default | fgOS value |
|---|---|---|---|
| Skip a rerun that cannot change the verdict | red check with no failing name to origin `incomplete`, no checkout | none | none |
| Rerun over the branch's selection | the branch's changed paths to the same test selection at the merge base | none (the only correct comparison); a project's own check already gets `FGOS_VERIFY_CHANGED_FILES` | none |
| Warm branch-point build | env names to persistent directories outside agent reach, one user at a time, busy means cold | `verify.branchPoint.cacheEnv: null` (the adapter's own: Rust `CARGO_TARGET_DIR`, Node none; `[]` off); `cleanup.branchPointCacheBudgetGb: 20` | default |
| Reuse a green check after the tree moved | earlier green evidence and the paths changed since its head, to `reused` or run | `verify.reuse: false`; `verify.checks[].reads: [globs]` (absent: reads everything). The `tests` check asks its own selector | `reuse: true` only on D1 |
| Gate seats with their own directories | seat number to one directory per env name | `release.gate.ceiling: 1`; `release.gate.buildDirEnv: [CARGO_TARGET_DIR]` (a no-op without Cargo) | `ceiling: 2`, `memoryPercent: 40` (D2), not set |

Doctrine for an agent in any project: `domains/coding/skills/fgos-coding-delivering/` (new
`references/verify-setup.md`, linked from `SKILL.md`), shipped with the coding pack, plus each key's `@fgos:doc` line in
`fgos config standard`.

Why code and not doctrine: skipping, narrowing, caching, seat directories and the reuse test are facts about what a run
can prove and about data safety, taken inside a running verify. When to merge main, when to verify again, how many seats
and what each check reads are choices: doctrine and configuration.

## Approach

Rejected: caching branch-point results by merge base (main moves with every land, so hits are rare once the rerun is
cheap); one gate directory per checkout (always cold); a second seat pool for verify only (one pool is enough).

| Risk | Level | What proves it |
|---|---|---|
| The narrowed rerun misses a test that is red on trunk | low: it becomes `introduced`, a false red, never a false green | criterion 3 |
| The warm directory serves another tree's artifacts | high | criterion 4: fresh checkout under a held lock at a fixed path |
| Reuse keeps a green the delta broke | high | criterion 5; off by default |
| Two seats load the machine, more timing reds | medium | ceiling is one config line to set back |
| Ceiling raised before the new release is active | high | phase 8 order: activate, then configure |

impact-analysis: not queried; callers were read with `rg`.

## Acceptance criteria

1. [core] A red check with no failing name makes no checkout and is `incomplete` with a note.
   `cargo test -p fgos-session-host`, `cargo test -p fgos-coding --test all verify`.
2. [core] The evidence records the seconds spent at the branch point and which red checks were skipped or warm.
   `cargo test -p fgos-coding --test all verify`.
3. [core] In a two-crate fixture, the branch-point run of a red test tests only the crates the branch selected.
   `cargo test -p fgos-coding --test all test_verbs`.
4. [core] A second red verify at another merge base keeps dependencies and compiles the fixture's own crate again; a held
   directory makes the run cold, not wrong. A fixture with no Cargo (shell checks, `cacheEnv: [TOOL_CACHE]`) gets the
   same directory twice; with `[]` none. `cargo test -p fgos-coding`.
5. [debt-ok] (not delivered, see phase 7) With `verify.reuse: true`, a check whose reads were not touched is `reused` with the earlier evidence path;
   one touched read path runs it; off by default; a shell-only fixture shows both.
   `cargo test -p fgos-coding --test all verify`.
6. [core] With ceiling 2, two tickets of different trees build in different directories, and a second ticket of the same
   worktree is refused by name. A shell-host fixture with no Cargo passes the same scene.
   `cargo test -p fgos-run-supervisor`.
7. [core] The doctrine says: after a green verify run `fgos land`; merge the target and verify again only when the land
   refuses. `rg -n 'land-base-overlap' domains/coding/AGENTS.md domains/coding/skills/fgos-coding-delivering`.
8. [core][live-proof: supervisor] On the activated release, the next red test run of a verify spends under 10 minutes at
   the branch point (an estimate; criterion 2's field gives the number).

## Non-goals

- Failing test names of other runners: the parser is being changed by plans 261229-1325 and 261229-1405. A runner other
  than cargo or node TAP never gets "trunk red"; open a row for a failing-names file in `FGOS_VERIFY_REPORT`.
- A land queue (`p-cafuievjnm`), a faster green test run, the `full-suite` queue limits, release run time.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Skip the unnamed rerun | coding-domain | at: packages/session-host/rust/src/release.rs; survivor: `mark_origins`, the one comparison |
| Branch-point selection, cache and reuse | coding-domain | at: domains/coding/rust/src/verify.rs; extends the verify verb |
| Cache and gate seat directory names | convention | at: packages/convention/rust/src/rules.rs; extends `buildDirectories` |
| Trim of the new directories | packaging-distribution | at: packages/distribution/rust/src/targets.rs |
| Seat directory of a gate step | run-supervisor | at: packages/run-supervisor/rust/src/head_request.rs; survivor: `recipe_command` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Doctrine: land first, merge only when refused](phase-01-doctrine.md) | - | domains/coding/AGENTS.md, domains/coding/skills/fgos-coding-delivering/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/** | 1 | draft |
| 2 | [Skip the rerun that cannot change the verdict](phase-02-skip-unnamed-rerun.md) | - | packages/session-host/rust/src/release.rs, packages/session-host/rust/tests/release.rs, domains/coding/rust/src/verify.rs, domains/coding/rust/src/settings.rs, domains/coding/rust/tests/verify.rs, core/config-standard/verify.yaml, core/config-schema/verify.schema.yaml | 1 | draft |
| 3 | [Rerun over the branch's selection](phase-03-narrow-the-rerun.md) | - | domains/coding/rust/src/test/plan.rs, domains/coding/rust/src/cli.rs, domains/coding/rust/tests/test_verbs.rs | 1 | draft |
| 4 | [Declare and trim the new directories](phase-04-declare-directories.md) | - | packages/convention/**, packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml | 2 | draft |
| 5 | [Warm branch-point build](phase-05-warm-branch-point.md) | 2, 3, 4 | domains/coding/rust/src/**, domains/coding/rust/tests/verify.rs, core/config-standard/verify.yaml, core/config-schema/verify.schema.yaml | 3 | draft |
| 6 | [Each gate seat builds in its own directory](phase-06-seat-directories.md) | 4 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/rust/tests/head_ticket_verb.rs, core/config-standard/release.yaml, core/config-schema/release.schema.yaml | 3 | draft |
| 7 | [Reuse a green check after the tree moved](phase-07-reuse-after-a-move.md) | 5 | domains/coding/rust/src/**, domains/coding/rust/tests/verify.rs, core/config-standard/verify.yaml, core/config-schema/verify.schema.yaml | 4 | withdrawn |
| 8 | [Integrate, activate, configure, measure](phase-08-integrate.md) | 1, 6, 7 | .fgos/config.yaml, docs/platform/run-supervisor/spec.md, docs/platform/convention/spec.md, docs/platform/packaging-distribution/spec.md, docs/platform/session-host/spec.md, changelog.d/261229-1515-verify-in-minutes-and-two-verify-seats.md, plans/261229-1515-verify-in-minutes-and-two-verify-seats/** | 5 | draft |

Today, in parallel: phases 1, 2, 3 (no file shared with 261229-1159). Phase 1 takes effect on land; 2 and 3 on the next
release. Waits: phases 4 to 6 for plan 261229-1159 to be on main (same files: Convention, `targets.rs`,
`head_request.rs`). Phase 2 edits `release.rs` near the work of 261229-1405: merge after that lands. Phase 7 may be left
out without blocking 8.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Reuse of an earlier green check (D1): not delivered | q-rpt3thd6xx |
| fgOS config: gate ceiling 2, memory percent 40, `verify.reuse` in `.fgos/config.yaml`, a protected config file (D2): not made | q-rpt3thd6xx |

### Split

Waves are cut by file collision with 261229-1159. Way back: revert, or set the keys back; only build output is outside Git.

The fgOS config change to `release.gate.ceiling: 2` is not made: the ceiling stays 1.

## Owner questions

q-rpt3thd6xx (approve-end-state): `Approve`, given by the owner in chat on 2026-12-30 after the code had landed. It approves the plan as delivered: reuse (D1) is not delivered and the fgOS config (D2) is not changed.

## Reality check

Reader: a fresh agent that did not write the plan, reading main after the code had landed (2026-12-30).
Worst case: criterion 8 (under 10 minutes at the branch point) is missed on the first red run after activation, because the persistent cache starts empty; a branch that selects the whole suite can miss it on later runs too.
Not checked: no build or test was run, so the named tests were read only; `authority check --plan` did not finish in time; the verify argv could not be resolved with `can-i` outside a head; whether the active release carries the code.

| finding | disposition |
|---|---|
| `p-bipmnlr7uh` asks for two release runs of different commits at once, shown by a test; no test runs two seats at once and the ceiling stays 1 | accepted: the row is listed under `keepOpen` |
| The Outcome still names reuse of checks, which was withdrawn | deferred: recorded in the closing report; the approved text is not edited |
| The tools table, footprint and phase rows describe the plan before delivery | deferred: recorded in the closing report |
| Phase 8 steps 2 and 5 were not done | deferred: row p-bgpcg6i5b7 |
| Criterion 8 does not exclude a cold cache or a whole-suite run | deferred: row p-bgpcg6i5b7 measures the warm run and says so |
| Criterion 4 says `[]` gives none; the code gives a cold private directory and no persistent one | deferred: recorded in the closing report; the approved criterion is not edited |
| Impact analysis was recorded as not queried; it is available now | rejected: the code has landed, so a blast-radius query would change nothing in this close |

## Risks and rollback

Revert the merge and activate a release without it; set `release.gate.ceiling` back to 1 first.
