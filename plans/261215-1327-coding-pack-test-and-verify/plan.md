---
title: "Coding pack: test selection in Rust (`fgos coding test`) and `fgos coding verify`"
description: "Port the generic core of scripts/test-affected.mjs into the fgos-coding pack crate behind cargo and Node adapters, add `fgos coding verify` that runs the project's declared checks and records evidence keyed by tree hash, move every caller and delete the Node selector."
status: done
priority: P1
effort: 16h
branch: plan/coding-pack-verify-impl
tags: [refactor, infra, domain-pack, testing]
blockedBy: [261124-1026-harden-next-round, 261215-1220-land-trunk-transaction-only, 261215-1236-coding-pack-and-authority]   # order: harden → Plan 1 → Plan 2 → this plan (see "Rebased on harden-next-round")
blocks: []
source:
  - p-cdntao532p
created: 2026-12-15
---

# Coding pack: test selection in Rust and `fgos coding verify` ("Plan 3")

Decisions: `plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md` ("Test thuộc pack coding",
"Namespace route cho domain", "bin là phần cứng") plus the orchestrator's settled list (owner chose option (a):
rewrite the generic selector in Rust inside the pack). Process: AgentKit plan, no fgOS plan-v1 ceremony, no backlog
rows, no question store.

Written against the **end state of Plan 2** (`plans/261215-1236-coding-pack-and-authority/`) and **Plan 1**
(`plans/261215-1220-land-trunk-transaction-only/`, including its rollout step B). Plan 2 artifacts this plan depends on
are listed in "Depends on Plan 1 / Plan 2"; none of them exists on main today (verified 2026-12-15:
`domains/coding/rust` absent, `Cargo.toml` members still list `packages/component-authority/rust`).

## Re-plan 261217 (against origin/main `6ee377a190`)

Plan 2 (`plans/261215-1236-coding-pack-and-authority`), Plan 1 step B (`f8600de88f`: project `land:` became
`verify:`, `protectedConfigPaths` holds `verify`) and harden-next-round (all Node `src/` and `bin/` deleted) are on
main. What that changes:

| Phase | Status | Retarget |
|---|---|---|
| 1 | done in place | inventory holds (selector files unchanged since Plan 2 phase 4 added `domains/` and `fgos-coding`). The harness replays cases in a scratch **clone** under `$TMPDIR`, not a linked worktree: the Rust side reads `verify.tests` from the trusted main checkout, which for a linked worktree is the real main checkout (no values there before A2); the clone is its own main checkout and gets a copy of the live dep map |
| 2-5 | to do | as written; the pack crate exists (`domains/coding/rust`, tests aggregated in `tests/all.rs` with `autotests = false`, so each new test file is a `#[path]` module there) |
| 6 | shrunk | harden deleted the recursion guard (`RECURSION_GUARD_VAR` has no Rust user left; `legacy_exec.rs` no longer sets it), so `child_env.rs` holds only `HOST_BIN_VAR` and `scrub_host_set` removes that one variable; the pack lane (`apps/fgos/src/pack_exec.rs`, there is no `child_exec.rs`) and `domains/coding/rust/src/host.rs` use the one constant. `--dir` before `--` and the sub-less verb check stay |
| 7-9 | to do | lib.rs/main.rs/cli.rs are edited by the phase that adds each module (one implementer, so the "local uncommitted `mod` line" step is dropped); the `coding` route row forwards the whole prefix (`pack: coding`), so phase 9 edits no route data |
| 10 | partly host step | compile, parity, regenerate and tests run here; land A, `fgos release run` and activation are host steps of the landing session |
| A2 | folded into A when the activated release tolerates the keys (checked in phase 10) | |
| 11-13 (step B) | **not done: named debt** | B switches `release.checks` to `fgos coding test run` and deletes the Node selector. It needs A's release activated first (main's recipe would name a verb no activated release has); its reverse path (revert B, Node path back) is real, but it cannot be proven green from this branch. Carried as one follow-up with its host steps in the closing report |

## Outcome

- The pack crate `fgos-coding` (`domains/coding/rust`) gains module `test` (selection core + cargo adapter + Node
  adapter + run orchestration) and module `verify`. Verbs, declared in `domains/coding/pack.yaml`:
  - `fgos coding test plan [--base <ref>] [--defer-over <s>] [--json]`
  - `fgos coding test run [--base <ref>] [--only node|rust] [--defer-over <s>] [--record] [-- <runner args>]`
  - `fgos coding test refresh [-- <runner args>]`, `fgos coding test report` (the Node `build` mode is not ported)
  - `fgos coding verify [--base <ref>] [--json]`: runs the project's `verify.checks` (in order, fail-fast, no shell)
    in the branch worktree and writes evidence `{tree, head, base, mergeBase, checksDigest, testsDigest, checks[],
    passed}` to `<main checkout>/.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest12>.json`.
- What is fgOS-specific stays with the fgOS project and is **declared** in `.fgos/config.yaml` under `verify.tests`
  (runner command, test file globs, CPU-weight file, artifact→package table) and `verify.checks`; both read only from
  the trusted main checkout (a branch never chooses the policy its own evidence records).
  `scripts/run-tests.mjs` (+ recorder, queue, shards, timing, proof inventory) stays as the fgOS project's own runner,
  reached through `verify.tests.node.run` and an env protocol whose variable names do not change.
- `scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs` and `test/scripts/test-deps.test.mjs` are deleted; every
  caller (release checks, DoD instruction, plan contract, coding doctrine, how-to, reading map, component model)
  names `fgos coding test …` / `fgos coding verify` (L10, in step B).
- Rollout in three lands: A (code + schema, nothing calls it), A2 (the fgOS config values; folded into A when the
  pre-A release tolerates the keys), B (callers switched, Node selector deleted).

## Behaviour inventory (summary; full table with owning proofs in phase 1)

