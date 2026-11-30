---
contract: plan-v1
title: "Standardize agent CLI invocations and provider account config: the remaining cleanup"
status: done
priority: P1
blockedBy: []
footprint:
  - plans/261117-0833-standardize-invocation-and-account-config
  - packages/execution/rust/src
  - packages/execution/rust/tests
  - packages/execution/contracts/executor-model.v1.json
  - packages/execution/contracts/checks.v1.json
  - packages/execution/engine/src/assignment_runner
  - apps/fgos/src/wiring/unit_run_host
  - core/config-schema/runner.schema.yaml
  - core/config-standard/runner.yaml
  - packages/seat-binding/contracts/seat-binding.golden.v1.json
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
  - .fgos/config.yaml
  - test
  - .fgos/config.yaml
  - packages/execution/engine/tests/assignment_runner.rs
  - packages/execution/contracts/planning/resolve.json
base: 6e6d7e618cba71ba4463e92d5fcbb844fb3f61f1
host: fg-server2-jdp2bv
source:
  - plans/discussions/ds-wa4uh5fx2k-invocation-account-config-revalidate/DISCUSSION.md
  - p-w7ycay7zhm
created: 2026-11-17
lead: head:lead-forgent-261117-0833-standa-323fc
---

# Standardize agent CLI invocations and provider account config: the remaining cleanup

Why this plan was rewritten: the 2026-11-17 plan of the same name (one generic invocation per CLI
and transport, the account chosen only by the lease, one account inventory shape, the agy pane
brief fixed) is mostly landed. The revalidation discussion
`plans/discussions/ds-wa4uh5fx2k-invocation-account-config-revalidate/DISCUSSION.md` (§3 F1-F16)
split what is done from what is left, and decided (D-R2) to rewrite this `plan.md` to the remainder
instead of withdrawing it. Phases 0-6 and 8 stay in the table as `done` with their evidence; their
phase files and `decisions.md` (D1-D9, owner 2026-11-17) are history and are not reopened (D-R1).
The earlier title meant the whole migration; this one means only the tail.

Owner goal, unchanged: "Standardize and simplify how agent CLI invocations and provider accounts
are configured, while keeping flexibility when configuring accounts and invocations."

## Outcome

On fg-server2 (and, as named debt where no session reaches them, on fg-server and design-lap) the
global and project config carry no old invocation or account shape: no `runner.providers` shell, no
global invocation list that equals the standard, no launch fields under `runner.executor`, no
description that names a removed shape. In memory the default `runner.executor` is mounted as one
invocation like every other, so the runner has a single executor shape and no reader takes
entry-level `command`, `args`, `adapter` or `env` (p-w7ycay7zhm). The two pending live proofs (the
`gemini-lite` pool of mucdong at a low tier with its quarantine, and whether `agy-cli-bwrap` needs
`--new-project` for a writer) are run, or recorded as named debt.

## Acceptance criteria

Marks set by the owner (q-w6mxu4h26o answered A, 2026-11-29; DISCUSSION.md §4 D-R5).

1. [core] On fg-server2, `fgos config check --json` reports no `config-redundant-value` for
   `runner.executors.claude.invocations` or `runner.executors.gemini.invocations`, and no
   `runner.providers` key remains in `~/.fgos/config.yaml` (removed by `fgos config unset runner.providers --global`,
   after `fgos doctor --fix --only config-remove-empty-provider-accounts`); `fgos dispatch explain --for review` and `fgos dispatch explain
   --for code:implement` still bind a generic `-bwrap` invocation (phase 7).
2. [core] The default `runner.executor` is mounted as an invocation: after the change
   `rg -n 'get\("executor"\)' packages/execution/rust/src` shows no reader of its `command`, `args`,
   `adapter` or `env` as entry fields; `~/.fgos/config.yaml` on fg-server2 declares no
   `runner.executor.command` or `runner.executor.args`; `npm test` and `cargo test --workspace` are
   green (phases 9, 11, 13).
3. [core] In `.fgos/config.yaml`, `rg -n "xai-vantt|providers\.xai|omp-gemini" .fgos/config.yaml`
   returns nothing, no executor description names a removed invocation or account shape, and
   `fgos config check` reports no more findings than before (phase 10).
