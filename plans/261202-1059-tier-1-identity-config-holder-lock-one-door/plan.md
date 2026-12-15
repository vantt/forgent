---
contract: plan-v1
title: "Tier 1 closes: the config and identity crate roots stop calling Git, the held Node files hand their rule to Rust, one home rule, and reads never write"
description: "Step 4, tier 1, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of the T1-identity components (identity, config, holder-lock, convention, herdr-transport, secrets, component-authority) that no other plan owns, re-checked on main 2026-12-02 after 261127-1247 closed. The upward Git edges become ordinary T1 code, the three held Node files hand their rule to the crate, duplicate rules get one door, and the model's tier-1 rows say what the code is."
status: done
priority: P2
blockedBy:
  - 261202-0538-tier-0-process-and-shared-leaves-one-door
base: 0731e0c5a1fa49e6a2be961bf60e8a5a0505dc15
keepOpen:
  - p-fzuhplcgan
  - p-4vrkzdsrop
  - p-2bs36vzzlc
  - p-fimvrao5qk
  - p-5tpnkvzorq
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-1.md
  - plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md
  - plans/standing-orders.md
  - p-fzuhplcgan
  - p-xtawpgzvjy
  - p-koivzbpenm
  - p-4vrkzdsrop
  - p-rckt2abpqe
  - p-2bs36vzzlc
  - p-dygylbfj5r
  - p-hcwmgb6gkg
  - p-2uvsezinns
  - p-vp347fcigr
  - p-n22bigucgp
  - p-mlfz6seyx3
  - p-gh4e2vqm64
  - p-rypvkc3kai
  - p-5myxgsdesh
  - p-fimvrao5qk
  - p-gikx34d7bh
  - p-5qpb7pas5b
  - p-5tpnkvzorq