| Behaviour (today, Node) | Class | Rust home (phase) |
|---|---|---|
| crate graph from `cargo metadata --no-deps --offline` (deps vs dev-deps) | generic | `test/cargo.rs` (2) |
| changed crate dirs: longest owner, `tests/`/`benches/`/`examples/` test-only, package-root rule, own-`Cargo.lock` workspace skipped, manifest → whole workspace | generic (prefixes derived from crate dirs; `components/` stops widening to the workspace: the one intended difference) | `test/cargo.rs` (2) |
| artifact closure + dev-dep test closure; rust reach reasons | generic | `test/cargo.rs` (2) |
| test discovery, importer graph (relative specifiers), importer closure through edges new since the map's sha | generic Node adapter (globs fgOS → config) | `test/node.rs` (3) |
| dep map v1: fold records, normalize deps, packed storage, merge passing files, legacy `recorded`, atomic write, writer lock (now the holder-lock leaf `test-deps-map`), torn-line tolerant records | generic (artifact table fgOS → config) | `test/depmap.rs` (3) |
| changed paths since merge-base (committed/staged/unstaged/untracked, renames both halves, symlinked `node_modules`/`target` ignored), range changes | generic | `test/changes.rs` (4) |
| select with reasons, unmapped, untouched; defer heavy by CPU weight ≥ 20 s; audit (misses, drift); run summary | generic (weights file fgOS → config) | `test/select.rs` (4) |
| plan: full when base/map/no-change; `FGOS_RELEASE_BASE` default base; text + JSON | generic | `test/plan.rs` (7) |
| run: job shape, heavy rule (≥100 files, workspace, ≥6 crates) → `full-suite` lock across both children, node child gets `FGOS_FULL_SUITE_QUEUE_HELD=1`; record merge; rerun ≤10 failing files once (flaky); `cargo test -p …`/`--workspace`; metrics line; refresh + audit line; report; queue opt-outs `FGOS_FULL_SUITE_QUEUE_HELD=1` / `FGOS_FULL_SUITE_QUEUE=off` | generic | `test/run.rs` (7) |
| `build --from --out` CLI mode | generic, no caller | removed (`refresh` builds the map) |
| "stage the Node lock driver before queueing" | Node-only mechanism | retired (Rust takes the lock natively) |
| `node scripts/run-tests.mjs <files> <rest>` as the Node runner; recorder preload; reporter writing failing files | fgOS project | stays in `scripts/`; declared `verify.tests.node.run`; env names `FGOS_TEST_FAILED_FILES_TO`, `FGOS_TEST_DEP_RECORD_TO`, `FGOS_FULL_SUITE_QUEUE_HELD` unchanged |

## Generic vs fgOS-specific: what stays with the fgOS project

Stays (fgOS project runner, invoked through config): all of `scripts/run-tests.mjs` (git-addon staging, dev host,
run roots, watchdog, git-config guard, write witness, case counts, memory sizing, shards, reporter),
`scripts/lib/test-dep-recorder.mjs` (a Node preload hook; cannot be Rust), `scripts/lib/full-suite-queue.mjs`
(`npm test` still queues itself), `scripts/lib/test-{file-cpu,file-watchdog,git-config-guard,shards}.mjs`,
`scripts/merge-test-shards.mjs`, `scripts/test-timing.mjs`, `scripts/test-proof-inventory.mjs`,
`test/suite-baseline.json` (weights file). Nothing of `run-tests.mjs` moves: its generic-looking parts (discovery,
reporter) are the runner's own, and the pack's contract with any runner is the env protocol (RUL104).

Declared fgOS values (`.fgos/config.yaml`, land A2): `verify.tests.node.run: [node, scripts/run-tests.mjs]`,
`verify.tests.node.weights: test/suite-baseline.json` (`node.files` left at its default `test/**/*.test.mjs`),
`verify.tests.rust.artifacts: {fgos: fgos, fgctl: fgctl, fgos.node: fgos-node-addon, libfgos_node_addon.so: fgos-node-addon, fgos-coding: fgos-coding}`,
and `verify.checks` (authority `--diff`, fmt, citation drift, `fgos coding test run`; no selectors check: harden deleted
`scripts/export-command-selectors.mjs`).

## Interface contract (frozen; every phase codes against it)

All paths under `domains/coding/rust/src/`. Types are plain Rust; JSON field names follow today's Node output exactly
(camelCase), so `plan --json` data and the dep map file are equal, after parsing, to the Node selector's.

| Item | Shape | Owner phase |
|---|---|---|
| `test/cargo.rs` | `Crate{name,dir,deps,dev_deps}`; `workspace_crates(root)->Result<Vec<Crate>,String>`; `RUST_SOURCE_FILES`; `source_prefixes(crates:&[Crate])->Vec<String>`; `is_rust_source(path,prefixes)->bool`; `CrateDirs{source,test_only}`; `changed_crate_dirs(paths,crate_dirs,prefixes,is_other_workspace:&dyn Fn(&str)->bool)->Option<CrateDirs>`; `Affected{artifacts,tests}`; `affected_crates(paths,crates,prefixes,is_other_workspace)->Option<Affected>`; `RustReach{crates:Option<Affected>,why:String}`; `rust_reach(paths,root,graph:&dyn Fn(&Path)->Result<Vec<Crate>,String>)->RustReach` | 2 |
| `test/node.rs` | `discover_tests(root,globs:&[String])->Vec<String>` (repo-relative, sorted, never through a symlinked dir); `Importers=BTreeMap<String,BTreeSet<String>>`; `importer_graph(root)->Importers`; `importer_graph_of(files,read:&dyn Fn(&str)->Option<String>)->Importers`; `with_importers(paths,&Importers,is_new:&dyn Fn(&str,&str)->bool)->Vec<String>`; `import_edge_new_since(read_at:Option<Box<dyn Fn(&str)->Result<Option<String>,String>>>)->Box<dyn Fn(&str,&str)->bool>`; `is_js(path)` | 3 |
| `test/depmap.rs` | `DEP_MAP_VERSION=1`, `DEP_MAP_PATH=".fgos/runtime/test-deps.json"`; `Record{owner,deps}`; `DepMap{sha,generated_at,updated_at,recorded:BTreeMap<String,Option<String>>,tests:BTreeMap<String,Vec<String>>}` (spelled out); `normalize_dep(dep,artifacts)->Option<String>`; `read_records(path)`; `build(records,sha,generated_at,artifacts)`; `merge(base,records,passed,recorded_at,artifacts)`; `read(path)->Result<DepMap,String>`; `write_atomic(path,&DepMap)` (packed v1 JSON via `fgos_durable_file::replace_durably`); `with_lock(wait,f)` over holder-lock leaf `test-deps-map` | 3 |
| `test/changes.rs` | `Change{path,status,source,renamed_from,renamed_to}` (`source`: committed/staged/unstaged/untracked/range/importer); `Collected{merge_base,changes}`; `collect_changed(root,base)->Result<Collected,String>`; `collect_range(root,from,to)->Result<Vec<Change>,String>`; `text_at_revision(root,rev)->Box<dyn Fn(&str)->Result<Option<String>,String>>`; `tree_of(root,rev)`; `status_clean(root)->Result<Vec<String>,String>` (dirty paths, same symlink exclusions) | 4 |
| `test/select.rs` | `Selection{selected,reasons,unmapped,untouched}`; `select_affected(map_tests,changes,all_tests,rust_crates:Option<&[String]>)`; `DEFER_OVER_SECONDS=20.0`; `defer_heavy(selected,reasons,weights,defer_over)->(run,deferred)`; `audit_selection(old,new,changes,all_tests,rust_crates,failed)->AuditSelection{selected,misses,drift}`; `summarize_runs(&[Value])->Value` | 4 |
| `settings.rs` | `TestSettings{node_run:Option<Vec<String>>,node_files:Vec<String>,node_weights:Option<String>,rust_artifacts:BTreeMap<String,String>}`; `VerifyCheck{name,run:Vec<String>}`; `tests_digest(&TestSettings)`; `test_settings(root)`, `verify_checks(root)`, `weights(root,&TestSettings)->BTreeMap<String,f64>` — all through `fgos_config::provider::effective_value` | 5 |
| `fgos_host_runtime::child_env` | `RECURSION_GUARD_VAR` (moved from apps/fgos), `HOST_BIN_VAR="FGOS_HOST_BIN"`; `scrub_host_set(cmd:&mut Command)` removes exactly those two; the pinned state root is never removed | 6 |
| host pack lane | `--dir <root>` is inserted **before** the first `--` token, never appended after it | 6 |
| `test/plan.rs` | `PlanOutcome` serialising to today's JSON (`full`,`why`,`allTests`,`paths`,`mapSha`,`refreshedEntries`,`selected`,`reasons`,`unmapped`,`untouched`,`run`,`deferred`,`crates`,`rustWhy`); `plan(&PlanInput)->PlanOutcome`; `render_text(&PlanOutcome)->String` (today's lines); `audit(...)->Value` | 7 |
| `test/run.rs` | `RunArgs{base,only,defer_over,record,rest}`; `RunPorts{spawn:&dyn Fn(&ChildSpec)->i32, queue:&dyn Fn()->Result<Box<dyn Drop>,String>, runtime:PathBuf}`; `run`, `refresh`, `report`; refusals `node-runner-undeclared`, `artifacts-undeclared`; constants `HEAVY_NODE_FILES=100`, `HEAVY_CRATES=6`, `RERUN_LIMIT=10`, env names above, `RUN_METRICS_PATH=".fgos/runtime/test-affected-runs.jsonl"`, `AUDIT_PATH=".fgos/runtime/test-affected-audit.jsonl"` | 7 |
| `verify.rs` | `Evidence{v:1,tree,head,base,mergeBase,checksDigest,testsDigest,at,passed,checks:[{name,argv,exit,seconds}]}`; `verify(root,base,&[VerifyCheck],&VerifyPorts)->Result<Evidence,Refusal>`; `EVIDENCE_DIR=".fgos/runtime/coding/verify"` (file `<tree>/<mergeBase>-<checksDigest12>.json`); refusals `verify-checks-undeclared`, `verify-base-unresolvable`, `verify-tree-dirty`, `verify-tree-changed`, `verify-nested` | 8 |
| pack verbs | `pack.yaml` entries `test` (subs `plan`,`run`,`refresh`,`report`) and `verify`; no permission rows (never forwarded to the supervisor); envelope `fgos.v1` with `--json`; usage exit 2 | 9 |
| config keys | `verify.checks`, `verify.tests.node.{run,files,weights}`, `verify.tests.rust.artifacts`; all read from the trusted main checkout like `verify.regenerate` (`x-fgos-sensitivity: command` on `checks` and `node.run`; `tests.*` `x-fgos-scope: project-only`); `files`/`weights` project-relative only | 5 |