4. [debt-ok] Criterion 1 also holds on fg-server and design-lap. Each needs a session on that
   machine; if none reaches it inside this plan, the closing report records it as named debt (phase 13).
5. [debt-ok] `fgos dispatch probe-account --provider gemini --account mucdong --leg harness`
   answers `ok` at a low tier; a manual quarantine on mucdong, if one is still present, is lifted
   through its door after a direct-leg `ok`, never by editing `state.json` (phase 12).
6. [debt-ok] One real writer run through `agy-cli-bwrap` edits a file in a worktree. If it cannot
   without `--new-project`, the standard's `agy-cli-bwrap` args gain the flag with one owning proof
   (phase 12).

## Non-goals

- No more invocation renames (D-ADR0077 fixed `<cli>-<transport>[-bwrap]`).
- No change to the lease, ranking or quarantine algorithm (RUL106).
- No new config key, no `default: true` on an invocation, no new naming lint row (RUL104; the
  id-shape guard already exists, `dadf298533`).
- No change to the file shape of `runner.executor` or to the PATH detection contract
  (`packages/config/contracts/detected.v1.json`): only the in-memory mounting changes (phase 9).
- Not in scope, each its own backlog row: p-v2x355vbgr (decide and seat binding lean to gemini),
  p-l342hyqutt (a pin to an undeclared invocation name is not refused at load), p-sozeraj6zq and
  p-wrmq4pnasu (default head seats), p-n7k252st2o (code:implement fallback to deepseek fails refresh).
- The Node twins `credentialStoreOf` and `providerAccountInventory` stay (the authority records why:
  mailbox lane and head start; `packages/component-authority/model/doors/derive-executor-facts.yaml`).
- No writes to `ak`, `ck` or `rtk`; no global write on another machine without a session there; no
  hand edit of `~/.fgos/runtime/provider-capacity/state.json`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The default `runner.executor` mounted as one invocation of the executor registry (`with_default_executor` and its readers) | `derive-executor-facts` | The door already owns `withDefaultExecutor`; `fgos authority locate` returns component `runner` first. survivor: `derive-executor-facts`; retired: the entry-level `command`/`args`/`adapter`/`env` read of the mounted default in `packages/execution/rust/src/executor_config.rs` and `checks.rs` |
| Per-machine global cleanup through `fgos config unset <path> --global` and `fgos doctor --fix --only config-remove-empty-provider-accounts` | `config` | Existing doors only; no new verb. `fgos authority locate` returns component `config` |

