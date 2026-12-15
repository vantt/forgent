---
contract: plan-v1
title: "Tiers 0-3 late rows: the host trusts no unchecked release path, one temp-name rule, CI fetches pkm-core before cargo on every OS, src/git refuses under a hot lock through one door, the holder-lock test passes inside a session, apps/fgos uses the tier-1 read and home doors, and the event-store gate items get their measurements"
description: "Follow-up to closed tiers 0-1 and tier 3 of ds-mqxkeqf44j: eleven rows filed on 2026-12-03 whose components sit in T0-T3, folded under option A at the supervisor's request. Runs in the next free slot after tier 3 (261203-0930)."
status: done
priority: P2
blockedBy:
  - 261203-0930-tier-3-event-store-observe-session-host-protocol
base: 6ce29596dd4bc95b1a8dedff4853e9f799c5a26e
keepOpen:
  - p-ychq22hffn
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261203-0214-tier-0-close.md
  - p-ad5kajxfdq
  - p-l4xjlagbko
  - p-3tokhhkr3t
  - p-23svpbx35t
  - p-bf524ylx3o
  - p-eizmugbkd7
  - p-rjuyelsins
  - p-uph42aohh5
  - p-4cwsrjwf5f
  - p-ban7xykmtf
  - p-ychq22hffn