Child processes: the `node` runner and `cargo` get the caller's environment minus the recursion guard and
`FGOS_HOST_BIN` (`scrub_host_set`); verify checks get the caller's environment plus `FGOS_CODING_VERIFY_DEPTH=1` (a
nested `fgos` from a check stays a nested call). All: stdin closed, stdout/stderr inherited, cwd = the resolved root,
own process group with signals forwarded, no shell.

## Phases and waves

| Phase | Name | Wave | Owned files (summary) | Depends on |
|---|---|---|---|---|
| 1 | [Facts inventory and parity cases](./phase-01-facts-and-parity-cases.md) | 1 | plan dir only: `reports/parity-cases.txt`, `reports/parity-selector.mjs` | Plan 2 landed |
| 2 | [Cargo adapter](./phase-02-cargo-adapter.md) | 1 | `src/test/cargo.rs`, `tests/test_cargo_adapter.rs` | Plan 2 landed |
| 3 | [Node adapter and dependency map](./phase-03-node-adapter-depmap.md) | 1 | `src/test/node.rs`, `src/test/depmap.rs`, `tests/test_depmap_lock.rs`, one leaf in `packages/holder-lock/contracts/lock-registry.v1.json` | Plan 2 landed |
| 4 | [Changes and selection rules](./phase-04-changes-selection.md) | 1 | `src/test/changes.rs`, `src/test/select.rs`, `tests/test_changes_git.rs` | Plan 2 landed |
| 5 | [Config keys and settings reader](./phase-05-config-settings.md) | 1 | `core/config-standard/verify.yaml`, `core/config-schema/verify.schema.yaml`, config crate goldens, `src/settings.rs` | Plan 1 step B, Plan 2 landed |
| 6 | [Host child env and `--` ordering](./phase-06-host-child-env.md) | 1 | `packages/host-runtime/rust/src/{child_env.rs,lib.rs}`, `apps/fgos/src/{child_exec.rs,pack_exec.rs,legacy_exec.rs,invocation_doors.rs,wiring/gateway_control.rs}`, `apps/fgos/tests/pack_route.rs` | Plan 2 landed |
| 7 | [Plan, run, refresh, report](./phase-07-plan-run-orchestration.md) | 2 | `src/test/{mod.rs,plan.rs,run.rs}`, `tests/test_run.rs` | 2, 3, 4, 5, 6 |
| 8 | [Verify and evidence](./phase-08-verify-evidence.md) | 2 | `src/verify.rs`, `tests/verify.rs` | 4, 5, 6 |
| 9 | [CLI, pack.yaml, changelog A](./phase-09-cli-pack-manifest.md) | 2 | `domains/coding/pack.yaml`, `src/{main.rs,cli.rs,lib.rs}`, `domains/coding/rust/Cargo.toml`, `tests/test_verbs.rs`, `changelog.d/<A>.md`; conditional: the `coding` row of `command-routes.json` | 7, 8 (contract; compiles after merge) |
| 10 | [Integration A: parity, land, release, A2](./phase-10-integration-step-a.md) | 3 | `Cargo.lock`, regenerated outputs, merge resolution; lands A and A2 (phase 11 commit 1) | 1-9, 11 commit 1 |
| 11 | [fgOS project switch and deletions](./phase-11-project-switch-deletions.md) | 1 (prepare) / 4 (land) | `.fgos/config.yaml`, `scripts/run-tests.mjs` and `scripts/lib/test-dep-recorder.mjs` (comments), deletions, Node test moves (`test/scripts/run-tests.test.mjs`, `test/distribution/native-addon.test.mjs`, new `test/scripts/test-dep-recorder.test.mjs`), `test/node-files-baseline.txt`, `packages/session-host/rust/src/release.rs` (comment) | prepare now; lands after 10's release is activated |
| 12 | [Doctrine, docs, model, changelog B](./phase-12-doctrine-docs-model.md) | 1 (prepare) / 4 (land) | `core/instructions/definition-of-done.md`, `core/skills/_shared/plan-contract.md`, `domains/coding/**` doctrine, docs, model, `changelog.d/<B>.md`, regenerated skills/AGENTS.md | same as 11 |
| 13 | [Integration B: switch, prove, land](./phase-13-integration-step-b.md) | 4 | merge resolution, census, regenerated outputs | 10 activated, 11, 12 |

**Parallelism.** Wave 1 runs seven phases at once (1, 2, 3, 4, 5, 6 code; 11, 12 text prepared on their own
branches). Phases 2-4 are pure modules with no cross-imports; each compiles alone after adding its `mod` line to a
throwaway local `lib.rs` edit that is **not** committed (phase 7 owns `test/mod.rs`, phase 9 owns `lib.rs`). Wave 2
(7, 8, 9) merges the wave-1 branches it depends on first. No file appears in two phases. Generated files belong to the
integration phase of their step.

