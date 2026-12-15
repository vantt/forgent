---
contract: plan-v1
title: "Tier 2 closes: Git reads never create or spawn, the root door refuses a non-project, land and undo go through their doors, the journal is kept short, the one-door scanner tells the truth, and the node addon leaves the git package"
description: "Step 4, tier 2, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of the T2-workspace components (git, terminal-control, session-rotation) that no other plan owns, re-checked on main 2026-12-03 at cd88008fe4, plus the option-A debt row p-rx55njw5fq (git) and the git node-addon move opened at 261127-1247's close."
status: done
priority: P2
blockedBy:
  - 261202-1059-tier-1-identity-config-holder-lock-one-door
base: 483230ee2de74ef269925f44d43b65ef8eacdd62
keepOpen:
  - p-w26qcthj37
  - p-jjusaqtge3
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-2.md
  - plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md
  - plans/standing-orders.md
  - p-35qnlm4om2
  - p-io2gcpqudb
  - p-wzpwaigt6j
  - p-xkkoaq6eoh
  - p-svch6wlwn3
  - p-yp3akvwsvx
  - p-2xeig6lt7n
  - p-imgwkzc7zs
  - p-wwjdxn3mgx
  - p-t5cqbsbdnd
  - p-ojh4dcf6f2
  - p-7aqs6rhb2k
  - p-rjtloumx6o
  - p-vcoaluq6ix
  - p-vjf66nirrr
  - p-rx55njw5fq
  - p-3xq25pxnbk
  - p-ez232qhrbo
  - p-kum6n4k3wf
  - p-w26qcthj37
  - p-t7lplkrfue
  - p-4ivt56ugjp
  - p-j4sbto5mzu
  - p-7ww4jlg745
  - p-5pdhc3hexl
  - p-jjusaqtge3
  - p-yx3a7mmhz6
  - p-djrgdijd2c
  - p-psi2tkvfxm
  - p-siokth5z3p
  - p-d2dc4f2e
