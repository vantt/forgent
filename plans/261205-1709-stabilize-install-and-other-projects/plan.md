---
contract: plan-v1
title: "Stabilize installing fgOS on other projects: scratch clones arm no timers, timer units render the same anywhere, init refuses a broad root and a fresh clone activates, doctor --fix shows before it writes, duplicate hooks are found, upgrade config faults are named"
description: "Plan A3 of the owner's order of 2026-12-05 16:39: section 6 of the open-backlog sweep (installing and running fgOS on other projects, mission #1). Every row was checked open on main at bb2258bd29; work on other machines stays with the owner."
status: running
priority: P1
blockedBy:
  - 261205-1653-stabilize-speed-resources-and-flaky-tests
base: 31c7af96bd5c70cbabd3ecf279712d812987939c
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/reports/supervisor-261205-1545-open-backlog-sweep.md
  - p-g3btj3bpqc
  - p-vhofak3qik
  - p-zoy4wbg5xx
  - p-7lbid77g4g
  - p-68be2ae3
  - p-bssnrehp7e
  - p-7eb9e65b
  - p-lndtbwbjjl
  - p-4vd4wcbl5d
created: 2026-12-05
footprint:
  - plans/261205-1709-stabilize-install-and-other-projects/**
  - packages/distribution/rust/src/timer.rs
  - apps/fgos/src/wiring/doctor/mailbox.rs
  - test/rust-host/fgctl-init-fixture.mjs
  - apps/fgos/src/wiring/init.rs
  - apps/fgos/src/wiring/uninstall.rs
  - apps/fgos/src/wiring/mod.rs
  - packages/distribution/rust/src/init.rs
  - packages/distribution/rust/src/verify.rs
  - test/rust-host/fgctl-init.test.mjs
  - apps/fgos/src/wiring/doctor/mod.rs
  - apps/fgos/src/wiring/doctor/bridge.rs
  - packages/distribution/rust/src/agent_hooks.rs
  - apps/fgos/src/wiring/doctor/packaging.rs
  - packages/distribution/contracts/doctor-registry.v1.json
  - .claude/settings.json
  - docs/platform/coexistence/spec.md
  - docs/platform/packaging-distribution/spec.md
  - packages/execution/engine/src/assignment_runner/lease.rs
  - packages/execution/engine/tests/assignment_runner.rs
  - packages/execution/rust/src/checks.rs
  - docs/platform/config/spec.md
  - changelog.d/**
  - plans/backlog/p-g3btj3bpqc-*.md
  - plans/backlog/p-vhofak3qik-*.md
  - plans/backlog/p-zoy4wbg5xx-*.md
  - plans/backlog/p-7lbid77g4g-*.md
  - plans/backlog/p-68be2ae3-*.md
  - plans/backlog/p-bssnrehp7e-*.md
  - plans/backlog/p-7eb9e65b-*.md
  - plans/backlog/p-lndtbwbjjl-*.md
  - plans/backlog/p-4vd4wcbl5d-*.md
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/config/rust/src/repair.rs
  - apps/fgos/src/wiring/doctor/git.rs
  - apps/fgos/src/wiring/doctor/config.rs
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - apps/fgos/src/wiring/broad_root.rs
  - test/setup/registrations.test.mjs
  - packages/component-authority/model/doors/agent-hook-table.yaml
  - packages/component-authority/model/doors/init-steps.yaml
  - packages/component-authority/model/doors/managed-timer.yaml
  - packages/git/contracts/mutation-census.v1.json
lead: head:lead-forgent-261205-1709-stabil-d28ef
host: fg-server2-jdp2bv
---

# Stabilize installing fgOS on other projects

The owner's order of 2026-12-05 16:39, relayed by the secretary (queue event 8c8478e1178ea196): **A3** is section 6 of
`plans/reports/supervisor-261205-1545-open-backlog-sweep.md`, installing and running fgOS on other projects, the work
that serves mission #1 most directly. It is blocked by A2 (`261205-1653-stabilize-speed-resources-and-flaky-tests`),
which is blocked by A1. The owner's addendum (queue event 2a2c2ec23ec948df) applies: a fix touching Node code that fits
a move to Rust is planned as that move.

Every row was read on main at bb2258bd29 (read-only scouting 2026-12-05 17:00):

| Rows | Where they go | Why |
|---|---|---|
| p-g3btj3bpqc, p-vhofak3qik, p-zoy4wbg5xx, p-7lbid77g4g, p-68be2ae3, p-bssnrehp7e, p-7eb9e65b, p-lndtbwbjjl | phases 1-5 | open, with a fix in this repository |
| p-4vd4wcbl5d | phase 6 records it | done on main for Linux and macOS (`f8eade7843`, the sh launcher follows a linked worktree back to the main checkout; `c84f654b71`, the cmd launcher refuses one by name), proved by the two launcher tests in `packages/distribution/rust/src/launcher.rs`; its Windows half waits on the cross-platform discussion (sweep section 8), so the row stays open with that note |
| p-gd4clo7tkn | not in this plan | the cleanups run in `~/.fgos` on fg-server and design-lap, other machines; no repository change |

**Decided here, inside the approved frame, and reported:**

- p-g3btj3bpqc (a scratch clone arms live timers): no new mechanism. A clone's project config already overrides the
  machine config, so the fixtures that onboard a scratch clone write `watcher.enabled: false` and
  `mailbox.crossMachine.enabled: false` into that clone; the doctor gets a row naming owned timer units whose project
  directory is gone, and its fix removes them through `remove_managed_timer`.
- p-zoy4wbg5xx (`fgos init` at `$HOME` or `/`): refused as a precondition, by the same rule `fgos uninstall` already
  applies (`refuse_broad_root`), moved to one place both call.
- p-7lbid77g4g: the test activates a clone from a staged release (`fgctl init --from`), so it does not depend on the
  pin's `releaseVersion`; how the pin should name a downloadable release stays with the owner (named debt).
- p-68be2ae3: `doctor --fix --dry-run` and a timestamped backup before any file a fix rewrites, plus a parse error's
  line and column, in the Rust doctor and its bridge. The bridge does not call a Node fix on a dry run. The about twelve
  Node doctor rows (`src/setup/registrations.mjs`) are not edited; moving them to Rust is a migration, named for the
  owner (RUL104).
- p-bssnrehp7e and p-7eb9e65b: the ownership rule is written in the coexistence spec: fgOS edits only hook entries it
  wrote (its guard marker), and never another tool's (the 2026-10-06 rule stands). A doctor row reports hook entries
  with the same command twice; its fix removes only fgOS's own extra copies and reports the others.
- p-lndtbwbjjl: faults (b), (c) and (d) are fixed or written down here; (a) and (e) need a design-lap session and stay
  in the row.

**Node to Rust.** Every code phase changes Rust, a test fixture, a spec or `.claude/settings.json`. The one Node source
near a fault, `src/runner/dispatch/provider-credential-renewal.mjs` (raises `unexpected-shape`, p-lndtbwbjjl (d)), is
not edited: the noise is silenced where Rust decides to print it (`lease.rs`).

## Outcome

1. **A scratch clone arms no live timer, and a timer whose project is gone is found and removed** (p-g3btj3bpqc);
   **timer units render the same whatever host renders them** (p-vhofak3qik).
2. **`fgos init` refuses a broad root, and a fresh clone of an fgOS project activates with `fgctl init` and `fgos
   setup`** (p-zoy4wbg5xx, p-7lbid77g4g).
3. **`doctor --fix` can show what it would do, keeps a backup of what it rewrites, and names where a file fails to
   parse** (p-68be2ae3).
4. **Duplicate hook entries are found; fgOS removes only its own** (p-bssnrehp7e, p-7eb9e65b).
5. **An upgraded project's runner config faults are named or quiet** (p-lndtbwbjjl (b), (c), (d)).

## Acceptance criteria

1. [core] Tests in `packages/distribution/rust/src/timer.rs` render systemd and launchd units from string paths and run
   without `cfg(unix)` for the five portable cases; a test in `apps/fgos/src/wiring/doctor/mailbox.rs` shows an owned
   unit whose project directory is gone reported, and its fix removing it; `test/rust-host/fgctl-init-fixture.mjs`
   writes the two keys off. `cargo test -p fgos-distribution timer` and `cargo test -p fgos doctor` pass. [debt-ok]
   part: the stale fixture timer on fg-server (`fgos-watcher-e2b8b5cc.timer`) removed by that fix, recorded in the
   closing report.
2. [core] An `apps/fgos/src/wiring/init.rs` test shows `fgos init` at `$HOME` and at `/` refused as uninstall refuses
   them; `test/rust-host/fgctl-init.test.mjs` runs clone, `fgctl init --from <staged>`, `fgos setup` and ends active.
   [debt-ok] part: the same on another machine, and the pin's `releaseVersion`, recorded for the owner.
3. [core] Tests in `apps/fgos/src/wiring/doctor/mod.rs` show `--fix --dry-run` changing no file and listing each fix;
   a real fix leaving a timestamped backup of each file it rewrites; a parse failure naming file, line and column.
4. [core] A test in `apps/fgos/src/wiring/doctor/packaging.rs` shows a duplicated fgOS hook entry removed by the fix and
   a duplicated entry of another tool reported and left; `docs/platform/coexistence/spec.md` states the ownership rule;
   tracked `.claude/settings.json` has no fgOS-owned duplicate.
5. [core] `packages/execution/engine/tests/assignment_runner.rs` shows `unexpected-shape` reported once, not on every
   run; `packages/execution/rust/src/checks.rs` names the legacy executor in its message; `docs/platform/config/spec.md`
   states how invocation lists merge. [debt-ok] part: faults (a) and (e) on design-lap.
6. [core] Each `source` row shows its new status on main; `npm test` and `cargo test --workspace` green on the merged
   tree (`fgos release check --worktree <integration worktree>`).

## Non-goals

- p-gd4clo7tkn and any change in `~/.fgos` or on another machine.
- The Windows half of p-4vd4wcbl5d (cross-platform discussion).
- Moving the Node doctor rows to Rust; the ownership contract with `ak` beyond fgOS's own rule; editing another tool's
  hook entries.
- Any `protectedConfigPaths` change or grant.
- New Node files.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Orphan timer row and fix | packaging-distribution | survivor: `remove_managed_timer`, the doctor's timer rows; added: one doctor row |
| Host-independent unit rendering | packaging-distribution | survivor: `render_systemd`, `render_launchd`; nothing new |
| Broad-root refusal for init | host-surface | survivor: `refuse_broad_root` of uninstall; retired: its private copy, now shared |
| Doctor dry run, backup, parse location | packaging-doctor-judgments | survivor: `doctor --fix --only`; added: `--dry-run` |
| Duplicate hook row | packaging-doctor-judgments | survivor: `agent_hooks.rs` registration; added: one doctor row |
| Quiet credential-shape notice, legacy executor message | execution-core | survivor: `lease.rs` quiet set, `executor_family_unique`; nothing new |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Scratch clones arm no timers; timer units render the same anywhere](phase-01-timers-scratch-and-portable.md) | - | packages/distribution/rust/src/timer.rs, apps/fgos/src/wiring/doctor/mailbox.rs, test/rust-host/fgctl-init-fixture.mjs, packages/distribution/contracts/doctor-registry.v1.json, `docs/platform/packaging-distribution/spec.md`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md` | 1 | ready |
| 2 | [Init refuses a broad root; a fresh clone activates](phase-02-init-broad-root-and-fresh-clone.md) | 1 | apps/fgos/src/wiring/init.rs, apps/fgos/src/wiring/uninstall.rs, apps/fgos/src/wiring/mod.rs, packages/distribution/rust/src/init.rs, packages/distribution/rust/src/verify.rs, test/rust-host/fgctl-init.test.mjs, test/rust-host/fgctl-init-fixture.mjs, `apps/fgos/src/wiring/broad_root.rs` | 2 | ready |
| 3 | [doctor --fix shows before it writes and keeps a backup](phase-03-doctor-fix-dry-run-and-backup.md) | 1 | apps/fgos/src/wiring/doctor/mod.rs, apps/fgos/src/wiring/doctor/bridge.rs, packages/distribution/rust/src/agent_hooks.rs, docs/platform/packaging-distribution/spec.md, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`, `packages/config/rust/src/repair.rs`, `apps/fgos/src/wiring/doctor/git.rs`, `apps/fgos/src/wiring/doctor/config.rs`, `apps/fgos/src/wiring/doctor/packaging.rs` | 2 | ready |
| 4 | [Duplicate hooks are found; fgOS removes only its own](phase-04-duplicate-hooks-and-ownership.md) | 1, 3 | apps/fgos/src/wiring/doctor/packaging.rs, packages/distribution/rust/src/agent_hooks.rs, packages/distribution/contracts/doctor-registry.v1.json, .claude/settings.json, docs/platform/coexistence/spec.md, `docs/platform/packaging-distribution/spec.md`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `apps/fgos/src/wiring/doctor/mod.rs` | 3 | ready |
| 5 | [An upgraded project's runner config faults are named or quiet](phase-05-upgrade-config-faults.md) | - | packages/execution/engine/src/assignment_runner/lease.rs, packages/execution/engine/tests/assignment_runner.rs, packages/execution/rust/src/checks.rs, docs/platform/config/spec.md | 1 | ready |
| 6 | [Integrate, gate, close the rows](phase-06-integrate-and-close.md) | 1, 2, 3, 4, 5 | plans/261205-1709-stabilize-install-and-other-projects/reports/**, changelog.d/**, plans/backlog/**, `test/setup/registrations.test.mjs`, `packages/component-authority/model/doors/agent-hook-table.yaml`, `packages/component-authority/model/doors/init-steps.yaml`, `packages/component-authority/model/doors/managed-timer.yaml`, `packages/git/contracts/mutation-census.v1.json` | 4 | parked |

Phases 1 and 5 share no file and run at once; phase 2 follows phase 1 (`fgctl-init-fixture.mjs`); phase 3 follows phase 1
(both widened to the packaging spec); phase 4 follows phase 1 (`doctor-registry.v1.json`) and phase 3 (`agent_hooks.rs`). Phase 6's `plans/backlog/**` covers only the row
files in the frontmatter. Capabilities: phases 1-5 `code:implement`, phase 6 `code:test`.

Prior art reused: `remove_managed_timer`; project config overriding machine config; `refuse_broad_root`; `fgctl init
--from`; `doctor --fix --only` (`4259868c5b`); `instruction-audit.mjs`'s duplicate detection idea (read only); the
`lease.rs` quiet set. Missing and added: two doctor rows and `--dry-run`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule. Phase 2's clone and staged release live under `.fgos/runtime/tmp/` and are removed after the test. The
stale fixture timer on fg-server is removed by the supervisor with the new doctor fix after this plan lands (debt-ok
part of criterion 1), never by hand.

### Beyond the rule

None. Nothing here touches another machine, `~/.fgos`, a protected key or a grant.

### Split

Split by file into five phases with one integration phase; no staged releases, because each fix reverts with one revert
of its landed commit.

## Owner questions

None. Left to the owner without blocking: the pin's `releaseVersion` for clones (p-7lbid77g4g), the Windows half of
p-4vd4wcbl5d, and p-gd4clo7tkn's sessions on the other machines; the closing report names each.

## Risks and rollback

- **Phase 4 edits `.claude/settings.json`.** Only fgOS-owned exact duplicates are removed, by the same fix the doctor
  gives every project; another tool's entries are reported, never edited.
- **Phase 2 makes `fgos init` refuse a root it accepted.** Only `$HOME` and `/`, the two uninstall already refuses.
- **Phase 3 writes backup files.** They sit next to the file under a timestamped name and the doctor says where.
- Rollback: revert the plan's landed commits.

## Outstanding questions

None