**Staged rollout (why; red team R13 kept it, reasons below).** Step B's `release.checks` call `fgos coding test`,
which only an activated release has, and its config values use keys the activated release must already know.
Step A (phases 2-10) adds the verbs and schema while nothing calls them, then ships through a normal
`fgos release run` (its checks still use the Node selector, which still exists). A2 lands the fgOS values of the
trusted-root keys (unused by every existing caller). Step B (11-13) moves every caller and deletes the Node selector in
one land (L10: the old path is removed in the same change that moves its callers; between A and B the new verbs exist
unused, so there is no twin in use). A single land would put a release recipe on main whose own checks name a verb no
activated release has, so the next `fgos release run` could not certify it; reversing a single land is also harder
than reversing A (nothing calls it) or B (one revert restores the Node path, as A stays).

## Depends on Plan 1 / Plan 2 (artifacts named)

- Plan 2: crate `fgos-coding` at `domains/coding/rust` (lib `fgos_coding`, bin `fgos-coding`), its `src/{main.rs,cli.rs}`
  argv projection from the embedded `pack.yaml`, `fgos_host_runtime::{envelope,packs,cli_args}`, route kind
  `domain-pack`, `apps/fgos/src/{child_exec.rs,pack_exec.rs}` (`host_child_command`, `--dir <resolved root>`),
  `domains/coding/pack.yaml` (`contract: domain-pack.v1`, `permissions: {}`), `entries.packs.coding` staging,
  dev-host staging of `fgos-coding`, `fgos-config` feature `host-provider` for the pack, component `coding-pack`
  (owns `domains/coding/rust/`) and `test-tooling` (owns `scripts/test-affected.mjs`, `scripts/lib/test-*.mjs`,
  `scripts/run-tests.mjs`), `scripts/lib/test-deps.mjs` knowing `domains/` and `fgos-coding` (Plan 2 phase 4).
- Plan 1: config section `verify` (`core/config-standard/verify.yaml`, `core/config-schema/verify.schema.yaml`,
  `verify.regenerate`), `protectedConfigPaths` holding `verify`, the trusted-root rule for `verify.regenerate`, the
  "Pre-land verification" step list in `domains/coding/AGENTS.md`, `plan-contract-check.mjs --plan <dir> --base <ref>`,
  land without gates. Plan 1 **step B** (project config `land:` → `verify:`) must be on main before phase 5 lands.

## Collisions and order

| File | Plan 1 / Plan 2 edit | This plan | Resolution |
|---|---|---|---|
| `scripts/lib/test-deps.mjs` | Plan 2 ph 4 adds `domains/`, `fgos-coding` | deleted (ph 11) | after Plan 2; the values move to `verify.tests.rust.*` |
| `core/config-standard/verify.yaml`, schema | Plan 1 ph 3 creates | adds `checks`, `tests` (ph 5) | after Plan 1 lands |
| `.fgos/config.yaml` | Plan 1 step B (`verify:`), Plan 2 ph 9 (`release.checks` authority entry) | `verify.checks`, `verify.tests`, `release.checks` (ph 11) | after both; edit post-Plan-2 text |
| `domains/coding/AGENTS.md` pre-land steps | Plan 1 ph 5 writes steps (3)-(4) | steps (3)-(4) → `fgos coding verify` (ph 12) | after Plan 1 |
| `core/skills/_shared/plan-contract.md`, `ready-plan-runs-unattended.md` | Plan 1 ph 5, Plan 2 ph 9 | `:182` selector sentence only (ph 12) | after both |
| `apps/fgos/src/{child_exec,pack_exec,legacy_exec}.rs`, `tests/pack_route.rs` | Plan 2 ph 6 creates/edits | env constant, `--` ordering (ph 6) | after Plan 2 |
| `domains/coding/pack.yaml`, `src/{main,cli,lib}.rs`, crate `Cargo.toml` | Plan 2 ph 2 creates | new verbs, modules (ph 9) | after Plan 2 |
| `packages/component-authority/model/components.yaml`, `doors/parse-cli-arguments.yaml` | Plans 1, 2 edit | `test-tooling` paths, door path (ph 12) | after both |
| `scripts/run-tests.mjs` | Plan 2 ph 4 (one line) | two comments (ph 11) | after Plan 2 |
| `test/scripts/run-tests.test.mjs` | — | one test retired, one moved in, closure check retargeted (ph 11) | — |
| harden rows | see "Rebased on harden-next-round (2026-12-15)" below | | |

Order: harden-next-round → Plan 1 (incl. step B) → Plan 2 → this plan's wave 1. If Plan 1's step B is late, phases
2-4, 6 may still start (they touch no Plan 1 file); phase 5 waits.

## Rebased on harden-next-round (2026-12-15)

**Precondition: start only after harden-next-round, Plan 1 and Plan 2 have landed on main; at start, re-run the
collision check of this section against main** (for each read tip `T` in `d59cfa87d6` `f46d942c4a`: `git diff --name-only "$T" origin/main` intersected with
every owned file in the phase table and every file this section cites; any hit is re-read and its phase updated in
place), plus the stop-checks in phases 5 (`protectedConfigPaths` holds `verify`), 6 (pack lane takes a sub-less verb)
and 9 (`coding` route row shape).