created: 2026-12-03
footprint:
  - plans/261203-1922-tiers-0-3-late-rows/**
  - packages/host-runtime/rust/src/activation.rs
  - packages/host-runtime/rust/tests/activation.rs
  - packages/execution/engine/src/credentials/store.rs
  - .github/workflows/process-containment.yml
  - .github/workflows/holder-lock-cross-platform.yml
  - src/git/worktree.mjs
  - src/git/refs.mjs
  - src/git/scoped-commit.mjs
  - src/git/sync.mjs
  - src/git/restore.mjs
  - src/git/inspect.mjs
  - src/git/index.mjs
  - src/git/remote.mjs
  - src/git/recovery.mjs
  - src/git/land.mjs
  - test/git/inspect.test.mjs
  - packages/holder-lock/rust/src/status.rs
  - apps/fgos/src/wiring/mailbox_ingest.rs
  - apps/fgos/src/wiring/mailbox_remote.rs
  - apps/fgos/src/wiring/doctor/confinement.rs
  - apps/fgos/src/wiring/dispatch_subs/probes.rs
  - scripts/event-store/v-spawn-bench.mjs
  - docs/platform/event-store/spec.md
  - plans/backlog/p-ad5kajxfdq-*.md
  - plans/backlog/p-l4xjlagbko-*.md
  - plans/backlog/p-3tokhhkr3t-*.md
  - plans/backlog/p-23svpbx35t-*.md
  - plans/backlog/p-bf524ylx3o-*.md
  - plans/backlog/p-eizmugbkd7-*.md
  - plans/backlog/p-rjuyelsins-*.md
  - plans/backlog/p-uph42aohh5-*.md
  - plans/backlog/p-4cwsrjwf5f-*.md
  - plans/backlog/p-ban7xykmtf-*.md
  - plans/backlog/p-ychq22hffn-*.md
  - packages/holder-lock/rust/src/state_root.rs
  - packages/distribution/rust/src/lib.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/attempt_step.rs
  - apps/fgos/src/wiring/seat_binding.rs
  - apps/fgos/src/wiring/uninstall.rs
  - apps/fgos/src/wiring/session_rotation_hook.rs
  - apps/fgos/src/wiring/unit_run_host/execution.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - apps/fgos/src/wiring/doctor/identity.rs
  - src/git/config.mjs
  - test/git/native-load.test.mjs
  - src/holder-lock/hot-guard.mjs
  - scripts/lib/git-one-door-declarations.v1.json
lead: head:lead-forgent-261203-1922-tiers-2c99a
host: fg-server2-jdp2bv
---

# Tiers 0-3 late rows

Tiers 0 and 1 of `ds-mqxkeqf44j` are done and tier 3 (`261203-0930`) is closing. Their closing work and reviews
filed eleven rows on 2026-12-03 that no plan holds. Under option A (`plans/standing-orders.md`: a debt row goes to its
component's tier), they go back to their tiers. The supervisor asked on 2026-12-03 for one follow-up plan that takes
the next free slot after tier 3, rather than reopening closed plans. Components by the model: process and
host-runtime `T0-native`; holder-lock, identity and config `T1-identity`; event-store `T3-event`. The rows were
re-checked on main at `8ef0d8e597`:

- **p-3tokhhkr3t** has a new cause. `bbb8f9319a` added the `pkm-build-env` step to `process-containment.yml`, but
  only `if: runner.os == 'Linux'` and after the Windows clippy step (lines 50-60), so macOS and Windows still clone
  pkm-core with no token (run `47074945260`: "could not read Username" on all three legs). `holder-lock-cross-platform.yml`
  has no such step (run `47088634853`, p-23svpbx35t).
- **p-bf524ylx3o** now counts ten `src/git` modules, not eight: `refs.mjs` and `index.mjs` carry the copy too.
- p-ad5kajxfdq, p-l4xjlagbko, p-eizmugbkd7, p-rjuyelsins, p-uph42aohh5, p-4cwsrjwf5f, p-ban7xykmtf and
  p-ychq22hffn are as filed.

## Outcome

1. **The host trusts no unchecked release path.** `activated_host_bin` resolves through the checked release-path door
   the other host resolvers use; a `releasePath` outside the release root is refused (p-ad5kajxfdq).
2. **One temp-name rule.** The credentials store uses `fgos_durable_file::is_own_temporary` and its copy is deleted
   (p-l4xjlagbko).
3. **CI fetches pkm-core before cargo on every OS.** Both workflows run `pkm-build-env` with no OS condition before
   their first cargo step (p-3tokhhkr3t, p-23svpbx35t).
4. **src/git refuses under a hot lock through one door.** The ten modules refuse through `holderLock.hotExecRefusal`
   (one code, one message source) (p-bf524ylx3o).
5. **The holder-lock status test passes inside an fgOS session** (p-eizmugbkd7).
6. **apps/fgos uses the tier-1 doors.** The two mailbox modules read the shared view through
   `fgos_identity::shared::read_view`; the two home lookups use the one home rule (p-rjuyelsins, p-uph42aohh5).
7. **The event-store gate items get their measurements.** The CLI end to end at 1, 10 and 20 sessions is measured
   and cited in §23.2 (p-4cwsrjwf5f). The real-forge probe and the non-Linux platforms are run where the machine
   offers them, or named debt (p-ban7xykmtf, p-ychq22hffn).

## Acceptance criteria

1. [core] A test in `packages/host-runtime/rust/tests/activation.rs` shows a `releasePath` outside the release root
   refused and an inside one accepted; `cargo test -p fgos-host-runtime` passes.
2. [core] `rg -n 'fn is_durable_temp' packages/execution` finds nothing; `cargo test -p fgos-execution-engine`
   passes.
3. [core] In both workflow files, `pkm-build-env` (with `pkm-read-token`) has no `if:` and precedes every step that
   runs cargo; the phase report shows the check.
4. [debt-ok] The first GitHub run of each workflow on main after land reaches its test steps on macOS, Windows and
   Linux. Debt-ok because it is observable only on hosted runners after land, and a leg may then fail for a reason
   that is not the fetch; the closing report records the run ids and any new cause as a row.
5. [core] `rg -n 'hotLockDepth\(\) > 0' src/git` finds nothing; one wiring proof shows a refusal from a `src/git`
   module carries the holder-lock code and message; `node --test test/git/` passes; `test/node-files-baseline.txt`
   does not grow.
6. [core] `cargo test -p fgos-holder-lock` passes with `FGOS_STATE_ROOT` set and unset.
7. [core] `rg -n 'read_cache' apps/fgos/src/wiring` finds no call followed by a hand fold; `rg -n
   'env::var\("HOME"\)|env::var\(machine::HOME_VAR\)|USERPROFILE' apps/fgos/src` finds nothing; `cargo test -p fgos`
   passes.
8. [core] A report under this plan's `reports/` records the CLI append at 1, 10 and 20 concurrent sessions (p50, p95)
   against the §23.2 budget, and the §23.2 table cites it; a gap opens a row with `fgos backlog add`.
9. [debt-ok] `scripts/event-store/forge-probe.sh` against the project's real forge, and the windows-x64 addon and
   APFS, NTFS and WSL2 power-loss results. Debt-ok: the forge probe needs the owner's forge credentials, and the
   platform runs need macOS, Windows and WSL2 hosts this machine does not have; the owner decides which platforms are
   in scope (p-ychq22hffn Notes). The closing report hands both to the secretary.
10. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report.
    `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree <integration
    worktree>`).

## Non-goals

- New Node files, or a second bench harness (p-4cwsrjwf5f Notes).
- Narrowing the event-store spec's supported filesystems: that is the owner's decision, offered in the closing
  report, not taken here.
- Running the forge probe with any credential a worker can read.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Checked host release path | host-runtime | survivor: the release-path check the other resolvers use; retired: the unchecked read in `activated_host_bin` |
| Temp-name rule | durable-file | survivor: `is_own_temporary`; retired: `is_durable_temp` |
| CI pkm fetch | packaging-distribution | survivor: `.github/actions/pkm-build-env` (CI, no model path covers `.github/`); no new action |
| Hot-lock exec refusal in Node | holder-lock | survivor: `holderLock.hotExecRefusal`; retired: ten hand copies |
| Shared view read, home rule | identity, holder-lock | survivor: `shared::read_view`, `state_root::home_dir` |
| CLI append bench | event-store | survivor: `scripts/event-store/v-spawn-bench.mjs`, extended |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The host trusts no unchecked release path](phase-01-checked-host-release-path.md) | - | packages/host-runtime/rust/src/activation.rs, packages/host-runtime/rust/tests/activation.rs, `packages/holder-lock/rust/src/state_root.rs`, `packages/distribution/rust/src/lib.rs`, `packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/src/attempt_step.rs`, `packages/run-supervisor/rust/tests/head_request.rs`, `apps/fgos/src/wiring/doctor/identity.rs`, `scripts/lib/git-one-door-declarations.v1.json` | 1 | done |
| 2 | [One temp-name rule](phase-02-one-temp-name-rule.md) | - | packages/execution/engine/src/credentials/store.rs | 1 | done |
| 3 | [CI fetches pkm-core before cargo on every OS](phase-03-ci-fetches-pkm-core-first.md) | - | .github/workflows/process-containment.yml, .github/workflows/holder-lock-cross-platform.yml | 1 | done |
| 4 | [src/git refuses under a hot lock through one door](phase-04-git-hot-lock-refusal-one-door.md) | - | src/git/worktree.mjs, src/git/refs.mjs, src/git/scoped-commit.mjs, src/git/sync.mjs, src/git/restore.mjs, src/git/inspect.mjs, src/git/index.mjs, src/git/remote.mjs, src/git/recovery.mjs, src/git/land.mjs, test/git/inspect.test.mjs, `src/git/config.mjs`, `test/git/native-load.test.mjs`, `src/holder-lock/hot-guard.mjs` | 1 | done |
| 5 | [The holder-lock status test passes inside a session](phase-05-holder-lock-test-inside-a-session.md) | - | packages/holder-lock/rust/src/status.rs | 1 | done |
| 6 | [apps/fgos uses the tier-1 doors](phase-06-apps-fgos-tier-1-doors.md) | - | apps/fgos/src/wiring/mailbox_ingest.rs, apps/fgos/src/wiring/mailbox_remote.rs, apps/fgos/src/wiring/doctor/confinement.rs, apps/fgos/src/wiring/dispatch_subs/probes.rs, `apps/fgos/src/wiring/seat_binding.rs`, `apps/fgos/src/wiring/uninstall.rs`, `apps/fgos/src/wiring/session_rotation_hook.rs`, `apps/fgos/src/wiring/unit_run_host/execution.rs` | 1 | done |
| 7 | [The event-store gate items get their measurements](phase-07-event-store-gate-measurements.md) | - | scripts/event-store/v-spawn-bench.mjs, docs/platform/event-store/spec.md | 1 | done |
| 8 | [Integrate, gate, close the rows](phase-08-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7 | plans/261203-1922-tiers-0-3-late-rows/reports/**, plans/backlog/p-ad5kajxfdq-*.md, plans/backlog/p-l4xjlagbko-*.md, plans/backlog/p-3tokhhkr3t-*.md, plans/backlog/p-23svpbx35t-*.md, plans/backlog/p-bf524ylx3o-*.md, plans/backlog/p-eizmugbkd7-*.md, plans/backlog/p-rjuyelsins-*.md, plans/backlog/p-uph42aohh5-*.md, plans/backlog/p-4cwsrjwf5f-*.md, plans/backlog/p-ban7xykmtf-*.md, plans/backlog/p-ychq22hffn-*.md | 2 | done |

Phases 1-7 share no file and may run at once; the lead starts no more than the machine's capacity allows (one
release gate per machine). Capabilities: phases 1-7 `code:implement`, phase 8 `code:test`.

**Dependence.** `blockedBy` tier 3: phase 7 edits the event-store spec that tier-3 phase 10 rewrote, and the
supervisor wants this plan in the slot tier 3 frees. Against tier 4 (`261203-1159`), no phase shares a file:
tier-4 phase 4 edits `mailbox_identity.rs` and phase 7 `dispatch_subs/observe.rs`, not the files here. Tier 2
(`261203-0800`) has only its integrate phase left, which writes its reports and rows.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261203-1922-tiers-0-3-late-rows` and `fgos
resource-check --plan plans/261203-1922-tiers-0-3-late-rows`.

Prior art reused: the tier-0 checked release-path resolvers; `is_own_temporary`; the `pkm-build-env` action as
`release-assets-check.yml` uses it; `holderLock.hotExecRefusal` from 261202-1059 phase 4; `shared::read_view` from
261202-1059 phase 2; `state_root::home_dir` from 261202-1059 phase 3; `v-spawn-bench.mjs`. Missing and added:
nothing.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. Phase 3 hands the existing repository secret `PKM_READ_TOKEN` to one more workflow of the same repository.
A repository secret is already readable by every workflow file in the repository, and the token is read-only on
pkm, so no boundary widens; `release-assets-check.yml` and `process-containment.yml` already pass it. The forge
probe is not run by a worker; it is debt handed to the owner (criterion 9).

### Split

Seven independent phases by file boundary, landed as one plan. Each is a small internal change whose reverse path
is a revert of its merge; phase 3's effect shows only on GitHub after land and reverts the same way.

## Owner questions

None. The closing report gives the secretary two owner items: run `forge-probe.sh` with the forge credentials
(p-ban7xykmtf), and choose which non-Linux platforms §23.2 must cover or narrow the spec (p-ychq22hffn).

## Risks and rollback

- **The checked path refuses a valid activation.** The proof covers a real activated release; `fgos doctor`
  `active-release-matches-checkout` runs in the release check.
- **CI moves to a later failure.** Fixing the fetch can reveal a real test failure on macOS or Windows; criterion 4
  is debt-ok so a new cause becomes a row, not a stalled plan.
- **A `src/git` module's refusal text changes.** Callers match the code, not the text; phase 4's wiring proof and
  `test/git/` keep the code.
- **Rollback.** Each phase is one branch; revert its merge commits.

## Outstanding questions

None