No new component, decision kind, door or contract.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 0 | [Root-cause gate](phase-00-root-cause-gate.md) | - | plans/261117-0833-standardize-invocation-and-account-config/phase-00-root-cause-gate.md | 1 | done |
| 1 | [Fix agy-herdr brief delivery](phase-01-fix-agy-herdr-brief-delivery.md) (`dd26e81ddc`) | 0 | plans/261117-0833-standardize-invocation-and-account-config/phase-01-fix-agy-herdr-brief-delivery.md | 2 | done |
| 2 | [Review agy invocation args](phase-02-review-agy-invocation-args.md) (permissions via `--settings`, `d98436dd77`; `--new-project` moved to phase 12) | 0 | plans/261117-0833-standardize-invocation-and-account-config/phase-02-review-agy-invocation-args.md | 2 | done |
| 3 | [Retire legacy invocations in the global config](phase-03-retire-legacy-invocations-global.md) (fg-server2 generic ids, F7) | 0 | plans/261117-0833-standardize-invocation-and-account-config/phase-03-retire-legacy-invocations-global.md | 2 | done |
| 4 | [Naming rule, standard, specs](phase-04-naming-rule-standard-and-specs.md) (`c563c2f5e7` D-ADR0077, `dadf298533`, gemini via agy `7d744361cd`) | 0 | plans/261117-0833-standardize-invocation-and-account-config/phase-04-naming-rule-standard-and-specs.md | 2 | done |
| 5 | [One account inventory shape](phase-05-one-account-inventory-shape.md) (design-lap, fg-server2 p-ag76llwilb) | 3 | plans/261117-0833-standardize-invocation-and-account-config/phase-05-one-account-inventory-shape.md | 3 | done |
| 6 | [Delete legacy readers](phase-06-delete-legacy-readers.md) (done through S5: `b5d40d6ce2`, `9ebc239a9b`, `9702daec00`) | 5 | plans/261117-0833-standardize-invocation-and-account-config/phase-06-delete-legacy-readers.md | 4 | done |
| 8 | [Split the gemini pool](phase-08-split-gemini-pool-for-capped-account.md) (config applied; live probe moved to phase 12) | 0 | plans/261117-0833-standardize-invocation-and-account-config/phase-08-split-gemini-pool-for-capped-account.md | 2 | done |
| 7 | [fg-server2 global cleanup: redundant lists and provider shells](phase-07-owner-gated-cleanups.md) | - | plans/261117-0833-standardize-invocation-and-account-config/reports/phase-07-fg-server2-cleanup.md | 5 | done |
| 9 | [Mount the default executor as an invocation](phase-09-default-executor-as-invocation.md) (`fdd760f819`, `77e6959aa6`, `1f34681c75`, `73d835f954`; landed `8a230fb22c`) | - | packages/execution/rust/src, packages/execution/rust/tests, packages/execution/contracts/executor-model.v1.json, packages/execution/contracts/checks.v1.json, packages/execution/engine/src/assignment_runner, apps/fgos/src/wiring/unit_run_host, core/config-schema/runner.schema.yaml, docs/platform/runner/subcomponents/h-6979005beaf7/spec.md, test, `packages/execution/engine/tests/assignment_runner.rs`, `packages/execution/contracts/planning/resolve.json` | 5 | done |
| 10 | [Repo config description](phase-10-repo-config-description.md) (`c670aac543`, landed `0ff1187ac7`) | - | .fgos/config.yaml | 5 | done |
| 11 | [Drop the global default executor's launch fields](phase-11-drop-global-default-executor-launch.md) (unset 2026-11-30, release `sha256:1aa76b93e3c8`) | 9 | plans/261117-0833-standardize-invocation-and-account-config/reports/phase-11-default-executor-global.md | 6 | done |
| 12 | [Live proofs: mucdong low tier, quarantine, agy writer](phase-12-live-proofs.md) (criteria 5 and 6 named debt: agy quarantine has no probe to lift it) | 7 | core/config-standard/runner.yaml, packages/seat-binding/contracts/seat-binding.golden.v1.json, test/fixtures/committed-config.yaml, test/runner/execution/bind-committed-config.test.mjs, plans/261117-0833-standardize-invocation-and-account-config/reports/phase-12-live-proofs.md | 6 | done |
| 13 | [Integration and close](phase-13-integration-and-close.md) (regression fixes landed `4be77648b9`; criteria 4-6 named debt, [closing report](reports/phase-13-closing.md)) | 7, 9, 10, 11, 12 | plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md | 7 | done |

Waves 1-4 are the finished phases' historical order. Live phases: 7, 9 and 10 start at once (wave 5,
disjoint footprints: a report file, the execution crates and their tests, the repo config file);
11 needs 9 landed and activated; 12 needs 7 so the global gemini list is inherited from the standard
before any standard args change; 13 integrates. Phase 12's standard and golden files are written
only if the agy writer check fails without `--new-project`, and phase 9 owns `test` in an earlier
wave, so no two live phases in one wave share a path. Checked with `node scripts/plan-contract-check.mjs
--plan` (ok) and `fgos resource-check --plan` (accept, 0 findings; its one lexical collision, phases
9 and 12 on `test`, is across waves 5 and 6).

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| remove the global claude invocation list equal to the standard (phase 7) | fgos config unset runner.executors.claude.invocations --global --acknowledge-comment-loss --reason "equals the standard" | owner |
| remove the global gemini invocation list equal to the standard (phase 7) | fgos config unset runner.executors.gemini.invocations --global --acknowledge-comment-loss --reason "equals the standard" | owner |
| remove the empty runner.providers accounts keys (phase 7) | fgos doctor --fix --only config-remove-empty-provider-accounts | owner |
| remove the empty runner.providers shells left in the global config (phase 7) | fgos config unset runner.providers --global --acknowledge-comment-loss --reason "empty retired provider shells" | supervisor |
| read config findings and bindings after each global write (phases 7, 11, 13) | fgos config check --json | lead |
| confirm generic bindings (phases 7, 11, 13) | fgos dispatch explain --for review | lead |
| release and activate the landed default-executor change on fg-server2 (phase 9 to 11) | fgos release run | supervisor |
| remove the global default executor's launch fields (phase 11) | fgos config unset runner.executor --global --acknowledge-comment-loss --reason "the default executor is mounted from the detected invocation" | supervisor |
| probe mucdong on the harness leg at a low tier (phase 12, quota) | fgos dispatch probe-account --provider gemini --account mucdong --leg harness | lead |
| probe mucdong on the direct leg before lifting a quarantine (phase 12, quota) | fgos dispatch probe-account --provider gemini --account mucdong --leg direct --record | lead |
| one writer run through agy-cli-bwrap in a linked worktree (phase 12, quota) | fgos run "<edit one named file>" --provider gemini --capability execute --writes <file> --worktree <phase-12 worktree> | lead |
| full gate on the integrated tree (phase 13) | fgos release check --worktree <integrated worktree> | lead |
| remove superseded worktrees at close | fgos worktree remove --delivered-to main | supervisor |

