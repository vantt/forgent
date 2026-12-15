---
contract: plan-v1
title: "Tier 0 closes: one door each for process facts, spawn, Windows snapshots, random bytes, temp names and session order, and the activation path is trusted only by digest"
description: "Step 4, tier 0, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of scan-tier-0.md that no other plan owns, re-checked on main 2026-12-02. Every duplicate of a tier-0 primitive moves onto its one door and the copy is deleted in the same change (L10); the quiesce gate counts an unreadable argv as unreadable; the shim and the Node host resolver stop trusting activation.releasePath."
status: done
priority: P2
blockedBy: []
base: 0524a6500255203deb2c673e28fe1f97366cd671
keepOpen:
  - p-pjc36yau3r
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-0.md
  - plans/standing-orders.md
  - p-3edh5bpeet
  - p-5zazr53vd2
  - p-fdw5nlu3ev
  - p-yahseaukly
  - p-de33q7h2ds
  - p-mw7tpl7rky
  - p-pjc36yau3r
  - p-vhjsoaicy5
  - p-3ha3yzzsdl
  - p-o2wgf5g52o
  - p-ijbjnmrr4v
  - p-edapguuh6j
  - p-xqkchdr6iy
  - p-wo7rsefi7n
  - p-yaq4izm2x5
  - p-wn7ss4iyab
  - p-ga5w77rudy
