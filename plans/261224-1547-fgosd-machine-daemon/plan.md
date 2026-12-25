---
contract: plan-v1
title: "fgosd: one always-alive daemon per user account pulses every project, on Linux, macOS and Windows"
status: draft
blockedBy: []
footprint:
  - packages/distribution/rust/src/daemon_control.rs
  - packages/distribution/rust/src/daemon_move.rs
  - packages/distribution/rust/src/lib.rs
  - packages/fgosd/rust/src/files.rs
  - packages/fgosd/contracts/machine-files.v1.json
  - scripts/lib/git-one-door-declarations.v1.json
  - packages/distribution/rust/src/source_payload.rs
  - packages/distribution/contracts/internal-route.source-payload.v1.json
  - .fgos/config.yaml
  - packages/component-authority/model/doors/process-facts-proc.yaml
  - packages/component-authority/model/doors/run-bounded-child.yaml
  - plans/261224-1547-fgosd-machine-daemon/**
  - Cargo.toml
  - Cargo.lock
  - packages/fgosd/**
  - packages/process/rust/**
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/holder-lock/contracts/lock-registry.schema.v1.json
  - packages/scheduler/authority-row.json
  - packages/scheduler/rust/src/ports.rs
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - packages/component-authority/model/doors/managed-timer.yaml
  - packages/distribution/rust/**
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/rust/src/catalog.rs
  - packages/git/contracts/mutation-census.v1.json
  - apps/fgos/Cargo.toml
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/daemon.rs
  - apps/fgos/src/wiring/scheduler.rs
  - apps/fgos/src/wiring/uninstall.rs
  - apps/fgos/src/wiring/supervision/cleanup.rs
  - apps/fgos/src/wiring/doctor/mod.rs
  - apps/fgos/src/wiring/doctor/mailbox.rs
  - apps/fgos/src/wiring/doctor/daemon.rs
  - apps/fgos/src/wiring/doctor/identity.rs
  - apps/fgos/tests/daemon_verbs.rs
  - domains/coding/rust/src/test/depmap.rs
  - scripts/build-rust-distribution.mjs
  - scripts/run-tests.mjs
  - scripts/lib/test-dep-recorder.mjs
  - test/rust-host/release-tree.test.mjs
  - test/rust-host/fgctl-init-fixture.mjs
  - test/rust-host/fgctl-upgrade.test.mjs
  - test/rust-host/fixtures/store-declaration-vectors.json
  - test/rust-host/vectors/envelope/version.json
  - test/setup/doctor-registry.test.mjs
  - test/suite-baseline.json
  - test/architecture.test.mjs
  - tools/platform-probe/windows-logon-task.ps1
  - .github/workflows/platform-probe.yml
  - .github/workflows/fgosd.yml
  - .github/workflows/ci.yml
  - .github/workflows/release-assets.yml
  - docs/platform/fgosd/spec.md
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/platform/scheduler/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/packaging-distribution/contracts/release-manifest.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - docs/reading-map.md
  - changelog.d/261224-1547-fgosd-machine-daemon.md
source:
  - plans/discussions/ds-dewrrfsb7k-fgosd-machine-process/DISCUSSION.md
  - p-feeimsknln
  - p-kseqejvrjg
keepOpen:
  - p-kseqejvrjg
created: 2026-12-24
lead: lead
host: fg-server2-jdp2bv
---

# fgosd: one always-alive daemon per user account

Mode: high-risk (new long-lived process, three operating systems, install and upgrade path, replaces the only clock of
every project on a machine). A smaller lane would not be honest: a defect here stops all recurring work of a machine.

Settled discussion: `plans/discussions/ds-dewrrfsb7k-fgosd-machine-process/DISCUSSION.md` (decisions D1-D6 in section 4,
design and the eight coordinator rules in section 6, the task in section 7). D7, D8, Q7 and Q8 there belong to
`p-zkqi6v7h45`, not here. Row `p-kseqejvrjg` stays open: its Done-when is about the text of `ds-64l3h22msc`, which this
plan does not edit.

## Facts checked on main at 1ef7077500

- **Today's clock.** `packages/distribution/rust/src/timer.rs` writes one OS unit per project running
  `<release>/bin/fgos scheduler pulse --dir <project>` every 60 s; the unit carries the project's PATH, HOME and herdr
  variables (`service_vars`, `wake_path`, `pin_installed_caller_env`). Callers: `apps/fgos/src/wiring/doctor/mailbox.rs`
  (`scheduler-timer`, `stranded-timer-units`), `wiring/uninstall.rs`, `wiring/supervision/cleanup.rs` (reports only).
  `Host::scheduler()` is `None` on Windows.
- **The activation door reaches the new host already.** `init_workspace`, `upgrade_workspace` and `repair_workspace` in
  `packages/distribution/rust/src/init.rs` all end in `run_tail`, which runs the *newly activated* release's
  `fgos doctor --json` and, when a row with a fix does not pass, `fgos doctor --fix`. So a doctor fix installs `fgosd` even
  when the `fgctl` doing the upgrade is older than this plan. The machine install lock is free during the tail (taken only
  in `stage_release` and `uninstall`).
- **No release carries a version number.** `scripts/build-rust-distribution.mjs` writes `releaseVersion` only when asked, and
  no caller asks (`package-release-assets.mjs` included); every one of the releases staged on fg-server2 has none. The manifest type already
  has the optional fields `createdAt` and `sourceRevision`, which nothing writes. See assumption A1.
- **Fixed name, fake home.** The Node suites run with a temporary `HOME` (`test/rust-host/fgctl-init-fixture.mjs`) and
  `systemctl --user` still reaches the real user manager. Per-project unit names are hashes, so this never collided; a
  unit named `fgosd` would. The install door must refuse when `HOME` is not the account's own home.
- **Not writable from a cage.** The state root, `~/.local/bin` and `~/.config/systemd/user` are read-only inside a confined
  head (checked from this session). The project list decides what `fgosd` runs outside any cage, so it lives there.
- **Process door.** `spawn_mapped` (Unix) and `platform::windows_spawn::spawn` give a child the caller can reap and leak no
  handle; `spawn_detached` never reaps. There is a pidfd helper on Linux only (`control::exit_descriptor`); nothing waits
  on several children. `spawn_detached` on Windows uses `DETACHED_PROCESS`, whose console grandchildren open windows.
- **Pulses are slow today.** From the journal of this project's unit: 198 pulses on 2026-12-24 since 09:00 took a median of 114 s, at
  most 394 s; over three days 2,586 pulses had a median of 27.7 s and 25% ran over 60 s. The 0.18 s in the discussion was
  measured on `fgos scheduler jobs`. The cause lies in the pulse, not in who sends it: row `p-5hwg6mwj5z`. No limit or wait of
  this plan may assume a fast pulse.
- **The project's active release** is answered by `activated_host_bin` in `packages/host-runtime/rust/src/activation.rs`, a small read with
  the launcher's own rule, in a crate `fgos-holder-lock` already depends on.
- **`Restart=on-failure` is not "always".** `man systemd.service`: SIGTERM, SIGINT, SIGHUP and SIGPIPE count as clean exits.
- **CI.** `holder-lock-cross-platform.yml` marks its macOS and Windows jobs `continue-on-error`, so it cannot be the gate of
  criteria 14 and 15.
- **Prior art.** `git log -S fgosd` shows only documents: no earlier daemon existed or was removed. The closest are
  `fgos internal gate` (long-lived, 0.09 MB private) and `gateway_control.rs` (a detached process, no supervision).
- **Impact analysis.** `fgos dispatch decide --for impact-analysis` answers `in-process`, not stale: `impact-analysis: full`.
  Each phase runs `impact` upstream on every symbol it changes, with an `rg` cross-check.

## Outcome

Each user account on a machine has exactly one `fgosd`. The OS starts it through one install entry; a guard process
restarts it within seconds; it pulses the scheduler of every fgOS project on that machine every 60 seconds, on Linux
(systemd), macOS and Windows. The per-project OS timers are gone once `fgosd` has pulsed that project. The user does
nothing extra to get it. Restarting, killing or upgrading `fgosd` never ends an agent session.

## Acceptance criteria

The numbers and meaning are those of the discussion's section 6. "The fgosd workflow" is
`.github/workflows/fgosd.yml`: Linux, macOS and Windows, no `continue-on-error`, green on the plan branch before land.

1. [core] A killed `fgosd` runs again within 10 s on all three systems (the fgosd workflow, `packages/fgosd/rust/tests/lifecycle.rs`).
   Self-exit on a hang is proved with a fake clock in the crate; the product gets no switch that causes a hang.
2. [core] A session started by a pulsed job survives a kill, a stop and an upgrade of `fgosd`, on all three systems
   (`tests/lifecycle.rs`; the upgrade case in `packages/distribution/rust/tests/daemon_install.rs`; through the real OS entry in the fgosd workflow).
3. [core] Two projects on two different fgOS releases both get a pulse every 60 s (within 5 s); a hung project does not delay
   the other (`tests/pulse.rs`, with two activated stand-in releases). A pulse that itself runs past 60 s delays that project's next one,
   as today.
4. [core] A pulsed job finds `node`, `claude` and herdr at the same paths as under the project's own timer: the environment
   in the project entry equals the one read from the old unit (`daemon_entry.rs` tests on both unit formats), and a real pulsed child
   finds the tools on all three systems (`tests/pulse.rs`).
5. [core] Once every project is on a release with `fgosd`, the OS holds one fgOS entry. During the move no project goes more
   than 120 s without a pulse started or running, and a project on an older release keeps its timer and is named by doctor (phases 8, 9, 11).
6. [core] A second `fgosd` exits and sends no pulse (`tests/lifecycle.rs`).
7. [core] When a new `fgosd` cannot come up, the previous one is put back and pulses again (`tests/daemon_install.rs`).
8. [core] `fgos doctor` says clearly when `fgosd` is not running or Linux lacks linger; `--fix` repairs what is safe to repair;
   a project directory that is gone is skipped and reported (`apps/fgos/src/wiring/doctor/daemon.rs` tests).
9. [core] On Windows the registered task, read back, has no time limit and both battery flags off (the fgosd workflow).
10. [core] `fgos daemon uninstall` removes the OS entry and stops `fgosd`; no project data changes (`apps/fgos/tests/daemon_verbs.rs`, the fgosd workflow).
11. [core] After sleep each project gets one pulse, with no catch-up (fake clock, `packages/fgosd/rust/src/decide.rs`).
12. [core][live-proof: supervisor] After a reboot of fg-server2 on the activated release, pulses come back by themselves.
13. [core][live-proof: supervisor] On a real Windows machine, after logging in again pulses come back and no window shows during a pulse.
14. [core] With only the guard killed, pulses go on; killing `fgosd` next, pulses return within 10 s on Linux and macOS, 90 s on
    Windows; there are never two `fgosd` pulsing (the fgosd workflow, through the real OS entry).
15. [core] The budget of the discussion's section 6 holds on all three systems with 20 projects; going over it turns CI red
    (`packages/fgosd/rust/tests/budget.rs`).
16. [core] The coordinator passes the whole fake-clock table: constant death, cannot stop, wake from sleep, clock change, full disk,
    broken entry, guard back while `fgosd` lives (`packages/fgosd/rust/src/decide.rs`).
17. [core] `fgos daemon status` says "not running" when the lock is free, whatever the status file says (`daemon_verbs.rs`).
18. [core][live-proof: supervisor] 24 hours on fg-server2: `fgosd` never dies by itself and its private memory grows by at most 1 MB
    (both read from `fgos daemon status`).

## Non-goals

- Keeping the gateway, bus or connector, and any code for such parts: the gateway cluster adds N2 with its first real part.
  `fgos gateway start|stop|status` stays as it is until then.
- A pulse on a machine without systemd (WSL, container): doctor says so, as today. Reviving `fgosd` from any `fgos` command (A11).
- Changing what the scheduler, the watcher or any job does; making pulses themselves faster (`p-5hwg6mwj5z`).
- The bridge between machines (D7, D8), and editing `ds-64l3h22msc`.

## Approach

**Shape.** One crate, `packages/fgosd/rust`, with a small library and one binary in two roles: `fgosd guard` (what the OS
starts) and `fgosd run` (the worker, D4). It depends only on `fgos-process`, `fgos-holder-lock`, `fgos-host-runtime`,
`fgos-durable-file` and `serde_json`. It knows nothing of installing releases or of OS entries; those stay in `packages/distribution`.

**Everything a person or a door changes is a file** under `<home>/.local/state/fgos/fgosd/` (the account's default state
root, whatever `FGOS_STATE_HOME` says):

| File | Writer | Meaning |
|---|---|---|
| `projects/<stem>.json` | the install door | one project: directory and environment, never a program. One file each, so two activations never lose each other's write |
| `wanted.json` | only `fgos daemon start, stop, restart` and an uninstall | the owner's wish; absent means run, so starting never needs free disk |
| `installed.json` | the install door | the installed binary: digest, source time, and `trying` or `good`, and a short list of `rejected` digests |
| `status.json` | the worker | a view only; the lock `locks/fgosd.lock` is the truth |
| `guard.json` | the guard | a view only: which guard runs |

**Stopping and starting without the OS.** The guard stays alive when the owner stops `fgosd`: it ends the worker and waits. The OS entry can therefore say
"always restart" on all three systems, no exit code carries meaning for the OS, and starting again works from any shell.

**Replacing without the OS.** The install door swaps the file. The guard notices within 2 s, starts the new worker, and becomes the
new file only after that worker has finished one turn; otherwise it runs the previous file. No service manager is needed, nothing says "stopped" meanwhile, and a door killed
halfway leaves either version running or a `trying` record that the next `fgos doctor --fix` settles. If the new guard itself dies
later, the OS keeps restarting whatever is at that path, so putting the old file back is enough.

**Which release pulses a project** is decided at each pulse by `activated_host_bin`. A rollback, an uninstall by an older release or a deleted
release can then never leave `fgosd` running the wrong program, and the list file cannot name a program at all. The question is asked in a short
child process per pulse, so a project file that never answers stops only its own project.

**Capacity.** With 4 young pulses at a time and pulses of 114 s, about 5 projects can start per minute; with pulses under 10 s, more than 20.

**The move never waits for a pulse in the foreground.** A detached helper waits up to 15 minutes for the first good pulse and then removes the old timer.

**Rejected:** driving install from `fgctl` (an older `fgctl` would never install it; the tail already runs in the new release);
one shared `projects.json` (needs a lock and loses writes without one); `fgosd` inside the `fgos` binary (92 MB, fails the
budget); an async runtime (excluded in section 6); the keeper deleting old timers (D4 of `ds-5o4n4rmclt`: it only reports).

**Assumptions pinned here** (small gaps in the settled design; both are in the approval question):

- **A1, which `fgosd` is newer.** The design orders by the version number in the release manifest, and no release has one.
  The builder will write the existing fields `createdAt` (time of the source commit) and `sourceRevision`. `fgosd` is
  replaced only by a strictly newer one, so two builds of one commit never replace each other. A release with no `createdAt`
  installs `fgosd` only where none is installed. Never a downgrade. A release built from a branch can become the machine's `fgosd`.
- **A2, the last project.** Uninstalling fgOS from the last listed project also removes `fgosd`, because no `fgos` would be left
  to remove it.

**Order.** Primitives, Windows facts and the pure core first; then the binary; then release and OS entry in parallel;
then install, verbs, documents, integration. `fgos backlog query top-unblock` ranks `p-feeimsknln` first (3 newly unblocked).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The machine daemon: guard, worker, coordinator, pulse source, status | declare: component fgosd | approved q-7unthrvp6b (D12 of ds-64l3h22msc), role per D1 and D5; stack=T3-event, hexagon=infra, orchestration-ring=none, domain-scope=core; new crate packages/fgosd/rust, which depends only on the process, holder-lock, host-runtime and durable-file crates. Placement is checked by `fgos coding authority check --diff` in phase 3, once the row exists |
| Machine files contract (project entry, wanted, installed, status) | declare: contract fgosd-machine-files | model row id `fgosd/machine-files.v1`; provider fgosd, consumer packaging-distribution; file packages/fgosd/contracts/machine-files.v1.json |
| Reapable child and "wait for any of these to exit", per OS | process | at: packages/process/rust/src/supervised.rs |
| The account's own home; private memory and CPU of a process | process | at: packages/process/rust/src/facts.rs |
| One OS entry for `fgosd` on three systems | managed-timer | survivor: packages/distribution/rust/src/daemon_entry.rs and the removal half of timer.rs; retired: rendering, enabling and checking a per-project pulse unit in packages/distribution/rust/src/timer.rs; at: packages/distribution/rust/src/daemon_entry.rs |
| Install, replace, put back, uninstall `fgosd` | packaging-distribution | at: packages/distribution/rust/src/daemon_install.rs; uses: packages/fgosd/rust/src/lib.rs |
| `entries.fgosd`, and writing `createdAt` and `sourceRevision` | docs.packaging-distribution/release-manifest | additive fields of the manifest |
| `fgos daemon start, stop, restart, status, uninstall` | host-surface | at: apps/fgos/src/wiring/daemon.rs |
| Doctor rows `machine-daemon`, `machine-daemon-linger`, `machine-daemon-projects` | doctor-readiness-registry | survivor: `machine-daemon`; retired: row and fix `scheduler-timer`; at: apps/fgos/src/wiring/doctor/daemon.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Process door: reapable children and waiting for any of them](phase-01-process-door.md) | - | packages/process/rust | 1 | done |
| 2 | [Windows facts: can a normal user's task keep it alive](phase-02-windows-facts.md) | - | tools/platform-probe/windows-logon-task.ps1, .github/workflows/platform-probe.yml | 1 | done |
| 3 | [Component, contract, spec and the pure coordinator](phase-03-coordinator-core.md) | - | Cargo.toml, Cargo.lock, packages/fgosd/rust/Cargo.toml, packages/fgosd/rust/src/lib.rs, packages/fgosd/rust/src/decide.rs, packages/fgosd/rust/src/files.rs, packages/fgosd/contracts, packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, packages/holder-lock/contracts, docs/platform/fgosd/spec.md, docs/platform/README.md, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, docs/reading-map.md | 1 | done |
| 4 | [The binary: guard, worker, pulses](phase-04-daemon-binary.md) | 1, 3 | packages/fgosd/rust, Cargo.lock | 2 | done |
| 5 | [The release ships fgosd and says when it was built](phase-05-release-ships-fgosd.md) | 4 | packages/distribution/rust/src/manifest.rs, packages/distribution/rust/src/canonical.rs, packages/distribution/rust/src/verify.rs, packages/distribution/rust/tests/schema_golden.rs, scripts/build-rust-distribution.mjs, scripts/run-tests.mjs, scripts/lib/test-dep-recorder.mjs, domains/coding/rust/src/test/depmap.rs, test/rust-host/release-tree.test.mjs, .github/workflows/ci.yml, .github/workflows/release-assets.yml, docs/platform/packaging-distribution/contracts/release-manifest.md | 3 | done |
| 6 | [One OS entry, the project list, and the old timer's removal half](phase-06-os-entry-and-project-list.md) | 2, 4 | packages/distribution/rust/Cargo.toml, packages/distribution/rust/src/lib.rs, packages/distribution/rust/src/daemon_entry.rs, packages/distribution/rust/src/timer.rs, packages/distribution/rust/tests/goldens, packages/component-authority/model/doors/managed-timer.yaml, test/architecture.test.mjs, Cargo.lock | 3 | done |
| 7 | [Install, replace and put back fgosd](phase-07-install-door.md) | 5, 6, 12 | packages/distribution/rust, Cargo.lock | 4 | done |
| 8 | [Move from the old timer, uninstall, the real OS entry in CI](phase-08-move-and-uninstall.md) | 7 | packages/distribution/rust, Cargo.lock, .github/workflows/fgosd.yml | 5 | done |
| 9 | [The fgos daemon verbs, doctor rows and project uninstall](phase-09-verbs-and-doctor.md) | 8 | apps/fgos/Cargo.toml, apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, apps/fgos/src/wiring, apps/fgos/tests/daemon_verbs.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/component-authority/model/doors/managed-timer.yaml, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/rust/src/catalog.rs, test/architecture.test.mjs, test/rust-host/fgctl-init-fixture.mjs, test/rust-host/fgctl-upgrade.test.mjs, test/rust-host/fixtures/store-declaration-vectors.json, test/rust-host/vectors/envelope/version.json, test/setup/doctor-registry.test.mjs, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, Cargo.lock | 6 | draft |
| 10 | [Delete the per-project timer writer](phase-10-old-timer-removal.md) | 9 | packages/distribution/rust/src/timer.rs, packages/distribution/rust/tests/goldens, packages/component-authority/model, packages/scheduler/authority-row.json, packages/scheduler/rust/src/ports.rs, test/architecture.test.mjs, apps/fgos/src/wiring/doctor/mailbox.rs, apps/fgos/src/wiring/scheduler.rs, docs/platform/architecture-map.md, docs/platform/component-boundary.md | 7 | draft |
| 11 | [Documents, the whole move end to end, closing gate](phase-11-documents-and-integration.md) | 10 | docs/platform/fgosd/spec.md, docs/platform/scheduler/spec.md, docs/platform/supervision/spec.md, docs/platform/packaging-distribution/spec.md, changelog.d/261224-1547-fgosd-machine-daemon.md, packages/git/contracts/mutation-census.v1.json, test/suite-baseline.json, packages/distribution/rust/tests, plans/261224-1547-fgosd-machine-daemon/reports | 8 | draft |
| 12 | [Budget, and the workflow on three systems](phase-12-budget-and-workflow.md) | 4 | packages/fgosd/rust/tests/budget.rs, packages/fgosd/rust/Cargo.toml, .github/workflows/fgosd.yml | 3 | draft |

Phase 12 runs in wave 3. The mutation census is a generated file: the lead regenerates it on the plan
branch after each merge, and phase 11 checks it whole.

Estimate: about 3,000 lines of source and 3,200 of tests added, about 500 removed from `timer.rs`.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| publish the plan branch, which starts the platform-probe and fgosd workflows | fgos plan-branch-push | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land fgosd-machine-daemon/plan | lead |
| read the live proofs of criteria 12 and 18 after the release | fgos daemon status --json | supervisor |

The lead reads the workflow results with `gh run view`; that is a read, not a host step. `fgos can-i daemon status`
answers `ask` today because the verb does not exist; phase 9 declares it a read, and the table allows every declared read
(`gateway status` answers `allow` that way), so no grant is added. No step of this plan installs `fgosd` on
fg-server2: that happens when a later release is activated there.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| New component `fgosd` | q-7unthrvp6b |
| A new always-running program on every user's machine that starts other programs outside any cage. It runs only each listed project's active release from the machine's release store, and only host-side doors can write the list | q-nb6luxsk3o |
| A1: `fgosd` is ordered by the time of the source commit in the release manifest, because releases carry no version number | q-nb6luxsk3o |
| A2: uninstalling the last project also removes `fgosd` | q-nb6luxsk3o |
| Criteria 3 and 5 are judged by when a pulse is sent: a project whose own pulse runs past 60 s gets its next one later, as today | q-nb6luxsk3o |
| The limit of 4 pulses at once counts only pulses younger than 45 s, else four slow projects would hold up all others; a healthy project can still wait up to 45 s when many hang together, and pulses are spread out only gradually after a start | q-nb6luxsk3o |
| Stopping leaves the guard alive and waiting, and the guard reads that one file; the design said to stop the guard first and that it reads no configuration. A replace runs under a lock of its own instead of the machine's install lock, which never waits | q-nb6luxsk3o |
| The three Windows facts are first proved on GitHub's Windows machine under a normal, non-admin account; the owner's own Windows machine comes after the release, as criterion 13 | q-nb6luxsk3o |

If phase 2 finds that Windows fails one of the three facts, phases 6 to 12 stop for Windows only and the owner is asked, as the
discussion says; that answer is not assumed here.

### Split
One delivery, split by file boundary for parallel work, not into staged releases: a half-moved machine (daemon without
installer, or installer without rollback) has no value and would need throwaway guards. The reverse path is real: until a
release is activated nothing outside the tree changes, and after it `fgos daemon uninstall` plus activating the previous
release **in every listed project** restores the per-project timers, because that release's own `fgos doctor --fix` writes them.

## Owner questions

- q-7unthrvp6b: approve the component rows of the gateway cluster, `fgosd` among them. Answered A.
- q-nb6luxsk3o: approve this plan with the seven points above that differ from or add to the discussion? Answered by the
  owner: Approve, 2026-12-24T10:01:10Z.

## Reality check

Reader: two fresh agents that did not write this plan, on 2026-12-24: one did the reality check (verdict on the first draft: NOT READY), one the red team. Both read the
revision again, and the red team read the final text a third time: nothing blocks asking the owner. The findings below were accepted into this revision; the pulse timings, the systemd rule and the lock's single try were checked again by the planner.
Worst case: `fgosd` or its replacement does not run, and every project on the machine has no clock until someone runs `fgos doctor --fix`; after 30 minutes other
machines may take over this machine's claims. With pulses as slow as today (median 114 s) this project is pulsed about every two minutes, as now.
Not checked: anything on a real Windows or macOS machine; launchd's real restart delay; the log-on session of GitHub's Windows machine; why pulses are slow; the
memory and CPU budget, which has nothing to measure yet.

| finding | disposition |
|---|---|
| The 45 s limit would stop 31.5% of today's pulses, and due events are raised last | accepted: 10 minute limit; cause opened as `p-5hwg6mwj5z` |
| "Up in 30 s" and "wait 20 s" needed a finished pulse; the first install could never be up | accepted: up means lock, version and one loop turn; a helper waits for the pulse |
| Criteria 3 and 5 cannot hold when a pulse outlasts 60 s | accepted: stated in both criteria and put to the owner |
| A replace cut short leaves `wanted.json` at "stopped", which doctor respects | accepted: only the owner's verbs write that file; replace does not use it |
| Without a user service manager a replace stops `fgosd` and cannot start it; start and stop race with the guard | accepted: replace, stop and start need no OS call; a first install checks the manager before changing anything |
| SIGTERM to the guard is not restarted under `on-failure` | accepted: `Restart=always`, `KeepAlive=true`; both signals tested |
| After a rollback the newer release goes on pulsing the project | accepted: the active release is asked at each pulse |
| Pulsed jobs lose inherited variables, and Windows gets a Unix PATH | accepted: entry laid over the inherited environment, a Windows rule, a real child as proof |
| A half-finished replace is later taken as good, and a rejected binary is tried again each time | accepted: `trying`, `good`, `rejected`; test kills the door after each step |
| The install lock never waits, so a second project fails | accepted: own lock with a bounded wait |
| Equal commit times let two builds replace each other; branch builds can win | accepted: strictly newer only; the branch case is told to the owner |
| Rolling back after activation restores only one project | accepted: uninstall lists every project and keeps the environments; text says "every listed project" |
| The old timer can stay on the old release after an upgrade | accepted: the helper settles it; otherwise doctor names the command |
| Projects starve when `fgosd` restarts often | accepted: oldest first, all within 10 s |
| Ending the worker by an identity nobody recorded; process number reuse | accepted: pid, start time and boot id recorded and compared |
| One unit holds every project's processes; out-of-memory kills | accepted: `OOMPolicy=continue`, `TasksMax=infinity`; the rest is in Risks |
| Hung projects hold the four slots | accepted: a pulse over 45 s stops counting; put to the owner |
| Missing: projects on an older fgOS reported, timed states, entry removed when all jobs are off | accepted: phases 9, 3 and 7 |
| Doctor misses deleted releases and would fail skipped projects forever | accepted: phase 9 rows |
| Footprint gaps: lock schema, manifest literals, exact door counts, scheduler texts | accepted: added to phases 3, 5, 9, 10 |
| Rewording the dispatch config texts drags in pinned config fixtures | accepted: dropped from this plan |
| Phases 7 and 8 were too large | accepted: split into 7 to 10 |
| Phase 2 may read "no session" as "not permitted", and misses the orphan case | accepted: both added to phase 2 |
| Order of stopping, stand-in releases in criterion 3, survival through the real OS entry | accepted: order put to the owner; criterion 2 also runs in phase 8; stand-ins are activated releases of two versions |
| Second reading: a restarted worker forgets running pulses and starts them twice | accepted: running pulses recorded and recognised |
| Second reading: "all within 10 s" contradicts the limit of 4 | accepted: rule dropped, capacity stated |
| Second reading: the move helper has no command, takes no lock, and makes doctor fail during a normal upgrade | accepted: `fgos internal daemon-move`, the lock, "move in progress" |
| Second reading: one project's unreadable `activation.json` stops every project | accepted: read in a child process per pulse |
| Second reading: replace while stopped, or on a sick machine, rejects a good binary | accepted: `guard.json`; rejected only when the old one works again |
| Second reading: nothing starts a dead guard | accepted: `ensure` and `start` do |
| Second reading: the binary could land inside a sealed release | accepted: path never derived from the running binary |
| Second reading: guard path, "changed" and takeover undefined; a bad new guard has nobody to undo it | accepted: digest rule, the old guard proves the new worker first, detached swap |
| Second reading: `restart` or a crashed uninstall leaves the machine stopped; uninstall cannot finish on Windows | accepted: restart id, "uninstall" as its own wish, new order |
| Second reading: a failed first install restarts forever | accepted: entry and binary removed |
| Second reading: phase 4 too large, phase 10 misses two files, text slips | accepted: phase 12, footprint and wording corrected |
| Second reading: let the entry also pin the release digest, because whoever writes `activation.json` picks among staged releases | rejected: plain `fgos` follows the same file by the same rule, and a pin would stop pulses after every activation until doctor runs |
| Third reading: Windows takeover would wait on itself; a broken installed `fgosd` would block its own repair; the detached swap had no lock or command; stale status could be trusted; three lines disagreed | accepted: corrected in phases 1, 3, 4, 7, 9 and above; these last text corrections were not read again |
| Start each pulse in its own systemd scope | rejected: agent runs already get their own scope (`packages/run-supervisor/rust/src/controller/scope.rs`), and it would need the user bus at each pulse |

## Risks and rollback

| Risk | Level | Proof point |
|---|---|---|
| `fgosd` stops, so every project on the machine loses its clock at once (before, one timer failed alone). After 30 minutes other machines may take this machine's claims | high | Criteria 1, 14 and 18; the `machine-daemon` row fails in every project; claims keep main safe by their term number |
| A test, or a run with a fake `HOME`, starts or stops the account's real `fgosd` | high | The install door refuses when `HOME` is not the account's home (phase 1 `account_home`, phase 6 step 2, with a test that records no OS call) |
| Windows ends the task's children, or a window flashes each minute | high | Phase 2 before any Windows code; criterion 13 on a real desktop |
| An upgrade leaves no working `fgosd` | high | Phase 7: candidate run before the swap, put back within 30 s, tests that kill the door after each step |
| Slow pulses (`p-5hwg6mwj5z`) on many projects at once load the machine | medium | At most 4 young pulses at a time; never two for one project |
| Power fails just after a new guard took over and that guard alone is faulty: no clock until `fgos doctor --fix` | low | The new worker of the same file was proved first; doctor fails in every project |
| The memory watcher of Linux (`systemd-oomd`) ends the whole `fgosd` unit with every project's direct jobs | medium | The unit restarts by itself; agent runs live in scopes of their own |
| An older release's doctor writes its timer again on a shared machine | low | Accepted by the design: the scheduler tolerates a double pulse, and both run the same active release |

Rollback before a release: revert the land commit. After activation: `fgos daemon uninstall` on the machine, then activate the
previous release in every project it lists, from the user's normal shell; that release's doctor fix installs the timer again. No project data or event format changes.