`fgos can-i` (asked from the planner seat, 2026-11-29): the `config unset --global`, `doctor --fix`
and `dispatch probe-account` argvs match no row of the head permission table and answer `ask`, so
each files one owner question carrying its argv; the owner already approved exactly these writes
and at most 3 probes (q-w6mxu4h26o, A), so each ask is a confirmation, not a new decision. `fgos
release check` is allowed for a lead (`release check` row, native), `fgos release run` and `fgos
worktree remove --delivered-to` for the supervisor. The three probe and writer rows together stay
within the approved 3 quota-spending runs: phase 12 spends the direct probe only if a quarantine is
present, and skips the writer run if the probe budget is used.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| debt-ok marks on criteria 4-6, global writes on fg-server2 limited to the three cleanups, and at most 3 gemini probes | q-w6mxu4h26o |

### Split
Parallel by file boundary (repo code, repo config, global config) with one integration phase; no
staged release: the code change is one step with its old path deleted in the same change (L10),
reversible by reverting its merge commit, and the only outside-state writes (fg-server2 global
config) are each reversible from the backup taken in phase 7.

## Owner questions

- q-w6mxu4h26o — Invocation/account plan: most is already landed. Approve the remaining cleanup's
  marks, global writes and probes? The owner answered A in the shaper session (DISCUSSION.md §5,
  2026-11-29); the question store still showed it `open` when this plan was written, because the
  shaper cannot record answers. The planner asked the secretary to record it. The plan is not
  blocked on it: the answer is given, and phases 9 and 10 never depended on it. If a lead finds the
  store still `open` when phase 7 starts, it reads DISCUSSION.md §5 as the answer and asks the
  secretary again; it does not ask the owner.

No new owner question.

## Risks and rollback

| Risk | Proof point / mitigation |
|---|---|
| Unsetting a global invocation list changes bindings if the standard list differs in a way `config-redundant-value` does not see | Phase 7 runs `fgos dispatch explain` for review, code:implement, code:review, code:test and advise before and after, and restores the list from backup on any change |
| Unsetting `runner.executor` drops the global `--allowedTools` cargo grants of the default executor; the detected template carries none | Phase 11 records the before/after `fgos dispatch explain --for execute` and checks that no capability on fg-server2 resolves to the default executor; a run that needs the grants is served by an executor invocation, not the default |
| The in-memory mounting change alters which invocation a default run spawns | Phase 9's owning proof is the executor-model vector set (`packages/execution/contracts/executor-model.v1.json`) plus `golden_executor_model.rs`; the default's spawned argv must equal today's |
| Impact analysis is degraded or stale for the Rust crates | Phase 9 runs `fgos dispatch decide --for impact-analysis` first and cross-checks every reader with `rg` |
| `.fgos/config.yaml` is modified in the main checkout by another change | Phase 10 works in its own worktree from `base`; the land door meets any conflict |

Rollback: the repo phases revert by reverting their merge commits on main. The global writes revert
by copying back the backup of `~/.fgos/config.yaml` taken in phase 7 before the first write
(`.fgos/runtime/tmp/invocation-cleanup/`), then `fgos config check`.