created: 2026-12-02
footprint:
  - plans/261202-1059-tier-1-identity-config-holder-lock-one-door/**
  - packages/config/rust/src/lib.rs
  - packages/config/rust/src/provider.rs
  - packages/config/rust/src/provider/**
  - packages/config/rust/src/schema.rs
  - packages/config/rust/tests/**
  - packages/config/rust/Cargo.toml
  - src/config/facade.mjs
  - packages/git/node-addon/src/config.rs
  - packages/host-runtime/rust/src/cli_args.rs
  - packages/distribution/rust/src/suggest.rs
  - packages/observe/rust/src/friction.rs
  - packages/identity/rust/src/**
  - packages/identity/rust/tests/**
  - packages/identity/rust/Cargo.toml
  - src/identity/directory-store.mjs
  - packages/git/node-addon/src/session_identity.rs
  - .github/workflows/ci.yml
  - packages/holder-lock/rust/src/port.rs
  - packages/holder-lock/rust/src/route.rs
  - packages/holder-lock/rust/src/status.rs
  - packages/holder-lock/rust/src/state_root.rs
  - packages/holder-lock/rust/tests/borrow_io.rs
  - packages/holder-lock/rust/tests/state_root_vectors.rs
  - packages/config/rust/src/machine.rs
  - .github/workflows/holder-lock-cross-platform.yml
  - .github/workflows/release-assets-check.yml
  - changelog.d/261202-1059-one-home-rule.md
  - src/holder-lock/hot-guard.mjs
  - src/holder-lock/index.mjs
  - test/holder-lock/facade-multiprocess.test.mjs
  - packages/holder-lock/rust/src/hot_record.rs
  - packages/holder-lock/rust/src/lib.rs
  - packages/git/node-addon/src/holder_lock.rs
  - packages/herdr-fgos-common/rust/src/fgos.rs
  - packages/herdr-fgos-common/rust/Cargo.toml
  - packages/host-runtime/rust/src/activation.rs
  - packages/distribution/rust/src/shim.rs
  - packages/convention/rust/src/operations.rs
  - packages/convention/rust/tests/golden.rs
  - packages/convention/contracts/convention.golden.v1.json
  - Cargo.lock
  - packages/config/rust/src/session.rs
  - docs/platform/identity/spec.md
  - docs/platform/config/spec.md
  - changelog.d/261202-1059-confined-from-the-os.md
  - packages/component-authority/model/doors/agent-hook-table.yaml
  - packages/component-authority/model/doors/derive-executor-facts.yaml
  - packages/component-authority/model/doors/process-facts-proc.yaml
  - packages/component-authority/model/doors/node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml
  - packages/component-authority/model/doors/global-fgos-directory.yaml
  - packages/component-authority/model/doors/event-store-maintain-policy.yaml
  - packages/component-authority/model/doors/packaging-doctor-judgments.yaml
  - docs/platform/secrets/spec.md
  - packages/component-authority/model/components.yaml
  - test/architecture.test.mjs
  - plans/backlog/p-fzuhplcgan-*.md
  - plans/backlog/p-xtawpgzvjy-*.md
  - plans/backlog/p-koivzbpenm-*.md
  - plans/backlog/p-4vrkzdsrop-*.md
  - plans/backlog/p-rckt2abpqe-*.md
  - plans/backlog/p-2bs36vzzlc-*.md
  - plans/backlog/p-dygylbfj5r-*.md
  - plans/backlog/p-hcwmgb6gkg-*.md
  - plans/backlog/p-2uvsezinns-*.md
  - plans/backlog/p-vp347fcigr-*.md
  - plans/backlog/p-n22bigucgp-*.md
  - plans/backlog/p-mlfz6seyx3-*.md
  - plans/backlog/p-gh4e2vqm64-*.md
  - plans/backlog/p-rypvkc3kai-*.md
  - plans/backlog/p-5myxgsdesh-*.md
  - plans/backlog/p-fimvrao5qk-*.md
  - plans/backlog/p-gikx34d7bh-*.md
  - plans/backlog/p-5qpb7pas5b-*.md
  - plans/backlog/p-5tpnkvzorq-*.md
  - packages/component-authority/model/doors/list-run-directories.yaml
  - packages/component-authority/model/doors/execution-s-node-seam.yaml
  - packages/component-authority/model/doors/the-node-bind-facade-has-only-its-named-callers.yaml
  - packages/component-authority/model/doors/resolve-invocation-root.yaml
  - packages/convention/contracts/convention.rules.v1.json
  - docs/platform/convention/spec.md
  - changelog.d/261202-1059-convention-slug-refusal.md
  - packages/git/node-addon/src/lib.rs
  - src/native/door.mjs
  - test/git/native-load.test.mjs
  - packages/git/contracts/mutation-census.v1.json
  - packages/component-authority/model/doors/installation-shim-location.yaml
  - packages/holder-lock/contracts/state-root.vectors.v1.json
  - src/util/host-bin-path.mjs
  - test/util/host-bin-path.test.mjs
  - apps/fgos/tests/cli_tests.rs
  - apps/fgos/src/wiring/doctor/identity.rs
  - src/util/fgos-file-registry.mjs
  - test/config/facade.test.mjs
  - test/config/config-door.test.mjs
  - packages/component-authority/model/doors/locate-and-read-a-project-config-file.yaml
  - packages/execution/engine/src/assignment_runner/launch.rs
  - packages/run-supervisor/rust/src/controller/launch.rs
  - docs/platform/run-supervisor/spec.md
  - docs/platform/holder-lock/spec.md
  - docs/platform/event-store/spec.md
  - test/holder-lock/hot-lock-contract.test.mjs
  - test/runner/provider-capacity.test.mjs
  - src/runner/dispatch/provider-capacity.mjs
  - .github/workflows/process-containment.yml
  - test/runner/provider-pool-lease.test.mjs
  - test/runner/provider-quarantine-probe.test.mjs
  - apps/fgos/tests/**
  - packages/run-supervisor/rust/tests/head_request.rs
  - docs/platform/component-boundary.md
  - docs/platform/README.md
  - docs/platform/system-overview/spec.md
  - docs/platform/architecture-map.md
lead: head:lead-forgent-261202-1059-tier-1-8fac4
host: fg-server2-jdp2bv
---

# Tier 1 closes: crate roots without Git, held Node files without their rule, one home rule

This is step 4, tier 1, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-02
10:55, with tier 0 (`261202-0538`) running. Tier 1 is the stack value `T1-identity`: `component-authority`,
`config`, `convention`, `holder-lock`, `identity`, `secrets`, `herdr-transport` (`layers.yaml`).

**Scope.** Every open backlog row whose `area` is one of those components (1247 made `area` a model id), crossed with
`scan-tier-1.md` and re-checked on main at `8bca531818`. Four rows were filed on 12-02 from 1247's measure
(`measure-layerings-after.md`, Held files and stack exceptions). They are the scan's defect D-T1-3: the `config`
and `identity` crate roots call the Git crate, so they carry a `T2-workspace` exception, and `herdr-transport`
inherits one by calling config. Three Node files are held at `kernel` because they mix rule and file work
(`src/config/facade.mjs`, `src/identity/directory-store.mjs`, `src/holder-lock/hot-guard.mjs`). Left out on purpose,
each with its reason:

| Item | Why not here |
|---|---|
| p-2lb5zjj7wq, p-glsrogszi7, p-yd2a2j6ruy | component authority for other projects; a non-goal of the discussion (D4 step 5) |
| p-kconyfduxm (`fgos authority check`), p-peokivdmox (pkm locate) | D4 and R16: "not now" |
| p-54zqhvv3rd | its Done-when asks for a settled discussion first |
| p-umgnowaomw, p-jue66ckosx, p-gyn72duyeg, p-43k6sgxn66 | new checks, a new rule, and a new approval source for `declare`. Under RUL104 these are additions the owner picks, listed in the closing report. p-43k6 would also widen who may approve a declare. |
| p-xtgvunuvxy | architecture docs layout; follows `261201-1206` phase 8 (same docs), D4 step 5 |
| p-ffz65fjo6u, p-99951b9e | the Windows runtime umbrella and machine file conversion span every tier; an owner program |
| p-8da4b370 | approval of pulled config commands is a new trust mechanism; owner pick |
| p-auqwzzpp4x, p-l342hyqutt, p-lndtbwbjjl | their code sits higher: `src/state`/work-state (T8), `packages/execution` checks (T5), runner and setup faults across tiers |
| D-T1-5, D-T1-6 | a live two-machine proof, and a switch the config spec gates on every machine being converted; recorded for the secretary in the closing report |
| plan `261021-1656`, discussion `ds-64l3h22msc` | owner decisions named in the scan |

## Outcome

1. **Config.** The config crate root no longer calls the Git crate. The host provider that needs Git is its own
   module, and the root holds the config namespace entry. `src/config/facade.mjs` passes requests through the native
   `config` namespace and nothing more, with the rule half in the crate. The key-name edit distance exists once in
   the Rust tree, in `fgos-host-runtime` (T0, which config, distribution and observe already depend on), and config
   suggests keys through the same function as the command line. The config test targets build for
   `x86_64-pc-windows-msvc` (p-fzuhplcgan, p-xtawpgzvjy, p-koivzbpenm).
2. **Identity.** The identity crate root no longer calls the Git crate; the directory feature is its own module.
   `src/identity/directory-store.mjs` keeps only the file adapter. An identity read never writes the cache. The
   directory test picks the holder's file by name and waits on a condition. The test targets build under every
   shipped feature set, and CI checks `--no-default-features` (p-4vrkzdsrop, p-rckt2abpqe, p-2bs36vzzlc,
   p-dygylbfj5r).
3. **Holder-lock, Rust.** `BorrowStdio::Files` works on Unix through `MappedStdio::File`. The workspace scan
   canonicalizes each cwd at most once, and a slow cwd does not hold the scan. The lock-status tests hold on Windows,
   and the Windows job runs `fgos-holder-lock --lib`. One home rule in holder-lock (taking `OsString`, blank counts as
   unset) serves the state root, config's global directory and the purge guard (p-hcwmgb6gkg, p-2uvsezinns,
   p-vp347fcigr, p-n22bigucgp).
4. **Holder-lock, Node.** `src/holder-lock/hot-guard.mjs` keeps only its file adapter, and the rule lives in the crate
   next to `hot_record.rs`. `spawnWithLocks` and the test that only proves it are deleted (p-mlfz6seyx3,
   p-gh4e2vqm64).
5. **Herdr and convention.** The herdr driver takes the workspace shim path from `fgos-host-runtime`'s activation
   module, which the distribution shim also uses. The empty-slug refusal names the `--slug` flag
   (p-rypvkc3kai, p-5myxgsdesh).
6. **Confined from the OS.** Identity owns a confinement fact read from the operating system (namespace or process
   tree, next to `proc_tree.rs`). Config's session class uses it in place of the removable `FGOS_CONFINED` marker,
   and a bwrap worker that unsets the marker is still classed confined (p-fimvrao5qk).
7. **Door rows and spec facts.** Every door row's `retiredBy` starts with exactly one owner. The four generic door
   names become specific. The secrets spec's "Implementation" line matches the crate on main (p-gikx34d7bh,
   p-5qpb7pas5b, D-T1-1). This absorbs phase 0 ("door-row owners") of draft plan `261124-1026`, and the closing report
   tells its planner.
8. **Model.** The `T2-workspace` exceptions on the config, identity and herdr crate roots and the three held Node
   files' exceptions are removed, because the code no longer needs them. The `herdr-transport` row's meaning,
   `owns`, summary and `spec` say what `packages/herdr-fgos-common/rust/` does (scan D-T1-2) (p-5tpnkvzorq, and the
   exception parts of 1-4).

## Acceptance criteria

1. [core] `packages/config/rust/src/lib.rs` has no `fgos_git` use; `src/config/facade.mjs` holds no rule logic (only
   `nativeDoor().config` calls and marshalling); `rg -n 'fn (distance|edit_distance)\b' --glob '*.rs' packages apps`
   finds one function, in `packages/host-runtime/rust/src/cli_args.rs`; `cargo test -p fgos-config -p fgos-host-runtime
   -p fgos-distribution -p fgos-observe` passes; `cargo check -p fgos-config --tests --target x86_64-pc-windows-msvc`
   passes.
2. [core] `packages/identity/rust/src/lib.rs` has no `fgos_git` use; an identity read under a read-only directory
   succeeds and writes nothing (one test in `packages/identity/rust/tests/`); `directory.rs` has no fixed sleep before
   reading and picks the file by name; `cargo check -p fgos-identity --no-default-features --tests` passes and runs in
   `ci.yml`; `cargo test -p fgos-identity` passes.
3. [core] `BorrowStdio::Files` is accepted on Unix, with one owning proof; a test bounds the scan's canonicalization
   to one per cwd; `rg -n 'HOME|USERPROFILE' packages/config/rust/src/machine.rs packages/holder-lock/rust/src/state_root.rs`
   shows one rule; `changelog.d/261202-1059-one-home-rule.md` names the Windows change; `cargo test -p fgos-holder-lock
   -p fgos-config` passes; `cargo check -p fgos-holder-lock --all-targets --target x86_64-pc-windows-msvc` passes.
4. [debt-ok] The five lock-status tests and `fgos-holder-lock --lib` pass on the `windows-latest` job, and the
   directory test passes there repeatedly. This is proven only on CI after push; a red run is named debt with its
   log link.
5. [core] `hot-guard.mjs` holds no rule logic; `rg -n spawnWithLocks src test` is empty;
   `node --test test/holder-lock/` and `cargo test -p fgos-holder-lock` pass.
6. [core] `rg -n '"installation"' packages/herdr-fgos-common` is empty, and herdr and the distribution shim name the
   shim path through `fgos_host_runtime::activation`; `fgos convention path --kind discussion --slug ''` refuses
   naming `--slug` (golden case in `convention.golden.v1.json`); `cargo test -p herdr-fgos-common -p fgos-convention
   -p fgos-distribution -p fgos-host-runtime` passes.
7. [core] A bwrap worker that unsets `FGOS_CONFINED` is still classed confined (one owning proof in
   `packages/identity/rust/tests/`), and `session.rs` reads the identity fact (`cargo test -p fgos-identity -p
   fgos-config`). The marker read is deleted, or kept only as a named fallback where no OS fact exists (non-Linux),
   recorded in the config spec.
8. [core] `grep -h '^retiredBy' packages/component-authority/model/doors/*.yaml` shows every line starting with one
   owner (a plan, a phase or a `p-` id), and none points to a closed plan or a report; the four generic names are
   gone from the two rows; the `NAMED_DOOR_DEBT` guard in `test/architecture.test.mjs` is green; the secrets spec
   "Implementation" line names the crate and its consumer.
9. [core] `components.yaml` has no `T2-workspace` exception on `packages/config/rust/src/lib.rs`,
   `packages/identity/rust/src/lib.rs` or `packages/herdr-fgos-common/rust/src/lib.rs`, and no held exception on the
   three Node files; `node --test test/architecture.test.mjs` passes with the stack rule blocking, and its hexagon
   report shows no violation in config, identity, holder-lock or herdr-transport paths; the `herdr-transport` row's
   `spec` names a live document.
10. [core] Each of the 19 source rows is set `done` with its commit, or stays open with a named reason in the closing
    report. `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
    <integration worktree>`).

## Non-goals

- Every item in the table above.
- Folding `herdr-transport` into another component. Phase 7 corrects the row. Retiring it is a component change
  that goes to the owner as its own row.
- New Node files. New code is Rust (`test/node-files-baseline.txt` only shrinks). Each held Node file keeps its path
  and gets thinner.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Config host-provider module apart from the crate root | config | survivor: the config crate; retired: the `T2-workspace` exception on `lib.rs`. The provider module keeps its own named exception if it still calls Git |
| Identity directory module apart from the crate root | identity | survivor: the `directory` feature; retired: the root's `T2-workspace` exception |
| Rule half of the three held Node files in the crates | config, identity, holder-lock | survivor: the existing native namespaces (`config`, `sessionIdentity`, `holderLock`); retired: the held `kernel` exceptions |
| One edit distance | host-runtime | survivor: the command-line suggester in `fgos-host-runtime`; retired: `config/src/schema.rs` `distance`, `distribution/src/suggest.rs` `distance`, `observe/src/friction.rs` `edit_distance` |
| One home rule | holder-lock | the lowest crate that both holder-lock's state root and config depend on; retired: `HOME_VAR` lookup in `config/src/machine.rs`; door `global-fgos-directory` loses the losing rule's debt |
| Shim path from host-runtime | host-runtime | survivor: `fgos_host_runtime::activation`; retired: `shim_path` in `herdr-fgos-common/src/fgos.rs` and the `PROJECT_SHIM_RELATIVE` literal in `distribution/src/shim.rs` |
| OS confinement fact | identity | survivor: identity's process facts (`proc_tree.rs`); retired: the `FGOS_CONFINED` decision in `config/src/session.rs` and `src/config/facade.mjs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Config root without Git; one edit distance](phase-01-config-root-and-edit-distance.md) | - | packages/config/rust/src/lib.rs, packages/config/rust/src/provider.rs, packages/config/rust/src/provider/**, packages/config/rust/src/schema.rs, packages/config/rust/tests/**, packages/config/rust/Cargo.toml, src/config/facade.mjs, packages/git/node-addon/src/config.rs, packages/host-runtime/rust/src/cli_args.rs, packages/distribution/rust/src/suggest.rs, packages/observe/rust/src/friction.rs, `packages/git/node-addon/src/lib.rs`, `src/native/door.mjs`, `test/git/native-load.test.mjs`, `test/config/facade.test.mjs`, `test/config/config-door.test.mjs`, `packages/component-authority/model/doors/locate-and-read-a-project-config-file.yaml`, `packages/git/contracts/mutation-census.v1.json`, `docs/platform/config/spec.md` | 1 | done |
| 2 | [Identity root without Git; reads never write](phase-02-identity-root-and-reads.md) | - | packages/identity/rust/src/**, packages/identity/rust/tests/**, packages/identity/rust/Cargo.toml, src/identity/directory-store.mjs, packages/git/node-addon/src/session_identity.rs, .github/workflows/ci.yml, `packages/git/node-addon/src/lib.rs`, `src/native/door.mjs`, `test/git/native-load.test.mjs`, `packages/git/contracts/mutation-census.v1.json`, `apps/fgos/tests/cli_tests.rs`, `apps/fgos/src/wiring/doctor/identity.rs`, `docs/platform/identity/spec.md`, `src/util/fgos-file-registry.mjs` | 1 | done |
| 3 | [Holder-lock Rust: stdio files, bounded scan, Windows status, one home rule](phase-03-holder-lock-rust.md) | - | packages/holder-lock/rust/src/port.rs, packages/holder-lock/rust/src/route.rs, packages/holder-lock/rust/src/status.rs, packages/holder-lock/rust/src/state_root.rs, packages/holder-lock/rust/tests/borrow_io.rs, packages/holder-lock/rust/tests/state_root_vectors.rs, packages/config/rust/src/machine.rs, .github/workflows/holder-lock-cross-platform.yml, .github/workflows/release-assets-check.yml, changelog.d/261202-1059-one-home-rule.md, `packages/holder-lock/contracts/state-root.vectors.v1.json`, `src/util/host-bin-path.mjs`, `test/util/host-bin-path.test.mjs`, `packages/git/contracts/mutation-census.v1.json` | 1 | done |
| 4 | [Holder-lock Node: hot guard rule to Rust, spawnWithLocks gone](phase-04-holder-lock-node.md) | - | src/holder-lock/hot-guard.mjs, src/holder-lock/index.mjs, test/holder-lock/facade-multiprocess.test.mjs, packages/holder-lock/rust/src/hot_record.rs, packages/holder-lock/rust/src/lib.rs, packages/git/node-addon/src/holder_lock.rs, `packages/execution/engine/src/assignment_runner/launch.rs`, `packages/run-supervisor/rust/src/controller/launch.rs`, `docs/platform/run-supervisor/spec.md`, `docs/platform/holder-lock/spec.md`, `docs/platform/event-store/spec.md`, `test/holder-lock/hot-lock-contract.test.mjs`, `packages/git/node-addon/src/lib.rs`, `src/native/door.mjs`, `test/git/native-load.test.mjs`, `packages/git/contracts/mutation-census.v1.json` | 1 | done |
| 5 | [Herdr shim path and convention slug refusal](phase-05-herdr-and-convention.md) | - | packages/herdr-fgos-common/rust/src/fgos.rs, packages/herdr-fgos-common/rust/Cargo.toml, packages/host-runtime/rust/src/activation.rs, packages/distribution/rust/src/shim.rs, packages/convention/rust/src/operations.rs, packages/convention/rust/tests/golden.rs, packages/convention/contracts/convention.golden.v1.json, Cargo.lock, `packages/convention/contracts/convention.rules.v1.json`, `docs/platform/convention/spec.md`, `changelog.d/261202-1059-convention-slug-refusal.md`, `packages/component-authority/model/doors/installation-shim-location.yaml`, `test/architecture.test.mjs` | 1 | done |
| 6 | [Door rows and the secrets spec line](phase-06-door-rows-and-secrets-spec.md) | - | packages/component-authority/model/doors/agent-hook-table.yaml, packages/component-authority/model/doors/derive-executor-facts.yaml, packages/component-authority/model/doors/process-facts-proc.yaml, packages/component-authority/model/doors/node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml, packages/component-authority/model/doors/global-fgos-directory.yaml, packages/component-authority/model/doors/event-store-maintain-policy.yaml, packages/component-authority/model/doors/packaging-doctor-judgments.yaml, docs/platform/secrets/spec.md, `packages/component-authority/model/doors/list-run-directories.yaml`, `packages/component-authority/model/doors/execution-s-node-seam.yaml`, `packages/component-authority/model/doors/the-node-bind-facade-has-only-its-named-callers.yaml`, `packages/component-authority/model/doors/resolve-invocation-root.yaml` | 1 | done |
| 7 | [Confined from the OS](phase-07-confined-from-the-os.md) | 1, 2 | packages/identity/rust/src/**, packages/identity/rust/tests/**, packages/config/rust/src/session.rs, src/config/facade.mjs, docs/platform/identity/spec.md, docs/platform/config/spec.md, changelog.d/261202-1059-confined-from-the-os.md, `packages/git/contracts/mutation-census.v1.json`, `packages/git/node-addon/src/config.rs`, `packages/git/node-addon/src/lib.rs`, `src/native/door.mjs`, `test/git/native-load.test.mjs`, `test/config/config-door.test.mjs`, `packages/config/rust/tests/**`, `test/config/facade.test.mjs`, `test/runner/provider-capacity.test.mjs`, `src/runner/dispatch/provider-capacity.mjs`, `.github/workflows/process-containment.yml`, `test/runner/provider-pool-lease.test.mjs`, `test/runner/provider-quarantine-probe.test.mjs`, `apps/fgos/tests/**`, `packages/run-supervisor/rust/tests/head_request.rs` | 2 | done |
| 8 | [Model: exceptions removed, herdr-transport row corrected](phase-08-model-exceptions-and-rows.md) | 1, 2, 3, 4, 5, 6, 7 | packages/component-authority/model/components.yaml, packages/component-authority/model/doors/global-fgos-directory.yaml, test/architecture.test.mjs, `docs/platform/component-boundary.md`, `docs/platform/README.md`, `docs/platform/system-overview/spec.md`, `docs/platform/architecture-map.md` | 3 | done |
| 9 | [Integrate, gate, close the rows](phase-09-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8 | plans/261202-1059-tier-1-identity-config-holder-lock-one-door/reports/**, plans/backlog/p-fzuhplcgan-*.md, plans/backlog/p-xtawpgzvjy-*.md, plans/backlog/p-koivzbpenm-*.md, plans/backlog/p-4vrkzdsrop-*.md, plans/backlog/p-rckt2abpqe-*.md, plans/backlog/p-2bs36vzzlc-*.md, plans/backlog/p-dygylbfj5r-*.md, plans/backlog/p-hcwmgb6gkg-*.md, plans/backlog/p-2uvsezinns-*.md, plans/backlog/p-vp347fcigr-*.md, plans/backlog/p-n22bigucgp-*.md, plans/backlog/p-mlfz6seyx3-*.md, plans/backlog/p-gh4e2vqm64-*.md, plans/backlog/p-rypvkc3kai-*.md, plans/backlog/p-5myxgsdesh-*.md, plans/backlog/p-fimvrao5qk-*.md, plans/backlog/p-gikx34d7bh-*.md, plans/backlog/p-5qpb7pas5b-*.md, plans/backlog/p-5tpnkvzorq-*.md | 4 | done |

Wave 1 phases (1-6) share no file and may run at once. Phase 7 waits for phases 1 and 2 because it edits the
facade and the identity crate after them. Phase 8 waits for every code phase because it removes exceptions the code
no longer needs. It is **parked on `261201-1206`**, which rewrites `components.yaml` and `test/architecture.test.mjs`
(decision kinds retired). The lead lifts it once 1206 is `done`, with a land that sets the row back to `ready`. Phases 1-7
do not wait for that. If `test/architecture.test.mjs` refuses an exception that a code phase made unneeded, that
phase leaves the exception and phase 8 removes it. Waves state only what may run together; the lead starts no more
phases at once than the machine's capacity allows (one release gate per machine). Capabilities: phases 1-8
`code:implement`, phase 9 `code:test`.

Cross-plan overlap with running `261202-0538` (tier 0) is expected and is met at land (plan contract §5):
`packages/identity/rust/Cargo.toml` and the identity, config and machine files' random reads (its phase 4),
`packages/holder-lock/rust/src/route.rs` (its phase 5), `packages/distribution/rust/src/shim.rs` (its phase 8),
`packages/git/node-addon/src/session_identity.rs` (its phase 7), and `Cargo.lock`. A tier-1 phase that starts after
the tier-0 phase on the same file lands has no conflict at all.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261202-1059-tier-1-identity-config-holder-lock-one-door`
and `fgos resource-check --plan plans/261202-1059-tier-1-identity-config-holder-lock-one-door`.

Prior art reused: the native namespaces `config`, `sessionIdentity` and `holderLock`; `hot_record.rs`; `MappedStdio::File`
(`process/rust/src/mapped.rs`); identity's `proc_tree.rs`; host-runtime's `activation.rs` and `cli_args.rs`; the
`declare update` door for the row correction. Missing and added: nothing new beyond moving each rule to the one place
named in the Authority map.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change. Phase 7 narrows a trust boundary: a worker can no longer leave the
confined class by unsetting a variable. It widens nothing. Phase 8 corrects an existing row through `declare
update`; it adds no component or decision kind. Every step is reversible by reverting its merge.

### Split

Parallel phases by file boundary, landed as one plan. Each phase moves one rule to its one place and deletes the
copy in the same branch. Phase 8 removes the exceptions last, once the code no longer needs them, so the stack check
stays blocking throughout. The reverse path is a revert of each merge. Nothing writes state outside the repository.

## Owner questions

None. The additions that need an owner pick (p-umgnowaomw, p-jue66ckosx, p-gyn72duyeg, p-43k6sgxn66, p-8da4b370)
stay as their own rows, and the closing report lists them with their reason and benefit (RUL104).

## Risks and rollback

- **The facade and directory splits change behaviour.** Moving rule logic into a crate can change an edge case.
  Each phase keeps the existing Node and Rust tests green unchanged and adds no new Node file.
- **One home rule changes Windows.** Blank `HOME` now counts as unset, and on Windows the state root may follow
  `USERPROFILE`. The changelog fragment names it, and phase 3 checks it on the Windows CI leg (criterion 4).
- **OS confinement fact misjudges.** A false "confined" would hide accounts from an unconfined head, and a false
  "not confined" changes only a politeness refusal: the machine-private directory stays hidden by the mount
  (`config/src/session.rs` header). Phase 7's proof runs a real bwrap worker and an unconfined process.
- **Parked phase 8.** If 1206 stalls, phases 1-7 still land and the exceptions stay as named exceptions. The
  closing report names the wait. Nothing is half-done on main.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.