Read: `plan/harden-next-round` `f46d942c4a` and `plan/harden-next-round-side` `d59cfa87d6` (merge base with main
`b7c0fa4f77`; they diverge: side has 7 commits the other lacks, the other has `f46d942c4a`); end state = their union.
Commits that touch this plan's files: `2a167d7ad7` (verb manifest and route table hand-edited data;
`export-command-selectors.mjs` deleted, dropped from the land gate and the regenerate run), `e85454da6c`
(head-request answered natively; `src/session-host/head-request.mjs` deleted), `3e784ff4b7` (gateway runner endpoints
deleted), `f9f14f5709` (coding skills and task specs off the Work verbs, D-ADR0093), `b06caf4938` (workflow status
native), `9322342ad6`, `f46d942c4a` (door `parse-cli-arguments` gains two entries).
Unchanged by harden: `scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, `scripts/lib/test-dep-recorder.mjs`,
`scripts/run-tests.mjs`, `scripts/lib/full-suite-queue.mjs`, `scripts/lib/git-addon-stage.mjs`,
`test/scripts/{test-deps,run-tests,full-suite-queue}.test.mjs`, `test/distribution/`, `core/instructions/definition-of-done.md`,
`core/skills/_shared/plan-contract.md`, `domains/coding/AGENTS.md`, `domains/coding/instructions/coding-verification-discipline.md`,
`core/config-standard`, `core/config-schema`, `packages/session-host/contracts/head-permissions.v1.json`,
`packages/session-host/rust/src/release.rs`, `packages/host-runtime/rust/src/{lib.rs,cli_args.rs}`,
`packages/holder-lock/rust/src/port.rs`, `apps/fgos/src/legacy_exec.rs`, `.github/workflows/*` (still no selector call).

| File | Harden change | This plan's change | Applied in |
|---|---|---|---|
| `scripts/export-command-selectors.mjs` | deleted (`2a167d7ad7`) | `verify.checks` drops `selectors` (four checks); regenerate is main's `verify.regenerate.run`, never a hand-copied chain | 10, 11, 12, plan |
| `.fgos/config.yaml` | land gate loses the selectors check and `mailbox-behaviour-v7n.test.mjs`; regenerate run and files lose the selector step and the two JSON contracts | `release.checks` entries now at `:443-459`; edit post-harden, post-Plan-1, post-Plan-2 text | 11 |
| `test/node-files-baseline.txt` | ~75 lines removed | selector lines now `:53` (`test-deps.mjs`), `:75` (`test-affected.mjs`); remove by path | 11 |
| `domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md`, `domains/coding/task-specs/implement-item.md` | rewritten off the Work verbs | selector mention now `:57` / `:26`; no `fgos edit … --verify` example | 12 |
| `packages/component-authority/model/doors/parse-cli-arguments.yaml` | two entries added after the `test-affected.mjs` entry | drop only the `test-affected.mjs` entry | 12 |
| `packages/holder-lock/contracts/lock-registry.v1.json` | one note changed | new leaf appended as its own entry | 3 |
| `apps/fgos/src/routing.rs` | `--` checks moved to `:202,937` | citation only | 6 |
| `apps/fgos/src/{invocation_doors.rs,wiring/gateway_control.rs}` | kept; still import `RECURSION_GUARD_VAR` from `legacy_exec` | now named owned files of phase 6 (were "found by rg") | 6, plan |
| `packages/run-supervisor/rust/src/head_request.rs` | +343 lines; release-check behaviour unchanged | citations `:4122-4145`, `:4137-4139`, `:4054` | 13 |
| `packages/host-runtime/contracts/command-{routes,manifest}.json` | hand-edited data | conditional `coding`-row edit owned by phase 9 | 9 |
| `scripts/lib/test-dep-recorder.mjs` | unchanged (pre-existing gap found on re-check) | header comment edited so AC5's sweep is clean | 11 |
| `packages/git/contracts/mutation-census.v1.json` | regenerated by harden | drops the two selector entries at phase 13's regenerate, before the sweep | 13 |
| `Cargo.toml` | member `packages/workflow/rust` added | none (Plan 2 adds `domains/coding/rust`) | — |

Harden phases still **parked** at the read commits (5d-5r: Work verbs, store core, Node facades, `bin/` + `src/`,
release without Node). If any of them lands before this plan starts, these collide and the start-time check must
resolve them: 5q shrinks `apps/fgos/src/legacy_exec.rs` (phase 6 moves the constant from wherever it lives); 5o deletes
`src/holder-lock/` that `scripts/lib/full-suite-queue.mjs:27` imports and closes the Node entries of
`parse-cli-arguments` (phase 12 req 7 becomes "if present"); 5m edits `lock-registry.v1.json` (phase 3 appends);
5d-5p each rewrite `test/node-files-baseline.txt` and `test/suite-baseline.json` (phase 11 edits by path; the weights
file shape `fileCpu` is what phase 5/7 rely on). The parity harness tolerates paths absent at the branch point
(phase 1 req 3).

Plan 1 (read 2026-12-15): adds `verify` to `protectedConfigPaths` (phase 5 stop-check expects it). Main `4745976c30`:
`runner.confinement.regenerateChain` defaults true, so integration units regenerate in their own seat (phase 10
step 6). Validation log V2 and V5 below cite pre-harden lines; the phases carry the current ones.

## Parity strategy

Before the Node selector is deleted, phase 10 proves the Rust selector chooses the same tests on this repository:
1. Cases (phase 1): the last 40 first-parent code commits of `origin/main` at the branch point (paths classified like
   `plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs`) plus 8 probes (doc-only; `Cargo.lock`;
   one crate's `tests/` only; one JS module with transitive importers; a new JS import edge; `components/` file;
   `domains/coding/rust/src` file; `apps/fgos-gateway` file).
2. Harness (`reports/parity-selector.mjs`, written in phase 1): a scratch linked worktree `S` of the branch point
   (outside the repo, `${TMPDIR:-/tmp}/fgos-work/`), one local commit putting step B's `.fgos/config.yaml` in place,
   then per case: replay the case's path operations (M: append a newline, A: create, D: delete, E: append a given
   line; renames as D+A; an op on a path absent at the branch point is skipped, phase 1 req 3), commit with hooks off (`-c core.hooksPath=/dev/null commit --no-verify`: throwaway
   commits, never pushed), run `node scripts/test-affected.mjs plan --base HEAD~1 --json` and
   `<target>/debug/fgos-coding test plan --base HEAD~1 --json --dir S`, compare, `git -C S reset --hard HEAD~1`.
   Both read the same live map of the main checkout; the harness records the map's `sha`/`updatedAt` before and after
   each case and repeats a case whose map changed. `FGOS_RELEASE_BASE` unset.
3. Equal means: `full`, `selected`, `run`, `deferred`, `unmapped`, `untouched`, `crates.artifacts`, `crates.tests`
   and every `reasons[test]` string identical; `why`/`rustWhy` identical except text after `(` in an error.
   One accepted difference, classed `intended` by the harness: a path under a top-level directory that holds no crate
   (`components/`) no longer widens to the whole Rust workspace. Any other difference is fixed in Rust before land.

## Acceptance criteria

- [core] AC1 Parity: `reports/parity-<date>.md` (phase 10) shows all 48 cases equal or `intended` (definition above).
- [core] AC2 Every generic behaviour in the phase-1 inventory has one owning Rust test named there; every retired Node
  test names its Rust owner or "behaviour removed" (removed: "stage the lock driver", the `build` CLI mode).
- [core] AC3 `fgos coding test run --base <ref>` runs the selected Node files through `verify.tests.node.run` and
  `cargo test -p …` for the reached crates, holds the `full-suite` lock across both for a heavy job, reruns ≤10 failing
  files once, and appends one metrics line; takes no lock under `FGOS_FULL_SUITE_QUEUE_HELD=1` or
  `FGOS_FULL_SUITE_QUEUE=off`; refuses `node-runner-undeclared` (test files, no runner) and `artifacts-undeclared`
  (record without the table); forwards a signal to its children before releasing the lock (owning proofs
  `tests/test_run.rs`); one real process proof through the binary (`tests/test_verbs.rs`).
- [core] AC4 `fgos coding verify` on a clean worktree runs every `verify.checks` entry and writes
  `<main>/.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest12>.json` with `passed`, `checksDigest` and
  `testsDigest`; refuses a dirty tree, a tree changed by a check, an unresolvable base, an empty `verify.checks` and a
  nested call by code; exit 1 on a failing check (owning proofs `tests/verify.rs`).
- [core] AC5 Step B: `git grep -nE "test-affected\.mjs|lib/test-deps\.mjs" -- . ':!plans' ':!CHANGELOG.md'` prints only
  decision-history paragraphs (`docs/platform/git/spec.md`, `docs/platform/run-supervisor/spec.md`), run after phase 13's
  regenerate (census, rendered skills, `rules.json`); the three Node files are gone; `release.checks` and the coding doctrine name `fgos coding test run` / `fgos coding verify`.
- [core] AC6 Config: the five keys are registered in `core/config-standard/verify.yaml` and
  `core/config-schema/verify.schema.yaml`; `checks` and `tests.*` come only from the trusted main checkout, never from
  the global layer (config golden test); `files`/`weights` refuse absolute or escaping paths; `fgos config show
  verify.tests` answers on the dev host.
- [core] AC7 `fgos coding test plan --json` envelope data and the dep map file are equal, after parsing, to today's
  Node shapes (parity harness compares data; phase 3 test reads a map written by the Node `buildDepMap` fixture).
- [core] AC8 Step A and step B each: affected tests (`node scripts/test-affected.mjs run --base <branch point>` in A,
  `fgos coding test run --base <branch point>` in B) green and `fgos release check --worktree <path>` no new red
  against the branch point, except in B the two recipe entries that still name the deleted script on main (the
  release check reads main's recipe); their replacements `fgos coding test run --only node|rust` are run by hand,
  without `--base` and without `FGOS_RELEASE_BASE`, exactly as the check door would, green.
- [core][live-proof: lead of this plan] AC9 After step B lands: `fgos release run` on main passes its two
  `fgos coding test run --only …` checks on the activated release; recorded as one follow-up line.
- [debt-ok] AC10 Land checks verify evidence against the landed tree, and the trunk verifier (`p-ch3ylgdvwj`) reads it:
  follow-ups, not this plan (Plan 1 AC9 already names the land half).

## Risks

| Risk | Mitigation |
|---|---|
| Host-set env leaks into the `cargo` child: Rust tests that start `fgos` see the recursion guard or the activated host (`run-tests.mjs:370` re-stages its own `FGOS_HOST_BIN`, so the Node side is already safe) | `scrub_host_set` on the cargo and node children (phase 6/7); the pinned state root is kept; verify checks are not scrubbed; proof in `tests/test_run.rs` |
| A branch weakens what "verified" means (its own runner `[true]`, emptied weights or globs) | every `verify.*` key read from the trusted main checkout; evidence carries `checksDigest` + `testsDigest`; `node-runner-undeclared` refuses a green empty run |
| Checks run branch-controlled programs (`node scripts/…` of the branch) | accepted: the caller's own cage bounds them, as today's land gates; evidence names the tree it ran; no permission row ever forwards `verify` to the supervisor |
| A nested heavy run deadlocks on its parent's `full-suite` hold | queue port honours `FGOS_FULL_SUITE_QUEUE_HELD=1` and `FGOS_FULL_SUITE_QUEUE=off` (phase 7) |
| `--dir <root>` appended after `--` lands in the runner's argv | phase 6 inserts it before `--`; proof in `apps/fgos/tests/pack_route.rs` |
| Activated release refuses unknown `verify.*` keys while the fgOS values are on main | keys ship in A, values in A2 after activation (folded into A when the pre-A release tolerates them, phase 10 step 9) |
| Node and Rust write the same map during the A→B window | no Rust writer runs before B (nothing calls `--record`/`refresh`); format equal after parse (AC7); Rust readers read a map Node wrote atomically |
| A recording run with an empty artifact table drops binary edges from the shared map | `artifacts-undeclared` refusal (phase 7) |
| Map churn between the two runs of a parity case | harness checks map `sha`/`updatedAt` around each case, repeats on change |
| Heavy thresholds now live twice (Rust run + `full-suite-queue.mjs` for `npm test`) | same values, each side's own test; Q2 |
| A confined seat may not be allowed to write `<main>/.fgos/runtime/coding/verify/` (new subdir of the same `.fgos/runtime` family the selector writes today) | phase 13 step 6 runs `fgos coding verify` once from a confined write seat; a refusal becomes a follow-up row, evidence still written by unconfined heads |
| Parked harden phases (5d-5r) land before this plan and move files it owns | precondition: start only after harden, Plan 1, Plan 2 landed; start-time collision check against main ("Rebased on harden-next-round") |
| A replayed parity commit names paths deleted since (harden deleted many) | harness skips ops on absent paths and refills to 40 commit cases (phase 1 req 3) |
| A project without Cargo.toml or without Node runner | cargo adapter off without a root `Cargo.toml`; Node adapter off when no file matches `verify.tests.node.files`; files but no runner → `node-runner-undeclared` |

## Open questions (defaulted; nothing waits on them)

- **Q1 Evidence store.** Default: runtime file `<main>/.fgos/runtime/coding/verify/<tree>/<mergeBase>-<digest>.json` (land runs on the
  machine that holds the branch; same home as the dep map and run metrics; no new event type in a core-embedded
  contract). Alternative: an event-store type (cross-machine; needs a contract file that core's `event-store/build.rs`
  embeds, the edge Plan 2 RT-3 avoided).
- **Q2 Heavy-run thresholds** stay constants in Rust equal to `full-suite-queue.mjs` (100 files, workspace, 6 crates).
  Alternative: one config key both read (new key + a Node config read; only if they ever diverge).
- **Q3 Dependency recorder for other Node projects.** It is a Node preload hook and stays in the fgOS runner; a
  project without one never has a map, so every run is full (safe). Alternative: ship the recorder as a pack asset
  (contradicts "no Node in the pack"; owner call when a second Node project needs it).
- **Q4 Runtime file names** keep `test-affected-runs.jsonl` / `test-affected-audit.jsonl` / `test-deps.json` so
  `report` keeps history and the A→B window shares files. Alternative: rename with a one-time move.
- **Q5 `verify` order and failure.** Default: declared order, fail-fast, evidence written for pass and fail.
- **Q6 Untracked files.** Default: `verify` refuses any untracked non-ignored path (evidence must describe a tree).
- **Q7 Rollout.** Default A / A2 / B (A2 folded into A when the pre-A release tolerates the keys). Alternative: one
  land + immediate manual activation (Plan 2 Q4 pattern; release check red in the window).
- **Q8 Deferred heavy tests under `verify`.** Default: the `tests` check runs `fgos coding test run` with its normal
  20 s defer; the deferred list is in its own output and the release certifies the whole suite (D-ADR0086 scope).
  Alternative: `--defer-over 0` in the fgOS `tests` check (slower verify, no deferral).

- **Q9 Selectors drift after harden.** Default: no replacement check in `verify.checks`; the route/manifest invariants
  are cargo tests of `fgos` beside `routing.rs`/`help.rs`, reached by the `tests` check when those files or the two
  contract JSONs change (package-root rule → `fgos-host-runtime` → dependent `fgos`). Alternative: a
  dedicated `cargo test -p fgos routing:: help::` check (only if a stale route ever lands).
- **Q10 Harden parked phases landing first.** Default: re-plan only the colliding phase in place at start (the table
  above names each); no new phase. Alternative: pause this plan until harden 5r closes.

## Validation Log

### Session 1 — 2026-12-15 (`ak-plan validate`; owner unreachable, every question answered from the decisions and code)

**Questions asked:** 0 to the owner. Decision points answered from evidence:

| # | Question | Answer | Source |
|---|---|---|---|
| V1 | Does the L5 law text name the script (superseding decision needed)? | No: `docs/platform/platform-foundations.md:221-236` names no command; only the instruction source `core/instructions/definition-of-done.md:29` does → edit the source, regenerate, add a decision-history entry | file read |
| V2 | Which config does `fgos release check --worktree` read? | Main's recipe (`head_request.rs` `recipe()` → `config show --path release` at the project root), run in a checkout of the branch tip with the tip's `.fgos` bytes → step B has one expected red (two entries naming the deleted script); phase 13 proves the replacements by hand | `packages/run-supervisor/rust/src/head_request.rs:4127-4150,4055-4060` |
| V3 | Should `verify.tests.node.run` be read from the trusted root? | **Reversed by red team R1 (yes, trusted root; A2 lands the values first).** Validate answered: no. The runner executes the branch's own tests in the caller's cage, so pinning adds no protection and would make step B unverifiable before land. Only `verify.checks` (policy) is trusted-root | `core/config-schema/land.schema.yaml:17-36` pattern; `scripts/lib/git-addon-stage.mjs:306` |
| V4 | Can the pack strip host-set env with a shared constant? | Yes after moving `RECURSION_GUARD_VAR` down to host-runtime; host-runtime has no holder-lock edge, so `PINNED_ROOT_ENV` is passed in by the pack | `apps/fgos/src/legacy_exec.rs:36,290-311`; `packages/host-runtime/rust/Cargo.toml` deps |
| V5 | Does the pack's arg parser handle `--`? | No (`cli_args.rs:98-160`); the pack splits first; the host flag check already stops at `--` (`routing.rs:192,906`), but Plan 2 appends `--dir` at the end → phase 6 inserts it before `--` | code |
| V6 | Owner of the moved `reuseGitAddon` proof | `test/distribution/native-addon.test.mjs` (the only other test importing `git-addon-stage`) | `git grep -l git-addon-stage -- test` |
| V7 | Rust primitives exist for every port need | yes: `fgos_git` inspect (`inspect.rs:348,449,777,1194,1231`), `driver.rs:2204 main_checkout_root`, `fgos_durable_file::replace_durably` (`lib.rs:200`), `fgos_process::facts::observe` (`facts.rs:271`), `fgos_holder_lock::port::acquire` (`port.rs:855`) + `full-suite` registered (`lock-registry.v1.json:65`), `fgos_write_scope::{matches,prefix}` (`lib.rs:190,200`), `regex` already in `Cargo.lock` | code |
| V8 | Prior art of a Rust selector | none (`git log -S'cargo metadata' -- '*.rs'` only an observe boundary test) | git log |
| V9 | CI uses the selector? | No (`.github/workflows/*` use `run-tests.mjs` and `merge-test-shards.mjs` only) | grep |

#### Verification Results
- Claims checked: 41 (Full tier, 13 phases): every file:line cited in plan and phases 1-13 sampled.
- Verified: 37 | Failed: 4 (fixed) | Unverified: 0
- Failures fixed:
  1. `release check --worktree` was assumed to run the branch's recipe; it runs main's → phase 13 step 4 + AC8.
  2. `verify.tests.node.run` as trusted-root would block step B → phase 5 req 1, contract row, AC6.
  3. B21's owner file was "find with rg"; it is `test/distribution/native-addon.test.mjs` → phases 1, 11, plan table.
  4. `test/node-files-baseline.txt` also lists `scripts/lib/test-deps.mjs` (`:63`) → phase 11 req 6.

#### Impact on phases
- Phases 1, 5, 11, 13 and plan.md edited in place (marker `<!-- Updated: Validation Session 1 … -->` where a step changed).

### Whole-Plan Consistency Sweep
- Searched all plan files for `trusted` (only `verify.checks` remains trusted-root), `git-addon-stage` owner, `rg -l`,
  `release check --worktree` claims, `scrub_host_set` signature (two-arg form everywhere): consistent.
- Recommendation: proceed (Failed after fixes: 0).

### Session 2 — 2026-12-15 (`ak-plan validate`, scope: the harden-next-round rebase only; owner unreachable)

**Questions asked:** 0 to the owner; Q9 and Q10 recorded with defaults (Open questions).

| # | Question | Answer | Source |
|---|---|---|---|
| V10 | Is the union of the two harden branches well defined? | Yes: they diverge (7 side-only commits, 1 other) and `git merge-tree` merges them with no conflict | `git merge-tree --write-tree plan/harden-next-round plan/harden-next-round-side` |
| V11 | Does harden change the Node selector the parity harness compares against? | No: `scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, `run-tests.mjs`, `full-suite-queue.mjs` untouched; prefixes and artifact table equal | `git diff b7c0fa4f77 <branch> -- scripts/` |
| V12 | Does the release check still read main's recipe with no `FGOS_RELEASE_BASE`? | Yes, lines moved only | harden `head_request.rs:4122-4145` |
| V13 | Which harden commits carry the doctrine rewrite? | `f9f14f5709` and `3e784ff4b7` are on the side branch only; `f46d942c4a` only on the other | `git merge-base --is-ancestor` |

#### Verification Results
- Claims checked: 18 (every new file:line and commit claim of the rebase section and phases 1, 3, 5, 6, 9-13).
- Verified: 17 | Failed: 1 (fixed) | Unverified: 0 | Tier: Full (changed parts only)
- Failure fixed: `verify-sync-and-gap.md:57` holds only on the side branch; `plan/harden-next-round` still has `:95` with
  the `fgos edit` example → phase 12 req 4 finds by text and handles both shapes.

### Whole-Plan Consistency Sweep (Session 2)
- Searched all plan files for `export-command-selectors`, `selectors`, `five checks`, `:87`, `:63`, `:95`, `routing.rs:192`,
  `head_request.rs:4142`, `fgos edit`, `rg RECURSION_GUARD_VAR`: only the Validation Session 1 log (V2, V5, failure 4)
  keeps the pre-harden lines, as history, and the rebase section says so.
- Phase table, owned-file lists and the collision table agree (phases 6, 9, 11 gained files; no file in two phases).
- Waves unchanged: no new dependency between phases. Recommendation: proceed once the precondition holds.

## Red Team Review

### Session 1 — 2026-12-15 (`ak-plan red-team`; four reviewers: scope, security, assumptions, failure modes)

**Findings:** 30 raw, 22 after merging duplicates; 17 accepted, 5 rejected. Edited phases carry
`<!-- Updated: Red Team 2026-12-15 -->`.

| # | Finding (reviewer) | Severity | Disposition | Applied in |
|---|---|---|---|---|
| R1 | A branch-read `verify.tests.*` lets a branch make its own `tests` check pass (`node.run: [true]`, empty globs or weights) (security, failure) | Critical | Accept: every `verify.*` key trusted-root, `project-only`; evidence carries `testsDigest`; reverses V3; values land in A2 | 5, 8, 10, 11, 13, plan |
| R2 | Files but no runner gives a green run with zero Node tests (failure) | Critical | Accept: `node-runner-undeclared` | 7, plan |
| R3 | Evidence keyed by tree alone, last writer wins, caller picks the base (security, failure) | High | Accept: file `<tree>/<mergeBase>-<checksDigest12>.json` | 8, plan |
| R4 | Rust queue ignores `FGOS_FULL_SUITE_QUEUE_HELD` / `=off`, so nested heavy runs deadlock (assumptions, failure) | High | Accept: queue port honours both | 7, plan |
| R5 | Scrubbing the pinned state root and the guard breaks nested semantics; verify recursion (assumptions, failure, security) | High | Accept: scrub only guard + host bin, on cargo/node children only; keep pin; `verify-nested` refusal | 6, 7, 8, plan |
| R6 | Parity commits refused by the repo's pre-commit hook (assumptions) | High | Accept: `core.hooksPath=/dev/null --no-verify` on throwaway commits; `E:` op for the import probe | 1, plan |
| R7 | AC7 "byte-identical" is false (field and insertion order) (assumptions) | Medium | Accept: "equal after parse" | 3, plan |
| R8 | `x-fgos-scope: project` is not a valid value (assumptions) | Medium | Accept: `project-only` (`scope.rs:80-82`) | 5 |
| R9 | Phase 13 hand proofs pass `--base`; the check door passes none (assumptions) | Medium | Accept: run without base, as the door does | 13, AC8 |
| R10 | `--record`/`refresh` with an empty artifact table loses binary edges in the shared map (failure) | High | Accept: `artifacts-undeclared` | 7, plan |
| R11 | Pack killed first frees the `full-suite` hold while children run (failure) | Medium | Accept: process group, forward signals, wait, exit `128+n` | 7, 8 |
| R12 | pid-file lock wrong across pid namespaces of confined seats; holder-lock door exists (scope, failure) | Medium | Accept: registry leaf `test-deps-map` via `fgos_holder_lock` | 3, plan |
| R13 | A/B rollout costs more than it saves; land once (scope) | Medium | Reject: a single land leaves a release recipe naming a verb no activated release has; A2 added instead of merging | plan (rationale) |
| R14 | `when` globs in `verify.checks` are beyond the decision (scope) | Low | Accept: dropped | 5, 8, 11 |
| R15 | `rust.sourcePrefixes` and default-equal values are needless keys (scope) | Low | Accept: prefixes derived; `node.files` not written; one intended parity difference | 2, 5, 11, plan |
| R16 | Heavy thresholds duplicated with `full-suite-queue.mjs` (scope) | Low | Reject: two languages, one value each, each owned by its own test; Q2 keeps the alternative | — |
| R17 | `build` verb has no caller (scope) | Low | Accept: not ported, behaviour removed | 1, 7, 9, plan |
| R18 | Drop `report` too; merge phases 9/13; skip the guard-constant move (scope) | Low | Reject: `report` is the how-to's documented read of the metrics; phase merges cost parallelism; the constant move is one definition shared by host and pack (principle 2) | — |
| R19 | `release.checks` and `verify.checks` overlap (scope) | Low | Accept as documented: different subjects (trunk tip vs branch tree), one `@fgos:why` line | 11 |
| R20 | Checks run branch-controlled programs (security) | Medium | Reject as a change: same trust as today's land gates; bounded by the caller's cage; listed in Risks | plan Risks |
| R21 | A forward row would let `verify` run unconfined in the supervisor (security) | High | Accept: no permission rows for `test`/`verify`, stated | 8, plan |
| R22 | Weights/files/`--out` paths unvalidated (security) | Medium | Accept: project-relative only, no echo; `--out` gone with `build` | 5 |
| — | `protectedConfigPaths` lacks `verify` today (security) | Medium | Accept as a Plan 1 dependency check (phase 5 stops if absent) | 5 |
| — | Parity harness overbuilt (scope) | Low | Reject: 48 replayed cases are the only proof for deleting the Node selector (AC1) | — |
| — | Evidence passes while heavy tests are deferred (failure) | Medium | Open question Q8 (default keep defer; release certifies whole suite) | plan Q8 |
| — | Step B assumes no rollback to before A (failure) | Low | Reject: B's revert restores the Node path; A needs no rollback because nothing calls it | — |

### Whole-Plan Consistency Sweep
- Searched all plan files for `sourcePrefixes`, `build` verb, `when` globs, `six keys`, `byte-`, `PINNED_ROOT_ENV`,
  "from the worktree", `<tree>.json`, pid lock, `facts::observe`, `--base` in hand proofs: all updated; the only
  remaining `PINNED_ROOT_ENV` mention (phase 6 context) describes today's code.
- Contract table, ACs, risks and phases agree: all `verify.*` keys trusted-root; scrub = guard + host bin; evidence
  path with merge base and digest; refusals `node-runner-undeclared`, `artifacts-undeclared`, `verify-nested`.
- Recommendation: proceed.

### Session 2 — 2026-12-15 (light pass on the rebase changes only; one reviewer covering the four lenses)

| # | Finding (lens) | Severity | Disposition | Applied in |
|---|---|---|---|---|
| R23 | Dropping the selectors check leaves a stale route row undetected before land (failure) | Medium | Reject: `packages/host-runtime/contracts/*.json` sits beside `packages/host-runtime/rust`, so the package-root rule (`scripts/lib/test-deps.mjs:220-224`, kept in phase 2 as B12) reaches crate `fgos-host-runtime` and, through the artifact closure, its dependent `fgos`, whose tests beside `routing.rs`/`help.rs` hold the invariants; a change to `routing.rs`/`help.rs` reaches `fgos` directly. Q9 keeps the alternative | — |
| R24 | Phase 10 lets a confined seat run the regenerate chain, but the seat's allowed chain is `land.regenerate.run` until Plan 1 moves it (assumption) | Medium | Accept: depends on Plan 1 phase 3; lead fallback named | 10 |
| R25 | Phase 12 cites the side-branch text; if only `plan/harden-next-round` lands the old example remains (assumption) | Medium | Accept (also V13) | 12 |
| R26 | Skipping replay ops on absent paths changes what a case tests (failure) | Low | Reject: both selectors see the same replayed tree; parity compares them, not the original commit | — |
| R27 | The parked-phases paragraph is speculative scope (scope) | Low | Reject: it adds no work, only names which phase absorbs each collision if harden grows before this plan starts | — |
| R29 | Plan 2's pack lane synthesises per-sub flags; a sub-less pack verb (`verify`) may be refused, and runner args after `--` must pass the flag check (assumption; Plan 2 `phase-06-host-route-exec-help.md` req 3) | Medium | Accept: start-time check, fix owned by phase 6 (`pack_exec.rs`) with one `pack_route.rs` case | 6 |
| R28 | Phase 6 touching `gateway_control.rs` widens the footprint into the gateway wiring (security/scope) | Low | Reject: one import line; the alternative is a second definition of the guard name (principle 1) | — |

No new trust boundary, grant or locked-law change: nothing for "Beyond the rule".