created: 2026-12-02
footprint:
  - plans/261202-0538-tier-0-process-and-shared-leaves-one-door/**
  - packages/process/rust/src/containment/linux.rs
  - packages/process/rust/src/platform/linux.rs
  - packages/process/rust/src/facts.rs
  - packages/process/rust/tests/containment_bwrap.rs
  - packages/process/rust/tests/judge_vectors.rs
  - packages/process/rust/src/platform/windows.rs
  - packages/process/rust/src/platform/windows_job.rs
  - packages/process/rust/tests/windows_scan.rs
  - packages/process/rust/tests/windows_job_domain.rs
  - packages/holder-lock/rust/src/route/hold.rs
  - apps/fgos/tests/windows_support/mod.rs
  - tools/platform-probe/**
  - .github/workflows/process-containment.yml
  - packages/component-authority/model/doors/process-identity.yaml
  - scripts/lib/mailbox-live-confined.mjs
  - scripts/record-mailbox-hook-fixtures.mjs
  - packages/process/rust/src/control.rs
  - packages/process/rust/src/mapped.rs
  - packages/process/rust/tests/spawn_mapped.rs
  - packages/process/rust/tests/spawn_fds_leak.rs
  - apps/fgos/src/wiring/run.rs
  - apps/fgos/tests/internal_lock_routes.rs
  - packages/holder-lock/rust/src/semantics.rs
  - packages/holder-lock/rust/tests/borrow_git.rs
  - packages/run-supervisor/rust/src/steps.rs
  - packages/run-supervisor/rust/src/gate/unix.rs
  - apps/fgos/src/wiring/gateway_control.rs
  - packages/run-supervisor/rust/src/supervise/terminal.rs
  - packages/component-authority/model/doors/run-bounded-child.yaml
  - packages/process/rust/src/random.rs
  - packages/process/rust/src/lib.rs
  - packages/process/rust/src/containment/windows.rs
  - packages/identity/rust/src/text.rs
  - packages/config/rust/src/machine.rs
  - packages/terminal-control/rust/src/core.rs
  - packages/mailbox/rust/store/src/record/os_ids.rs
  - packages/component-authority/model/doors/random-bytes.yaml
  - packages/process/rust/Cargo.toml
  - packages/identity/rust/Cargo.toml
  - packages/config/rust/Cargo.toml
  - packages/terminal-control/rust/Cargo.toml
  - packages/mailbox/rust/store/Cargo.toml
  - Cargo.lock
  - packages/holder-lock/rust/src/route.rs
  - docs/platform/process/spec.md
  - changelog.d/261202-0538-quiesce-unreadable-argv.md
  - packages/durable-file/rust/src/lib.rs
  - packages/git/rust/src/wal.rs
  - changelog.d/261202-0538-wal-temp-names.md
  - src/util/session-identity.mjs
  - test/util/session-identity.test.mjs
  - packages/git/node-addon/src/session_identity.rs
  - plugins/fgOS/skills/terminal/terminal-port.sh
  - packages/component-authority/model/doors/writer-and-session-id-environment.yaml
  - docs/platform/graph/spec.md
  - src/util/host-bin-path.mjs
  - test/util/host-bin-path.test.mjs
  - packages/distribution/rust/src/shim.rs
  - changelog.d/261202-0538-activation-by-digest.md
  - plans/backlog/p-3edh5bpeet-*.md
  - plans/backlog/p-5zazr53vd2-*.md
  - plans/backlog/p-fdw5nlu3ev-*.md
  - plans/backlog/p-yahseaukly-*.md
  - plans/backlog/p-de33q7h2ds-*.md
  - plans/backlog/p-mw7tpl7rky-*.md
  - plans/backlog/p-pjc36yau3r-*.md
  - plans/backlog/p-vhjsoaicy5-*.md
  - plans/backlog/p-3ha3yzzsdl-*.md
  - plans/backlog/p-o2wgf5g52o-*.md
  - plans/backlog/p-ijbjnmrr4v-*.md
  - plans/backlog/p-edapguuh6j-*.md
  - plans/backlog/p-xqkchdr6iy-*.md
  - plans/backlog/p-wo7rsefi7n-*.md
  - plans/backlog/p-yaq4izm2x5-*.md
  - plans/backlog/p-wn7ss4iyab-*.md
  - plans/backlog/p-ga5w77rudy-*.md
  - packages/git/rust/tests/publication.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - test/setup/bin-discovery.test.mjs
  - test/util/host-bin.test.mjs
  - test/seat-binding/client.test.mjs
  - test/runner/fanout-batch-runner-commit.test.mjs
  - test/session-rotation/rotate.test.mjs
  - packages/git/contracts/mutation-census.v1.json
  - packages/component-authority/model/doors/process-facts-proc.yaml
  - packages/run-supervisor/rust/src/controller/launch.rs
  - packages/terminal-control/rust/src/driver/herdr.rs
  - packages/run-supervisor/rust/tests/gate_pid1.rs
  - packages/run-supervisor/rust/tests/supervise_guard.rs
  - packages/run-supervisor/rust/tests/portable/supervisor.rs
  - packages/run-supervisor/rust/tests/portable/mod.rs
  - packages/run-supervisor/rust/tests/support/supervisor.rs
  - packages/process/rust/src/platform/mod.rs
  - packages/process/rust/src/platform/macos.rs
  - src/util/spawn-detached-fgos.mjs
  - packages/git/node-addon/src/lib.rs
  - src/native/door.mjs
  - test/git/native-load.test.mjs
  - packages/component-authority/model/doors/installation-shim-location.yaml
  - packages/execution/engine/src/assignment_runner/launch.rs
  - packages/run-supervisor/rust/tests/controller_launch.rs
  - packages/run-supervisor/rust/tests/head_role_binding.rs
  - packages/process/contracts/containment.port.v1.json
  - scripts/lib/git-one-door-declarations.v1.json
  - test/git/scoped-commit.test.mjs
  - test/scripts/mailbox-live-confined.test.mjs
  - scripts/lib/mailbox-behaviour-run.mjs
  - scripts/lib/mailbox-behaviour-ack.mjs
  - test/live/mailbox-behaviour.live.mjs
  - test/live/mailbox-wake-probe.live.mjs
lead: head:lead-forgent-261202-0538-tier-0-40502
host: fg-server2-jdp2bv
---

# Tier 0 closes: one door per primitive, and the activation path trusted only by digest

This is step 4 of the order of all work (D4 of `ds-mqxkeqf44j`), starting at the bottom tier. The supervisor asked
for the plan when lane 2B finished (`261201-1203-git-settles-a-dead-writers-operation-itself`, done 2026-12-02 00:09).
Steps 1b, 2B and 3 all have plans already: 1b and 2B are done, 2A (`261127-1247`) and "land judges only what it
writes" (`261201-1240`) are running, and provider fallback (`261201-1536`) is draft. So tier 0 is the next step with
no plan. Admission stays the supervisor's call under the standing order of 2026-12-01 12:50, which allows at most
two plans to run in total.

**Scope, from `scan-tier-0.md` re-checked on main at `4689095544` (2026-12-02).** Every row the scan marked
real-work is still open, with the evidence it cites. Two rows grew since the scan. `p-3ha3yzzsdl` now has six
`spawn_with_fds` callers, not one: `apps/fgos/src/wiring/run.rs:168`, `holder-lock/rust/src/semantics.rs:104`,
`run-supervisor/rust/src/steps.rs:334`, `gate/unix.rs:739`, and two test files. `p-edapguuh6j` has a fifth random
reader, `packages/mailbox/rust/store/src/record/os_ids.rs:8`. The following are left out on purpose, each with its
owner:

| Item | Why not here |
|---|---|
| p-gnx7adt4xt | owned by running plan `261201-1240` (its `source`) |
| p-3kjg52xfaa, D2, D3 | owned by running plan `261127-1247` (criteria 10, 11, 13) |
| p-kvqp2ih4mf | named non-goal of done plan `261201-1157`; the work sits in supervision (tier 8) |
| p-tvwy24txpj | "the owner decides whether to build it" (its Done-when); a feature addition, so RUL104 makes it the owner's pick, outside this plan |
| p-rypvkc3kai, p-3c9e7a15, p-99951b9e | the scan re-mapped them to herdr, distribution and config (higher tiers) |
| p-hwhkre752r, p-taifrvti2x, p-bxahsop7em, p-2a3mlt6ufk | already `done` |

## Outcome

1. **Process facts, Linux.** The watched-run survivor scan asks the facts door (`scan` with `env_keys`) and no module
   outside `platform/linux.rs` reads `/proc/<pid>/environ`. One deadline per scan bounds the exec-window retries. The
   bwrap gate-pid report wakes the driver instead of a 500 µs poll. Every process start time is formatted through
   `StartTime`'s `Display` (p-3edh5bpeet, p-5zazr53vd2, p-fdw5nlu3ev, p-yahseaukly).
2. **Process identity, Windows and Node.** One Toolhelp process-snapshot function in `fgos-process` serves every
   Windows caller. `windows_job.rs` uses the crate's `ProcessHandle`/`WaitHandle` in place of its own
   `creation_time`/`open_for_wait`. Windows clippy is gated in CI on the process-containment job. The two Node
   scripts that read `/proc/<pid>/stat` use the process door's `observe` instead, and the `process-identity` door
   row has a Linux pattern that catches a new reader (p-mw7tpl7rky, p-de33q7h2ds, p-pjc36yau3r, p-vhjsoaicy5,
   Windows site of p-yahseaukly).
3. **One spawn door.** `spawn_mapped` is the only descriptor-mapping spawn. `spawn_with_fds` and its `/dev/fd` walk
   are deleted, and every caller moves in the same change. The non-glibc path closes descriptors in the child:
   macOS uses `POSIX_SPAWN_CLOEXEC_DEFAULT`, and musl/Linux uses one `close_range`, never a loop up to
   RLIMIT_NOFILE. `control::tuple_of` is the one record-to-tuple helper (p-3ha3yzzsdl, p-o2wgf5g52o, p-ijbjnmrr4v).
4. **One random-bytes door.** `fgos_process::random::fill` fills a byte array from the kernel generator on Linux,
   macOS and Windows. Identity, config, terminal-control, mailbox and process containment call it. No other crate
   calls `BCryptGenRandom` or opens `/dev/urandom`, and a door row guards it (p-edapguuh6j).
5. **Quiesce never reads "unknown" as clean.** A live same-user process whose argv is still empty after the settle
   window counts as `unreadable` in the quiesce route, not as "not fgOS". The process spec says so (p-xqkchdr6iy).
6. **One temp-name rule.** `fgos_durable_file` exports its temp-name predicate. The Git WAL uses it in place of its
   own looser prefix/suffix match, and the changed recovery verdict is named in `changelog.d` (p-wo7rsefi7n).
7. **One session-identity order.** The Node cache key comes from the identity crate through the addon.
   `terminal-port.sh` asks `fgos identity` and walks no variables. The `writer-and-session-id-environment` door
   covers the script (p-yaq4izm2x5). The graph spec's "Implementation" line matches the code (scan defect D1).
8. **Activation trusted by digest only.** The workspace shim and the Node host resolver resolve the release from
   `artifactDigest` in the machine store, using the launcher's rule (strict digest, absolute state root), never from
   `releasePath`. Both refuse a committed activation that names a path inside the project. The host `.fgos` ancestor
   walk is tested and shown to resolve through one door (p-wn7ss4iyab, p-ga5w77rudy).

## Acceptance criteria

1. [core] `rg -n '/environ' packages --glob '*.rs'` finds reads only in `packages/process/rust/src/platform/linux.rs`.
   A scan with many empty-argv processes waits at most one settle window (unit proof in `platform/linux.rs`). The
   bwrap gate-pid wait has no fixed-interval sleep, and the caller-killed containment proof still passes. No start
   time is built with `.to_string()` on raw ticks outside `StartTime`, and a vector in `judge_vectors.rs` owns the
   string form (`cargo test -p fgos-process --test containment_bwrap --test judge_vectors` and the crate's unit
   tests).
2. [core] `rg -l CreateToolhelp32Snapshot --glob '*.rs'` lists only `packages/process/rust/src/platform/windows.rs`,
   plus `tools/platform-probe` only if phase 2 records why the probe must stay dependency-free. `windows_job.rs` has
   no `fn creation_time` or `fn open_for_wait`. `cargo check -p fgos-process -p fgos-holder-lock -p fgos --all-targets
   --target x86_64-pc-windows-msvc` passes, and `process-containment.yml` runs `cargo clippy -D warnings` on its
   Windows leg.
3. [debt-ok] The `process-containment` workflow is green on `windows-latest` for the merged tree, including the new
   clippy step. This can be proven only on CI after push; a red run becomes named debt with its log link.
4. [core] Neither Node script reads `/proc/<pid>/stat`, and the `process-identity` door row has a Linux `/proc/.*/stat`
   pattern whose only allowed path is the process crate (`node --test test/architecture.test.mjs`, the door-row
   check).
5. [core] `rg -n 'spawn_with_fds' packages apps docs` finds nothing. `rg -n 'fn tuple_of' --glob '*.rs'` finds only
   `packages/process/rust/src/control.rs`. `cargo test -p fgos-process --test spawn_mapped --test spawn_fds_leak` and
   `cargo test -p fgos-holder-lock --test borrow_git` and `cargo test -p fgos --test internal_lock_routes` pass. The
   non-glibc path has no close loop (unit proof).
6. [core] `rg -l 'BCryptGenRandom|/dev/urandom' --glob '*.rs'` lists only `packages/process/rust/src/random.rs`. A
   `random-bytes` door row allows only that path. Identity's, config's and mailbox's id tests pass on the new door
   (`cargo test -p fgos-process -p fgos-identity -p fgos-config -p fgos-terminal-control -p fgos-mailbox`).
7. [core] The quiesce route counts a live same-user process with an empty argv after the settle window as
   `unreadable`, with one route proof in `packages/holder-lock/rust/src/route.rs`.
   `docs/platform/process/spec.md` says so (`cargo test -p fgos-holder-lock`).
8. [core] `fgos_durable_file` exports the temp-name predicate. `wal.rs` calls it and has no `".durable-file-"`
   literal of its own (`is_durable_temporary` at `wal.rs:3564` is gone). A unit test in `wal.rs` names one file the old
   match swept and the new one keeps, or the reverse (`cargo test -p fgos-durable-file -p fgos-git`). `changelog.d/261202-0538-wal-temp-names.md` names the verdict
   change.
9. [core] `src/util/session-identity.mjs` holds no `ENV_ORDER` list, and its key comes from the addon.
   `terminal-port.sh` reads no `FGOS_SESSION_ID` before asking `fgos identity`. The door row's allowed list names the
   script or covers it (`node --test test/util/session-identity.test.mjs`, `node --test test/architecture.test.mjs`).
10. [core] Both the shim (`packages/distribution/rust/src/shim.rs`) and `src/util/host-bin-path.mjs` resolve the
    release through `artifactDigest`, and both refuse an activation whose release resolves inside the project, each
    with one test (`cargo test -p fgos-distribution`, `node --test test/util/host-bin-path.test.mjs`). A test shows
    the `.fgos` ancestor walk resolves through the one resolver, and the closing report closes ledger row H17 with
    it.
11. [debt-ok] `docs/platform/graph/spec.md` "Implementation" names the crate, the addon binding and
    `src/state/graph-adapter.mjs` as they are on main.
12. [core] Each of the 17 source rows is set `done` with its commit, or stays open with a named reason in the closing
    report. `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
    <integration worktree>`).

## Non-goals

- The owner-decision row `p-tvwy24txpj` (a caller-owned containment mode in `spawn.rs`), which is RUL104's owner
  pick. Phase 3 deletes `spawn_with_fds` and adds no new spawn mode.
- Model data fixes (`paths` of `packages/process/rust/`, component `status`) and the `src/util/` split. These belong
  to `261127-1247`.
- Any new capability. Every phase moves callers onto an existing door, or onto one named door, and deletes the copy
  (RUL104, L10).
- Tiers 1-9. Their plans come from `scan-tier-N.md` once this tier closes by the §6 checks of the discussion.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Survivor scan through `facts::scan` with `env_keys` | process | survivor: `facts::scan`; retired: the private `/proc/<pid>/environ` read in `containment/linux.rs` (`environment_marked`) |
| One process-snapshot function for Windows | process | survivor: the walk in `platform/windows.rs`; retired: the copies in `windows_job.rs`, `holder-lock/rust/src/route/hold.rs`, `apps/fgos/tests/windows_support/mod.rs`, and `tools/platform-probe/src/windows.rs` unless phase 2 names the exception |
| Node scripts take start time from `observe` | process-identity | extends the door row with a Linux `/proc/*/stat` pattern; no new row |
| One spawn door | run-bounded-child | survivor: `mapped::spawn_mapped`; retired: `control::spawn_with_fds` and its `/dev/fd` walk |
| One record-to-tuple helper | process | survivor: `control::tuple_of`; retired: the copies in `apps/fgos/src/wiring/gateway_control.rs` and `run-supervisor/rust/src/supervise/terminal.rs` |
| `fgos_process::random::fill` | declare: door random-bytes | No row owns kernel randomness: `fgos authority locate "random token bytes from the operating system"` returns only one-point word matches (`canonical-json`, `secrets`). The process crate is the lowest crate that identity, config, terminal-control and mailbox already depend on. A door row is the mechanical guard for "no other crate". survivor: `random::fill`; retired: `identity/rust/src/text.rs` `random_bytes`, `containment/windows.rs` `random_token`'s RNG call, and the readers in `config/rust/src/machine.rs`, `terminal-control/rust/src/core.rs`, `mailbox/rust/store/src/record/os_ids.rs` |
| Quiesce counts an empty settled argv as unreadable | process | changes the gate contract of `fgos internal quiesce-scan`, documented in the process spec |
| Exported temp-name predicate | durable-file | survivor: the predicate behind `sweep_stale_temps`; retired: the prefix/suffix match in `git/rust/src/wal.rs`; door `temp-file-name-of-a-node-write-then-rename` unchanged |
| Session-identity order from the crate | writer-and-session-id-environment | survivor: identity crate order via `packages/git/node-addon/src/session_identity.rs`; retired: `ENV_ORDER` in `src/util/session-identity.mjs` and the variable walk in `terminal-port.sh` |
| Activation resolved by digest | docs.packaging-distribution/activation-binding | survivor: the launcher's digest rule; retired: trusting `releasePath` in `shim.rs` and `host-bin-path.mjs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Linux process facts through one door](phase-01-linux-process-facts.md) | - | packages/process/rust/src/containment/linux.rs, packages/process/rust/src/platform/linux.rs, packages/process/rust/src/facts.rs, packages/process/rust/tests/containment_bwrap.rs, packages/process/rust/tests/judge_vectors.rs, `packages/component-authority/model/doors/process-facts-proc.yaml` | 1 | done |
| 2 | [Windows process identity and Node stat readers](phase-02-windows-and-node-process-identity.md) | - | packages/process/rust/src/platform/windows.rs, packages/process/rust/src/platform/windows_job.rs, packages/process/rust/tests/windows_scan.rs, packages/process/rust/tests/windows_job_domain.rs, packages/holder-lock/rust/src/route/hold.rs, apps/fgos/tests/windows_support/mod.rs, tools/platform-probe/**, .github/workflows/process-containment.yml, packages/component-authority/model/doors/process-identity.yaml, scripts/lib/mailbox-live-confined.mjs, scripts/record-mailbox-hook-fixtures.mjs | 1 | done |
| 3 | [One spawn door and one tuple helper](phase-03-one-spawn-door.md) | 1, 2 | packages/process/rust/src/control.rs, packages/process/rust/src/mapped.rs, packages/process/rust/tests/spawn_mapped.rs, packages/process/rust/tests/spawn_fds_leak.rs, apps/fgos/src/wiring/run.rs, apps/fgos/tests/internal_lock_routes.rs, packages/holder-lock/rust/src/semantics.rs, packages/holder-lock/rust/tests/borrow_git.rs, packages/run-supervisor/rust/src/steps.rs, packages/run-supervisor/rust/src/gate/unix.rs, apps/fgos/src/wiring/gateway_control.rs, packages/run-supervisor/rust/src/supervise/terminal.rs, packages/component-authority/model/doors/run-bounded-child.yaml, docs/platform/process/spec.md, `packages/run-supervisor/rust/src/controller/launch.rs`, `packages/terminal-control/rust/src/driver/herdr.rs`, `packages/run-supervisor/rust/tests/gate_pid1.rs`, `packages/run-supervisor/rust/tests/supervise_guard.rs`, `packages/run-supervisor/rust/tests/portable/supervisor.rs`, `packages/run-supervisor/rust/tests/portable/mod.rs`, `packages/run-supervisor/rust/tests/support/supervisor.rs`, `packages/process/rust/src/platform/mod.rs`, `packages/process/rust/src/platform/linux.rs`, `packages/process/rust/src/platform/macos.rs`, `packages/process/rust/src/platform/windows.rs`, `packages/execution/engine/src/assignment_runner/launch.rs`, `packages/run-supervisor/rust/tests/controller_launch.rs`, `packages/run-supervisor/rust/tests/head_role_binding.rs`, `packages/process/contracts/containment.port.v1.json`, `packages/git/contracts/mutation-census.v1.json`, `scripts/lib/git-one-door-declarations.v1.json` | 2 | done |
| 4 | [One random-bytes door](phase-04-random-bytes-door.md) | - | packages/process/rust/src/random.rs, packages/process/rust/src/lib.rs, packages/process/rust/src/containment/windows.rs, packages/identity/rust/src/text.rs, packages/config/rust/src/machine.rs, packages/terminal-control/rust/src/core.rs, packages/mailbox/rust/store/src/record/os_ids.rs, packages/component-authority/model/doors/random-bytes.yaml, packages/process/rust/Cargo.toml, packages/identity/rust/Cargo.toml, packages/config/rust/Cargo.toml, packages/terminal-control/rust/Cargo.toml, packages/mailbox/rust/store/Cargo.toml, Cargo.lock | 1 | done |
| 5 | [Quiesce counts an unreadable argv as unreadable](phase-05-quiesce-unreadable-argv.md) | 3 | packages/holder-lock/rust/src/route.rs, docs/platform/process/spec.md, changelog.d/261202-0538-quiesce-unreadable-argv.md | 3 | done |
| 6 | [One temp-name rule for the WAL](phase-06-wal-temp-name-rule.md) | - | packages/durable-file/rust/src/lib.rs, packages/git/rust/src/wal.rs, changelog.d/261202-0538-wal-temp-names.md, `packages/git/rust/tests/publication.rs`, `packages/git/rust/tests/scoped_commit_sync.rs` | 1 | done |
| 7 | [One session-identity order; graph spec line](phase-07-session-identity-order.md) | - | src/util/session-identity.mjs, test/util/session-identity.test.mjs, packages/git/node-addon/src/session_identity.rs, plugins/fgOS/skills/terminal/terminal-port.sh, packages/component-authority/model/doors/writer-and-session-id-environment.yaml, docs/platform/graph/spec.md, `packages/git/node-addon/src/lib.rs`, `src/native/door.mjs`, `test/git/native-load.test.mjs` | 1 | done |
| 8 | [Activation trusted by digest; host walk proven](phase-08-activation-by-digest.md) | - | src/util/host-bin-path.mjs, test/util/host-bin-path.test.mjs, packages/distribution/rust/src/shim.rs, changelog.d/261202-0538-activation-by-digest.md, `test/setup/bin-discovery.test.mjs`, `test/util/host-bin.test.mjs`, `test/seat-binding/client.test.mjs`, `test/runner/fanout-batch-runner-commit.test.mjs`, `test/session-rotation/rotate.test.mjs`, `packages/git/contracts/mutation-census.v1.json`, `src/util/spawn-detached-fgos.mjs`, `packages/component-authority/model/doors/installation-shim-location.yaml` | 1 | done |
| 9 | [Integrate, gate, close the rows](phase-09-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8 | plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/**, plans/backlog/p-3edh5bpeet-*.md, plans/backlog/p-5zazr53vd2-*.md, plans/backlog/p-fdw5nlu3ev-*.md, plans/backlog/p-yahseaukly-*.md, plans/backlog/p-de33q7h2ds-*.md, plans/backlog/p-mw7tpl7rky-*.md, plans/backlog/p-pjc36yau3r-*.md, plans/backlog/p-vhjsoaicy5-*.md, plans/backlog/p-3ha3yzzsdl-*.md, plans/backlog/p-o2wgf5g52o-*.md, plans/backlog/p-ijbjnmrr4v-*.md, plans/backlog/p-edapguuh6j-*.md, plans/backlog/p-xqkchdr6iy-*.md, plans/backlog/p-wo7rsefi7n-*.md, plans/backlog/p-yaq4izm2x5-*.md, plans/backlog/p-wn7ss4iyab-*.md, plans/backlog/p-ga5w77rudy-*.md, `test/git/scoped-commit.test.mjs`, `test/scripts/mailbox-live-confined.test.mjs`, `scripts/lib/mailbox-behaviour-run.mjs`, `scripts/lib/mailbox-behaviour-ack.mjs`, `test/live/mailbox-behaviour.live.mjs`, `test/live/mailbox-wake-probe.live.mjs`, `plans/backlog-archive/p-3edh5bpeet-the-watched-run-survivor-scan-reads.md`, `plans/backlog-archive/p-3ha3yzzsdl-move-the-remaining-spawn-with-fds-callers-gate.md`, `plans/backlog-archive/p-5zazr53vd2-the-process-scan-s-exec-window-retry-is-per.md`, `plans/backlog-archive/p-de33q7h2ds-windows-job-control-keeps-its-own-process.md`, `plans/backlog-archive/p-edapguuh6j-the-platform-has-two-random-byte-call-sites-and.md`, `plans/backlog-archive/p-fdw5nlu3ev-the-bwrap-gate-pid-report-is-read-by-polling.md`, `plans/backlog-archive/p-ga5w77rudy-verify-the-host-fgos-ancestor-walk-after-the.md`, `plans/backlog-archive/p-ijbjnmrr4v-tuple-of-the-record-to-process-tuple-helper.md`, `plans/backlog-archive/p-mw7tpl7rky-three-copies-of-the-windows-toolhelp-process.md`, `plans/backlog-archive/p-o2wgf5g52o-the-non-glibc-spawn-path-still-closes-inherited.md`, `plans/backlog-archive/p-vhjsoaicy5-node-scripts-read-process-start-time-from-proc.md`, `plans/backlog-archive/p-wn7ss4iyab-the-workspace-shim-and-the-node-host-resolver.md`, `plans/backlog-archive/p-wo7rsefi7n-the-git-wal-has-its-own-looser-copy-of-the.md`, `plans/backlog-archive/p-xqkchdr6iy-a-live-same-user-process-whose-argv-cannot-be.md`, `plans/backlog-archive/p-yahseaukly-three-places-still-format-a-process-start-time.md`, `plans/backlog-archive/p-yaq4izm2x5-two-copies-of-the-session-identity-resolve.md` | 4 | done |

Phases 1, 2, 4, 6, 7 and 8 share no file and may run at once. Phase 3 runs in wave 2 after phases 1 and 2: moving every `spawn_with_fds` caller reaches `platform/linux.rs` and `platform/windows.rs` (footprint widened for criterion 5, 2026-12-02). Within the process crate they split by file:
phase 1 has the Linux and facts files, phase 2 the Windows platform files, phase 3 `control.rs`/`mapped.rs`, and
phase 4 `lib.rs`, `random.rs` and `containment/windows.rs`. Phase 2 converts the Windows start-time site through the
existing `StartTime` (`facts.rs:519`) without touching `facts.rs`. Phase 5 waits for phase 3 because both edit
`docs/platform/process/spec.md`. Waves state only what may run together. The lead starts no more phases at once than
the machine's capacity allows (one release gate per machine, `261201-1157`), and the disk order of 2026-12-01 12:50
applies. Capabilities: phases 1-8 `code:implement`, phase 9 `code:test`.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261202-0538-tier-0-process-and-shared-leaves-one-door`
and `fgos resource-check --plan plans/261202-0538-tier-0-process-and-shared-leaves-one-door`. Cross-plan overlap with
running `261127-1247` on `packages/component-authority/model/doors/**` is expected. Phases 2, 3, 4 and 7 add or edit
one door row each, and a conflict is met at land (plan contract §5), not hidden by `blockedBy`.

Prior art reused: `facts::scan`'s `env_keys` filter, `mapped::spawn_mapped` (the survivor of the HARDEN spawn
review), `StartTime`'s `Display`, `control::tuple_of` (moved to the crate by the git-addon cleanup), the durable-file
`sweep_stale_temps` rule, the identity crate's resolve order already exported for `fgos identity`, and the launcher's
digest rule in the distribution crate. Missing and added: one random-bytes function and its door row.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change. Phase 8 narrows a trust boundary: an activation pointing inside the
project is now refused where it was followed. It widens nothing. Phase 4's door row is a `door`, not a component or
decision kind, so no owner approval is needed. Every step is reversible by reverting its merge.

### Split

Parallel phases by file boundary, landed as one plan. Each phase moves the callers of one primitive onto one door and
deletes the copy in the same branch, so the whole tier closes in one pass instead of staged releases. Only phase 5
waits, for its shared spec file. The reverse path is a revert of each merge, and no phase writes state outside the
repo.

## Owner questions

None. The one owner-choice row in this tier, `p-tvwy24txpj`, is outside the plan (Non-goals) and keeps its own row.

## Risks and rollback

- **Windows code changed without a local Windows run.** Phases 2 and 4 change Windows-only code. `cargo check
  --target x86_64-pc-windows-msvc` (installed on this machine) proves it compiles. Runtime proof is the
  `process-containment` CI job (criterion 3, `debt-ok`); a red run is debt with its log, never a silent pass.
- **Quiesce becomes stricter.** Phase 5 makes the stop-everything check report `unreadable` where it said clean. A
  host where exec windows are common may now see the person-confirm path more often. The changelog fragment says so;
  the settle window is unchanged.
- **WAL temp sweep changes its verdict.** Phase 6 may keep or sweep a file the old match treated the other way. The
  phase names the exact difference in a test and in the changelog fragment before landing (row's Done-when).
- **Activation refusal on a live machine.** Phase 8 refuses an activation that resolves inside the project. A
  machine whose activation was written that way would stop resolving. The phase checks the activation on this
  machine before landing and names the repair argv (`fgctl repair`) in the refusal.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order. No phase writes state
  outside the repository.