created: 2026-12-03
footprint:
  - plans/261203-0800-tier-2-git-terminal-rotation-one-door/**
  - packages/git/rust/src/**
  - packages/git/rust/tests/**
  - packages/git/node-addon/**
  - packages/execution/node-addon/**
  - packages/identity/rust/src/project.rs
  - packages/identity/rust/tests/**
  - packages/config/rust/src/provider.rs
  - packages/config/rust/tests/**
  - packages/distribution/rust/src/lib.rs
  - packages/event-store/rust/tests/**
  - packages/work-state/rust/src/lib.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/**
  - apps/fgos/src/invocation_doors.rs
  - apps/fgos/src/wiring/authority.rs
  - apps/fgos/src/wiring/lock_status.rs
  - apps/fgos/src/wiring/git_incidents.rs
  - apps/fgos/src/wiring/doctor/git.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/host-runtime/rust/src/catalog.rs
  - packages/host-runtime/contracts/command-route-annotations.json
  - test/rust-host/fixtures/invocation-root-table.json
  - test/rust-host/parity-cases/git.cases.mjs
  - test/cli/subcommand-flag-drift.test.mjs
  - scripts/git-one-door-scan.mjs
  - scripts/lib/git-spawn-match.mjs
  - test/fixtures/git-one-door/**
  - test/git/**
  - test/githooks/census-drift.test.mjs
  - test/scripts/git-one-door-declarations.test.mjs
  - .githooks/pre-commit
  - scripts/run-tests.mjs
  - scripts/lib/test-git-config-guard.mjs
  - test/scripts/run-tests.test.mjs
  - test/direct/merge-gate.test.mjs
  - src/git/**
  - src/session-rotation/rotate.mjs
  - src/session-host/head-start.mjs
  - src/session-host/head-request.mjs
  - test/session-rotation/**
  - test/session-host/**
  - scripts/build-rust-distribution.mjs
  - Cargo.toml
  - Cargo.lock
  - test/architecture.test.mjs
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/doors/**
  - domains/coding/slice-kinds.yaml
  - docs/platform/git/spec.md
  - docs/platform/component-boundary.md
  - docs/platform/config/spec.md
  - docs/platform/graph/spec.md
  - docs/platform/README.md
  - docs/platform/write-scope/spec.md
  - docs/platform/session-host/spec.md
  - docs/reading-map.md
  - changelog.d/261203-0800-*.md
  - plans/backlog/p-35qnlm4om2-*.md
  - plans/backlog/p-io2gcpqudb-*.md
  - plans/backlog/p-wzpwaigt6j-*.md
  - plans/backlog/p-xkkoaq6eoh-*.md
  - plans/backlog/p-svch6wlwn3-*.md
  - plans/backlog/p-yp3akvwsvx-*.md
  - plans/backlog/p-2xeig6lt7n-*.md
  - plans/backlog/p-imgwkzc7zs-*.md
  - plans/backlog/p-wwjdxn3mgx-*.md
  - plans/backlog/p-t5cqbsbdnd-*.md
  - plans/backlog/p-ojh4dcf6f2-*.md
  - plans/backlog/p-7aqs6rhb2k-*.md
  - plans/backlog/p-rjtloumx6o-*.md
  - plans/backlog/p-vcoaluq6ix-*.md
  - plans/backlog/p-vjf66nirrr-*.md
  - plans/backlog/p-rx55njw5fq-*.md
  - plans/backlog/p-3xq25pxnbk-*.md
  - plans/backlog/p-ez232qhrbo-*.md
  - plans/backlog/p-kum6n4k3wf-*.md
  - plans/backlog/p-w26qcthj37-*.md
  - plans/backlog/p-t7lplkrfue-*.md
  - plans/backlog/p-4ivt56ugjp-*.md
  - plans/backlog/p-j4sbto5mzu-*.md
  - plans/backlog/p-7ww4jlg745-*.md
  - plans/backlog/p-5pdhc3hexl-*.md
  - plans/backlog/p-jjusaqtge3-*.md
  - plans/backlog/p-yx3a7mmhz6-*.md
  - plans/backlog/p-djrgdijd2c-*.md
  - plans/backlog/p-psi2tkvfxm-*.md
  - plans/backlog/p-siokth5z3p-*.md
  - plans/backlog/p-d2dc4f2e-*.md
  - src/util/spawn-detached-fgos.mjs
  - test/distribution/source-payload.test.mjs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/session-host/contracts/rotation-files.v1.json
  - packages/session-host/rust/src/rotation/mod.rs
  - test/suite-baseline.json
  - src/session-host/head-request-client.mjs
  - src/setup/instruction-projections.mjs
  - test/setup/instruction-projections.test.mjs
  - packages/git/contracts/ports.v1.json
  - test/scripts/test-git-config-guard.test.mjs
  - changelog.d/261203-0945-no-project-here.md
  - test/rust-host/invocation-root-table.test.mjs
  - apps/fgos/src/wiring/supervision.rs
  - docs/platform/supervision/spec.md
  - core/skills/fgos-lead/SKILL.md
  - changelog.d/261203-0950-worktree-delivery-by-content.md
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-routes.json
  - test/rust-host/fixtures/store-declaration-vectors.json
  - test/rust-host/command-routes.test.mjs
  - docs/platform/host-invocation-routing/spec.md
  - packages/process/rust/src/mapped.rs
  - packages/process/rust/tests/spawn_mapped.rs
  - test/util/spawn-detached-fgos.test.mjs
  - src/event-store/maintenance.mjs
  - scripts/git/e3-bench.mjs
  - test/distribution/native-addon.test.mjs
  - changelog.d/261203-1210-git-timeout-steps.md
  - apps/fgos/src/main.rs
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/architecture-map.md
  - packages/run-supervisor/rust/tests/head_request.rs
lead: head:lead-forgent-261203-0800-tier-2-5bc15
host: fg-server2-jdp2bv
---

# Tier 2 closes: Git reads never create or spawn, doors for land and undo, a short journal, an honest scanner, the addon moved out

This is step 4, tier 2, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-03,
with tier 1 (`261202-1059`) in its final phase-9 gate. Tier 2 is the stack value `T2-workspace`: `git`,
`terminal-control` and `session-rotation` (`components.yaml`).

**Scope.** Every open backlog row whose code change sits in those components, crossed with `scan-tier-2.md` and
re-checked on main at `cd88008fe4` (2026-12-03). None of the 35 scanned rows has landed since the scan, no active
plan claims any of them, and `p-7aqs6rhb2k` has come back (two fake `.fgos`/`installation` census entries at
`mutation-census.v1.json:4000-4079`). Option A of the standing order (`plans/standing-orders.md`, 2026-12-02 17:45,
"Stays on the earlier order") sends `p-rx55njw5fq` (git) here. `p-siokth5z3p` (git node addon out of the git package)
and `p-3xq25pxnbk` (rotation launcher) were opened from 1247's measure (`measure-layerings-after.md`). Scan defects
D1, D5 and D6 are still open; D3 and D4 are fixed on main (git and terminal-control `paths` cover their packages;
`host-runtime` is T0). Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-k6apgwaddh, p-ip5m4sbzyd, p-dgsxugpdgd, p-5nma4otpmf | already `done` on main |
| p-kkkgpg6dzc (rotation use cases to Rust) | size L, and its plan is "plan 2 session-rotation" of settled `ds-wham5txfkv`; phase 7 removes only the launcher exception, which the port keeps |
| p-lkbkcthzmi | what remains is a token-cost measurement and the owner's threshold decision; the closing report hands it to the secretary |
| p-auypprszfz | area session-host (T3); what remains is a fixture in worker seat selection (T5) |
| p-qyngb673pm | the fix is a host verb in `apps/fgos` (T9) that routes a plain sync through the existing catch-up door |
| `src/git/main-checkout-delete-guard.mjs` to Rust | step S1 of running plan `261114-2051` |
| p-x27xexadzk | supervision (option A sends it to its own tier) |
| the crate split of `q-o3phawkaug` | the question is open; its default (A) opens a row at tier-1 close for config's and identity's Git modules (T1 code). No row exists to trace; when it is opened, the secretary places it (a tier-1 follow-up, or an amendment of this plan) |
| scan "Unmapped" rows (p-zvc3iilh5w, p-uys2d2jgrm, p-32aibvgmma, p-avjhx3gxas, p-guquezcx6b, p-welrqxgcsc, p-kyen4k2k7z, p-4bkfiw7d3j, p-ga5w77rudy, p-ze62ygxmgw) | their code sits above tier 2, or no single door is named |
| stale branches and plans `261018-0914`, `261106-1216` (tier-2 part) | step-0 cleanup, the supervisor's (`cleanup-list.md`); `harden/t2-p08-census-slices` is an owner land-or-drop already in that list |

## Outcome

1. **Git reads never create or spawn.** `resolve_repo` checks topology before the floor probe, so a path that is not
   a repository spawns nothing. `open_at`, `trusted_root_at`, `incidents::open`, identity's `project.rs` and config's
   `provider.rs` reads use a constructor that refuses an absent root. `fgos version` reads HEAD from disk
   (p-35qnlm4om2, p-io2gcpqudb, p-wzpwaigt6j).
2. **The root door refuses a non-project.** Under `CallerTree`, a verb that would create or lock state is refused by
   the one root door with a named "no project here" error, never per verb; read-only listing creates no `.fgos`.
   The store-less verbs spawn nothing outside a repository and `gate-bypass show` creates nothing. The root door's
   fixtures are hermetic (p-xkkoaq6eoh, p-svch6wlwn3, p-yp3akvwsvx).
3. **Land's prepare window is owned.** A prepare that fails between the candidate commit and `wal.begin` discards
   the candidate through the no-chain path. Land's skip-worktree clear-and-restore has its owning test. The
   never-dead catch-up wrapper is gone (p-2xeig6lt7n, p-imgwkzc7zs, p-wwjdxn3mgx).
4. **Worktree delivery by content; Inspect sees skip-worktree.** A worktree whose HEAD or content is reachable from
   `origin/main` is removable, and the refusal names what it compared. Inspect lists the skip-worktree flag per path,
   and the projection writer refuses a skip-worktree target whose bytes differ from the index
   (p-t5cqbsbdnd, p-ojh4dcf6f2).
5. **The one-door scanner tells the truth.** A joined shim path is one entry, a Rust binding resolves in its own
   scope, the generated `.agents/skills/**` tree is not hashed, and the pre-commit census check runs one Git child per
   commit (p-7aqs6rhb2k, p-rjtloumx6o, p-vcoaluq6ix, p-vjf66nirrr).
6. **Tests never touch the real repository.** The harness's drop of `GIT_*` is asserted, the test Git guard also
   refuses `worktree add` and `core.bare` against the real repository, and fixtures that run Git outside the harness
   pass a clean environment. The cause of the 12-01 bare checkout is named (p-rx55njw5fq).
7. **Rotation without the launcher.** The replace-and-restart step moves out of `rotate.mjs` into session-host's
   existing head modules, and its ring exception is removed (p-3xq25pxnbk).
8. **One floor verdict per key.** The floor record keeps one verdict per key, the key holds only what changes Git's
   floor (binary, version, config stamps), and a confined process with a read-only state root opens the event store;
   the census scan runs to its end in a sandbox (p-ez232qhrbo, p-kum6n4k3wf, p-w26qcthj37).
9. **Two addon entries retired.** `readGitStatus` and `recoverGitOperations` leave the addon with their facade
   wrappers and Node tests; `native-load.test.mjs` probes state-root loading through another entry (p-t7lplkrfue).
10. **Undo through the refs door.** `undo_unpublished_commit` moves the branch by CAS through the refs door,
    journalled and read back, and a crash after the move is settled by `fgos git recover`. A land whose contained call
    fails `containment-unproven` after its local commit finishes publication or rolls back inside the same land; the
    cause is named (p-4ivt56ugjp, p-j4sbto5mzu).
11. **The driver says where time went.** A `git-timeout` names the step and each step's time (lock wait, spawn,
    run), and the fix follows the measured cause. The driver takes the Git program per driver, so no test mutates
    `PATH`. The macOS `git-spawn-failed` cause is named, fixed, or carried in an `#[ignore]` reason. A failed release
    build leaves no staging directory the next attempt refuses (p-7ww4jlg745, p-5pdhc3hexl, p-jjusaqtge3).
12. **The journal stays short.** One `fgos git compact` door drains finished Worktree and Refs chains and moves
    ledger entries older than 30 days (owner, 2026-11-26, in the row) to a readable, reversible archive. `fgos doctor`
    names the ledger size and the days left before the bound. `fgos git status` lists each retained chain with its
    journal cause (p-yx3a7mmhz6, p-djrgdijd2c, p-psi2tkvfxm).
13. **The addon leaves the git package; tier-2 model rows say what the code is.** `packages/git/node-addon/` moves to
    `packages/execution/node-addon/` (the execution seam the row names), crate name unchanged, so its T5 and
    dispatcher exceptions are gone. The git spec's Implementation line matches main (D1), session-rotation's `spec`
    names the session-host spec that holds rotation (D5), and the one-door scripts are in git's `paths` (D6)
    (p-siokth5z3p).

## Acceptance criteria

1. [core] `resolve_repo` calls topology before `require_floor` with one owning test in `driver.rs`; a removed state
   root stays absent after `fgos config show` and `fgos identity project` (one test per caller in
   `packages/git/rust/tests/incidents.rs`, `packages/identity/rust/tests/`, `packages/config/rust/tests/`);
   `packages/distribution/rust/src/lib.rs` has no `open_at`/`resolve_commit_ref` for the version; `cargo test -p
   fgos-git -p fgos-identity -p fgos-config -p fgos-distribution` passes.
2. [core] A locking verb run in a directory with no project refuses with the named "no project here" code from
   `invocation_root.rs` (rows in `test/rust-host/fixtures/invocation-root-table.json`); a listing there creates no
   `.fgos`; `apps/fgos/tests/cli_tests.rs` proves no spawn for a store-less verb outside a repository and that
   `gate-bypass show` creates nothing; `scratch()` roots under a guarded directory; `cargo test -p fgos-git -p fgos`
   passes.
3. [core] A Git test fails prepare between `commit-tree` and `wal.begin` and finds no candidate left;
   `packages/git/rust/tests/land.rs` owns the skip-worktree clear-and-restore; `rg -n 'fn catch_up_main_checkout\b'
   packages/git/rust/src` is empty; `cargo test -p fgos-git` passes.
4. [core] `fgos worktree remove` takes a worktree whose content is on `origin/main` under another hash, and the
   refusal names what it compared (one owning proof in `packages/git/rust/tests/worktree.rs`); Inspect reports
   skip-worktree (`packages/git/rust/tests/inspect.rs`); `cargo test -p fgos-git` passes.
5. [core] `node scripts/git-one-door-scan.mjs --root .` reports 0 undeclared; the regenerated census has no `binary
   ".fgos"` or `binary "installation"` entry and no `.agents/skills/` path; seeded fixtures under
   `test/fixtures/git-one-door/` prove the joined path and the scoped binding; `.githooks/pre-commit` runs one
   `cat-file --batch`; `node --test test/git/one-door.test.mjs test/githooks/census-drift.test.mjs
   test/scripts/git-one-door-declarations.test.mjs` passes.
6. [core] `test/scripts/run-tests.test.mjs` asserts `GIT_DIR` and `GIT_WORK_TREE` are dropped; the test Git guard
   refuses `worktree add` and a `core.bare` write against the real repository, with one owning test; the closing
   report names the 12-01 cause or says how far the search got; `node scripts/run-tests.mjs test/scripts/
   test/git/commit-parent-death.test.mjs` passes and leaves `git -C <main checkout> worktree list` and `core.bare`
   unchanged.
7. [core] `rotate.mjs` imports no head-start module and calls no `spawnDetachedCli`; `components.yaml` has no
   exception on `src/session-rotation/rotate.mjs`; `node --test test/session-rotation/ test/session-host/` and `node
   --test test/architecture.test.mjs` pass; `test/node-files-baseline.txt` does not grow.
8. [core] A driver test proves two floor keys coexist in the record and that a key change of build stamp alone reuses
   the verdict; a test opens the event store from a process whose state root is read-only; `cargo test -p fgos-git -p
   fgos-event-store` passes.
9. [core] `rg -n 'readGitStatus|recoverGitOperations' src test packages/git` is empty; `node --test
   test/git/native-load.test.mjs` passes through another entry; `packages/git/rust/tests/incidents.rs` owns the
   "another writer's operation is kept" case.
10. [core] A Git test shows a concurrent ref move makes the undo refuse and a crash after the ref move is settled by
    recover; a supervision or Git test shows a `containment-unproven` failure after the local commit leaves main not
    ahead of origin; the closing report names the cause; `cargo test -p fgos-git -p fgos-supervision` passes.
11. [core] A `git-timeout` refusal carries per-step times (test in `driver.rs`); `rg -n 'set_var\("PATH"'
    packages/git/rust/tests packages/supervision/rust/tests` is empty; `cargo test -p fgos-git -p fgos-supervision`
    passes; a failed `scripts/build-rust-distribution.mjs` run leaves no staging directory, or its refusal names how to
    clear it.
12. [debt-ok] The macOS `git-spawn-failed` cause is named and fixed, or `packages/identity/rust/tests/mint.rs` carries
    it in an `#[ignore]` reason. Proven only on the macOS CI leg after push; a red run is named debt with its log link.
13. [core] `fgos git compact` drains a 1 000-chain finished backlog on a test repository with no change to worktree-add
    latency; one test at the lowest layer proves the archive move keeps every entry readable and changes nothing a scan
    reports; `fgos doctor` shows the ledger size and days left; `fgos git status` lists each retained chain's cause;
    `changelog.d/261203-0800-git-compact.md` names the verb; `cargo test -p fgos-git -p fgos` and `node --test
    test/rust-host/ test/cli/subcommand-flag-drift.test.mjs` pass.
14. [core] `packages/git/node-addon` does not exist and `packages/execution/node-addon/Cargo.toml` names crate
    `fgos-node-addon`; `components.yaml` carries no `T5-execution`/`dispatcher` exception under a git path;
    session-rotation's `spec` is `docs/platform/session-host/spec.md`; git's `paths` include
    `scripts/git-one-door-scan.mjs` and `scripts/lib/git-spawn-match.mjs`; `docs/platform/git/spec.md`'s
    Implementation line matches main; `node --test test/architecture.test.mjs` passes and its reports show no violation
    in git, terminal-control or session-rotation paths.
15. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report;
    `p-d2dc4f2e` records its tier-2 part done (`terminal-control/rust/src/core.rs:641,697-725`, tests
    `core_failures.rs:569-675`) and moves to area `execution-core` for the rest. `npm test` and `cargo test
    --workspace` are green on the merged tree (`fgos release check --worktree <integration worktree>`).

## Non-goals

- Every item in the table above.
- New Node files. New code is Rust; `test/node-files-baseline.txt` only shrinks.
- Renaming the addon crate, or changing how `src/native/door.mjs` and release staging find it (both go by crate name
  and the release manifest).
- Owning `.githooks/pre-commit` by a component. It holds many guards; phase 5 only batches the census check.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Driver constructor that refuses an absent root for reads | git | survivor: `GitDriver::new_if_root_exists` (`driver.rs:283`); retired: the root-creating `Self::new` on read paths |
| Disk-only HEAD read | git | survivor: the disk-only topology read beside `topology_at`; retired: `open_at` + `resolve_commit_ref` in `distribution/src/lib.rs` |
| "No project here" refusal | git | survivor: the invocation root door (`invocation_root.rs`), door row `resolve-invocation-root`; retired: per-verb `found:false` handling |
| Undo through the refs door | git | survivor: the refs CAS door (`refs.rs`) and the WAL; retired: the raw `reset --mixed` in `undo_unpublished_commit` |
| `fgos git compact` (chain compaction and ledger archive) | git | survivor: `wal.rs` `compact`, door row `compose-git-status-and-recovery` widened; one subcommand of the existing `git` verb, no new verb |
| Per-chain journal cause | git | survivor: `fgos git status` (`incidents.rs` `JournalFacts`); no new verb |
| Per-driver Git program | git | survivor: the driver's `build()`; retired: the process-wide `static GIT: OnceLock` |
| Real-repository Git guard in tests | git | survivor: `scripts/lib/test-git-config-guard.mjs`, widened from `git config` to `worktree add` and `core.bare` |
| Rotation's replace-and-restart step | session-host | survivor: the existing `src/session-host/head-*.mjs` modules; retired: the launcher exception on `rotate.mjs` |
| Node addon home | execution-core | survivor: `packages/execution/` (the execution seam named by p-siokth5z3p); retired: the `T5-execution`/`dispatcher` exception on `packages/git/node-addon/`. The hexagon `entry` exception on its `lib.rs` moves with it |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Git reads never create or spawn](phase-01-reads-never-create-or-spawn.md) | - | packages/git/rust/src/driver.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, packages/identity/rust/src/project.rs, packages/identity/rust/tests/**, packages/config/rust/src/provider.rs, packages/config/rust/tests/**, packages/distribution/rust/src/lib.rs | 1 | done |
| 2 | [The root door refuses a non-project](phase-02-root-door-refuses-a-non-project.md) | - | packages/git/rust/src/invocation_root.rs, test/rust-host/fixtures/invocation-root-table.json, apps/fgos/src/invocation_doors.rs, apps/fgos/src/wiring/authority.rs, apps/fgos/src/wiring/lock_status.rs, packages/work-state/rust/src/lib.rs, apps/fgos/tests/cli_tests.rs, `packages/component-authority/model/doors/resolve-invocation-root.yaml`, `docs/platform/git/spec.md`, `changelog.d/261203-0800-no-project-here.md`, `changelog.d/261203-0945-no-project-here.md`, `test/rust-host/invocation-root-table.test.mjs`, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-routes.json`, `test/rust-host/fixtures/store-declaration-vectors.json`, `test/rust-host/command-routes.test.mjs`, `docs/platform/host-invocation-routing/spec.md` | 1 | done |
| 3 | [Land's prepare window owned; wrapper gone](phase-03-land-prepare-window.md) | - | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/pending_op_liveness.rs | 1 | done |
| 4 | [Worktree delivery by content; Inspect sees skip-worktree](phase-04-worktree-delivery-and-skip-worktree.md) | - | packages/git/rust/src/worktree.rs, packages/git/rust/src/inspect.rs, packages/git/rust/tests/worktree.rs, packages/git/rust/tests/inspect.rs, `src/setup/instruction-projections.mjs`, `test/setup/instruction-projections.test.mjs`, `packages/git/contracts/ports.v1.json`, `apps/fgos/src/wiring/supervision.rs`, `docs/platform/supervision/spec.md`, `core/skills/fgos-lead/SKILL.md`, `changelog.d/261203-0950-worktree-delivery-by-content.md` | 1 | done |
| 5 | [The one-door scanner tells the truth](phase-05-one-door-scanner.md) | - | scripts/git-one-door-scan.mjs, scripts/lib/git-spawn-match.mjs, test/fixtures/git-one-door/**, test/git/one-door.test.mjs, test/scripts/git-one-door-declarations.test.mjs, .githooks/pre-commit, test/githooks/census-drift.test.mjs | 1 | done |
| 6 | [Tests never touch the real repository](phase-06-tests-never-touch-the-real-repo.md) | - | scripts/run-tests.mjs, test/scripts/run-tests.test.mjs, scripts/lib/test-git-config-guard.mjs, test/git/commit-parent-death.test.mjs, `test/scripts/test-git-config-guard.test.mjs` | 1 | done |
| 7 | [Rotation without the launcher](phase-07-rotation-without-the-launcher.md) | - | src/session-rotation/rotate.mjs, src/session-host/head-start.mjs, src/session-host/head-request.mjs, test/session-rotation/**, test/session-host/**, packages/component-authority/model/components.yaml, `src/util/spawn-detached-fgos.mjs`, `test/distribution/source-payload.test.mjs`, `packages/run-supervisor/contracts/head-request.v1.json`, `packages/session-host/contracts/rotation-files.v1.json`, `packages/session-host/rust/src/rotation/mod.rs`, `test/suite-baseline.json`, `packages/component-authority/model/doors/node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml`, `src/session-host/head-request-client.mjs` | 1 | done |
| 8 | [One floor verdict per key](phase-08-floor-verdict-per-key.md) | 1 | packages/git/rust/src/driver.rs, packages/event-store/rust/tests/** | 2 | done |
| 9 | [Two addon entries retired](phase-09-addon-entries-retired.md) | 1, 6 | packages/git/node-addon/src/git.rs, packages/git/node-addon/src/lib.rs, src/git/**, test/git/worktree-recovery.test.mjs, test/git/commit-parent-death.test.mjs, test/git/native-load.test.mjs, test/direct/merge-gate.test.mjs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, `scripts/git/e3-bench.mjs`, `packages/component-authority/model/doors/compose-git-status-and-recovery.yaml` | 2 | done |
| 10 | [Undo through the refs door; containment-unproven settled in the land](phase-10-undo-through-the-refs-door.md) | 3, 4 | packages/git/rust/src/land.rs, packages/git/rust/src/refs.rs, packages/git/rust/src/wal.rs, packages/git/rust/src/recovery.rs, packages/git/rust/tests/land_push_catch_up.rs, packages/git/rust/tests/recovery_matrix.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, `packages/git/rust/src/worktree.rs`, `packages/process/rust/src/mapped.rs`, `packages/process/rust/tests/spawn_mapped.rs`, `src/util/spawn-detached-fgos.mjs`, `test/util/spawn-detached-fgos.test.mjs`, `src/event-store/maintenance.mjs`, `apps/fgos/src/invocation_doors.rs` | 2 | done |
| 11 | [The driver says where time went](phase-11-driver-step-timing.md) | 8, 10 | packages/git/rust/src/driver.rs, packages/git/rust/src/inspect.rs, packages/git/rust/tests/sequence.rs, packages/git/rust/tests/head_switch.rs, packages/git/rust/tests/ssh_transport.rs, packages/git/rust/tests/head_in_listing.rs, packages/git/rust/tests/publication_children.rs, packages/supervision/rust/tests/**, packages/identity/rust/tests/mint.rs, scripts/build-rust-distribution.mjs, `test/distribution/native-addon.test.mjs`, `changelog.d/261203-1210-git-timeout-steps.md` | 3 | done |
| 12 | [The journal stays short](phase-12-journal-stays-short.md) | 1, 4, 9, 10 | packages/git/rust/src/wal.rs, packages/git/rust/src/worktree.rs, packages/git/rust/src/refs.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/worktree.rs, packages/git/rust/tests/incidents.rs, packages/git/rust/tests/recovery_matrix.rs, apps/fgos/src/wiring/git_incidents.rs, apps/fgos/src/wiring/doctor/git.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, packages/host-runtime/rust/src/catalog.rs, packages/host-runtime/contracts/command-route-annotations.json, test/rust-host/parity-cases/git.cases.mjs, test/cli/subcommand-flag-drift.test.mjs, changelog.d/261203-0800-git-compact.md, `packages/component-authority/model/doors/compose-git-status-and-recovery.yaml`, `apps/fgos/src/main.rs`, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json`, `packages/host-runtime/contracts/command-routes.json` | 3 | done |
| 13 | [The addon leaves the git package; tier-2 model rows](phase-13-addon-to-execution-and-model.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12 | packages/git/node-addon/**, packages/execution/node-addon/**, Cargo.toml, Cargo.lock, packages/git/rust/src/driver.rs, test/architecture.test.mjs, packages/component-authority/model/components.yaml, packages/component-authority/model/doors/**, domains/coding/slice-kinds.yaml, docs/platform/git/spec.md, docs/platform/component-boundary.md, docs/platform/config/spec.md, docs/platform/graph/spec.md, docs/platform/README.md, docs/platform/write-scope/spec.md, docs/platform/session-host/spec.md, docs/reading-map.md, `docs/platform/governance.md`, `docs/platform/system-overview/spec.md`, `docs/platform/architecture-map.md` | 4 | done |
| 14 | [Integrate, gate, close the rows](phase-14-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13 | plans/261203-0800-tier-2-git-terminal-rotation-one-door/reports/**, plans/backlog/p-35qnlm4om2-*.md, plans/backlog/p-io2gcpqudb-*.md, plans/backlog/p-wzpwaigt6j-*.md, plans/backlog/p-xkkoaq6eoh-*.md, plans/backlog/p-svch6wlwn3-*.md, plans/backlog/p-yp3akvwsvx-*.md, plans/backlog/p-2xeig6lt7n-*.md, plans/backlog/p-imgwkzc7zs-*.md, plans/backlog/p-wwjdxn3mgx-*.md, plans/backlog/p-t5cqbsbdnd-*.md, plans/backlog/p-ojh4dcf6f2-*.md, plans/backlog/p-7aqs6rhb2k-*.md, plans/backlog/p-rjtloumx6o-*.md, plans/backlog/p-vcoaluq6ix-*.md, plans/backlog/p-vjf66nirrr-*.md, plans/backlog/p-rx55njw5fq-*.md, plans/backlog/p-3xq25pxnbk-*.md, plans/backlog/p-ez232qhrbo-*.md, plans/backlog/p-kum6n4k3wf-*.md, plans/backlog/p-w26qcthj37-*.md, plans/backlog/p-t7lplkrfue-*.md, plans/backlog/p-4ivt56ugjp-*.md, plans/backlog/p-j4sbto5mzu-*.md, plans/backlog/p-7ww4jlg745-*.md, plans/backlog/p-5pdhc3hexl-*.md, plans/backlog/p-jjusaqtge3-*.md, plans/backlog/p-yx3a7mmhz6-*.md, plans/backlog/p-djrgdijd2c-*.md, plans/backlog/p-psi2tkvfxm-*.md, plans/backlog/p-siokth5z3p-*.md, plans/backlog/p-d2dc4f2e-*.md, `apps/fgos/tests/cli_tests.rs`, `packages/run-supervisor/rust/tests/head_request.rs` | 5 | done |

Wave 1 phases (1-7) share no file and may run at once. Hot files are serialized by wave: `driver.rs` (1, then 8, then
11, then 13 for one path string), `land.rs` (3, then 10), `incidents.rs` (1, then 9, then 12), `worktree.rs` (4, then
12; phase 10 widens to it only if the containment cause sits there), `wal.rs` and `refs.rs` (10, then 12),
`components.yaml` (7, then 13). Phase 13 moves the addon last, so no earlier phase edits a path it moves. The census,
`command-routes.json` and the rendered skills are regenerated at land (`land.regenerate`), so no phase owns them.
Waves state only what may run together; the lead starts no more phases at once than the machine's capacity allows (one
release gate per machine). Capabilities: phases 1-13 `code:implement`, phase 14 `code:test`.

Cross-plan overlap: `261202-1059` (tier 1) is in its phase-9 gate, which writes only its reports and rows, and this
plan is `blockedBy` it, so tier 2 starts on a closed tier 1 (D4: each tier checked before the next). If the
`q-o3phawkaug` split row is opened, its config and identity modules meet phase 1's `project.rs` and `provider.rs` at
land.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261203-0800-tier-2-git-terminal-rotation-one-door` and
`fgos resource-check --plan plans/261203-0800-tier-2-git-terminal-rotation-one-door`.

Prior art reused: `GitDriver::new_if_root_exists`, the disk-only `topology_at`, the invocation root door and its
table fixture, `remove_failed_candidate`, `catch_up_main_checkout_settling`, the refs CAS door and the WAL, `wal.rs`
`compact`, `JournalFacts`, the `git status`/`recover` wiring (`5c65b4c41a`, `70138a9733`), the test harness env
allow-list (`f2c833f2df`) and Git config guard, session-host's head modules, and `wait_for_shell` in terminal-control
(already done). Missing and added: one `git compact` subcommand and one "no project here" refusal code.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change, and no new component: phase 13 moves the addon into an existing
component's directory and updates rows through `declare update`. Phase 2 narrows behaviour (a locking verb refuses
outside a project) and phase 6 narrows what tests may do. The 30-day ledger period is the owner's decision recorded in
p-yx3a7mmhz6 (2026-11-26). The archive keeps every entry readable and the move is reversible. Every step reverts with
its merge.

### Split

Parallel phases by file boundary, with the Git crate's hot files serialized across four waves, landed as one plan. Each
phase moves one rule to its one door and deletes the copy in the same branch. The addon move comes last so no phase
edits a moving path. The reverse path is a revert of each merge. Only `fgos git compact` touches state outside the
repository (the journal ledger), and only in its tests and through its own reversible archive.

## Owner questions

None. `q-o3phawkaug` belongs to tier 1. p-lkbkcthzmi's threshold decision stays with its row, and the closing report
hands it to the secretary.

## Risks and rollback

- **The "no project here" refusal breaks a caller that relied on silent creation.** Phase 2 lists every `CallerTree`
  caller and proves each refusal. The changelog fragment names the behaviour change.
- **The floor key change re-runs the probe once per machine.** That is one probe per build on first run, then reuse.
- **Undo through CAS refuses where the raw reset succeeded.** A concurrent ref move now refuses by name instead of
  silently moving the branch back; recover settles a crash.
- **`containment-unproven` cause not found.** The criterion still requires main never ahead of origin; the report
  says how far the search got.
- **The addon move breaks a path-based consumer.** The builds go by crate name and staging goes by manifest
  (`scripts/git-addon.mjs`, `scripts/lib/git-addon-stage.mjs`, `src/native/door.mjs`). Phase 13 runs `rg` for the old
  path and `npm run fgos:dev -- version` before landing.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
