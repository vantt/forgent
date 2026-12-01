---
contract: plan-v1
title: "Running heads move onto a newly activated release, and one Claude login renewal never logs out the other heads"
description: "Step 1b of the order of all work (D4 of ds-mqxkeqf44j, owner order 2026-11-30 evening), items 1 and 2: each head records the release it started on and the supervisor's keeper rotates a head on an old release onto the active one at a turn boundary; the host is the only refresher of a shared Claude login and pushes the renewed login into every live confined home of that account, so no head spends the shared refresh token."
status: running
priority: P1
blockedBy: []
base: ea163d59327bec8152edaaf9eceaae48c9fc7348
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-yrnslgicc3
  - p-5i2avek4we
created: 2026-12-01
footprint:
  - plans/261201-0831-heads-follow-new-release-and-own-login/**
  - src/session-host/head-start.mjs
  - test/session-host/head-start.test.mjs
  - src/session-rotation/rotate.mjs
  - src/session-rotation/handoff-store.mjs
  - src/util/spawn-detached-fgos.mjs
  - test/session-rotation/rotate.test.mjs
  - test/session-rotation/handoff-store.test.mjs
  - packages/execution/engine/src/credentials/**
  - packages/execution/engine/src/confinement/cleanup/record.rs
  - packages/execution/engine/tests/credentials.rs
  - packages/execution/engine/tests/confinement_cleanup.rs
  - packages/supervision/rust/src/keeper.rs
  - packages/supervision/rust/tests/keeper.rs
  - apps/fgos/src/wiring/supervision.rs
  - src/session-host/head-list.mjs
  - test/session-host/head-list.test.mjs
  - docs/platform/agent-confinement/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261201-0831-heads-follow-release-and-own-login.md
  - packages/session-host/contracts/rotation-files.v1.json
  - test/session-host/head-request.test.mjs
  - bin/fgos.mjs
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/src/wiring/unit_run_host/execution.rs
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-routes.json
lead: head:lead-forgent-261201-0831-heads-a33ea
host: fg-server2-jdp2bv
---

# Running heads move onto a newly activated release, and one Claude login renewal never logs out the other heads

Step 1b of the order of all work, items 1 (rotate heads onto a new release) and 2 (one login per head). Source:
discussion `ds-mqxkeqf44j` D4 and §7 `#task-blockers` (ring cause 2, "no row yet", now `p-yrnslgicc3`), the owner
order of 2026-11-30 evening in `plans/standing-orders.md`, and `p-5i2avek4we`, whose 2026-11-29 repeat (every
confined head on one account lost its login at once, store never written back) supports its hypothesis. The two
items share one plan because both end in the same act, a head rotated by the supervisor's keeper, and both write
`keeper.rs` and `supervision.rs`. Item 3 (machine capacity) belongs to the open discussion `ds-sk6z2kthec`; item 4
and the two tagged rows are plan `261201-0831-head-requests-keep-flags-and-reads-ask-nobody`.

No `host`: neither the discussion nor the owner names a machine.

## Outcome

1. Each head records, at start, the activation it runs (`activationId` of `.fgos/installation/activation.json`).
   When the active activation differs, the supervisor's keeper rotates that head at its next turn boundary (idle,
   never mid-turn) with the existing soft rotation and a new reason `release`, and the successor starts from the
   active release's entry, not the old payload's `bin/fgos.mjs` (`p-yrnslgicc3`). No owner step.
2. The host is the one refresher of a Claude login shared by confined heads. Ahead of expiry, under the account's
   existing lock, it renews the store once (`refresh_ahead`) and writes the renewed `.credentials.json` into every
   live confined home leased on that account (write then rename, 0600). Because the copies are renewed before the
   CLI's own refresh point, no head spends the shared refresh token, so one renewal never logs out another head
   (`p-5i2avek4we` Done-when 3, "the sharing is made safe").
3. If the proof in phase 2 shows the Claude CLI does not re-read a replaced `.credentials.json` during a session, the
   keeper rotates the heads of that account after the push (reason `login`), and the successor starts with the fresh
   copy; the rotate always takes the freshest login (`p-5i2avek4we` Done-when 2).
4. `fgos session list` shows each head's leased account, so the owner knows which account to log in again
   (`p-5i2avek4we` Done-when 2).

## Acceptance criteria

1. [core] A head started under activation A records A; with activation B active, the keeper orders one soft
   rotation with reason `release` for it at its next idle point and none while it is mid-turn
   (`cargo test -p fgos-supervision --test keeper`, `node --test test/session-host/head-start.test.mjs`).
2. [core] A `release` rotation's successor is launched through the active release's entry, proved by a fixture with
   two release directories (`node --test test/session-rotation/rotate.test.mjs`).
3. [core] With two live confined homes on one Claude account and a store due for renewal, one refresh-ahead renews
   the store once and both homes hold the renewed login afterwards; a home of another account is untouched; a home
   that disappeared mid-push is skipped without error (`cargo test -p fgos-execution-engine --test credentials`).
4. [core] The keeper calls the refresh-and-push for every account that has a live confined head, on its normal tick
   (`cargo test -p fgos-supervision --test keeper`).
5. [core] `plans/261201-0831-heads-follow-new-release-and-own-login/reports/phase-02-claude-reread.md` records, from
   a measured run (`strace -f -e trace=openat` on a scratch Claude session in a private home, no real token printed),
   whether the CLI re-opens `.credentials.json` per request; the keeper's `login` rotation is wired if and only if it
   does not.
6. [debt-ok] `fgos session list` prints each head's leased account (`node --test test/session-host/head-list.test.mjs`).
7. [debt-ok] The renewal log of 2026-11-24 22:02 names the pane that renewed `tetcu`, or the report says it cannot be
   found (`p-5i2avek4we` Done-when 1).
8. [debt-ok] Live check: after the next real `fgos release run`, `fgos session list` shows every running head on
   the new activation within one keeper tick plus one turn (recorded in the closing report).
9. [debt-ok] `docs/platform/agent-confinement/spec.md` §13.1 point 4 and §13.2, `docs/platform/session-host/spec.md`
   (rotation reasons) and `docs/platform/supervision/spec.md` (keeper) state the behaviour;
   `changelog.d/261201-0831-heads-follow-release-and-own-login.md` exists.
10. [core] `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
    <integration worktree>`).

## Non-goals

- A separate Claude account per head. That needs owner accounts; "making the sharing safe" meets the row.
- Auto-applying a login renewed inside a private home to the store. HARDEN 62 A8 (agent-confinement spec §13.2)
  keeps that owner-restored, and this plan pushes only store to home, never home to store.
- Rotating unit workers (seats). A seat is short-lived and already refused before it outlives its token
  (`login-expires-before-seat-timeout`).
- Machine capacity (`ds-sk6z2kthec`), and any change to how a release is built or activated.

## Authority map

`fgos authority locate` answered `docs.packaging-distribution/release-manifest` (contract) for the release sentence,
`session-host` and `executor-model` for the login sentences, none above noise for rotation. Rotation of heads is the
supervisor's (`supervision` owns "project supervisor orchestration"); the login copy into a private home is
`agent-confinement` ("private home hiding") with the renewal itself in the execution engine's credentials module.

| New thing | Model row | Note |
|---|---|---|
| `activationId` recorded in a head's start record | session-host | read from `activation.json` through `packages/host-runtime/rust/src/activation.rs`'s format; no new record file |
| Rotation reason `release` (and `login` if phase 2 needs it) | session-host | survivor: `ROTATION_REASONS` in `src/session-rotation/rotate.mjs`; retired: none |
| Successor launched from the active release's entry | session-host | survivor: `spawnDetachedCli`'s `cliPath` parameter; retired: the implicit `OWN_CLI` default for rotation |
| Push of a renewed store login into live homes of the same account | agent-confinement | survivor: `refresh_ahead` (`credentials/renew.rs`) and `copy_credential_files` (`credentials/copy.rs`); the push reuses the copy door |
| Account recorded in the attempt-home record | agent-confinement | additive field in `confinement/cleanup/record.rs`, host-only file |
| Keeper step: stale-release rotation and login refresh | supervision | survivor: the keeper tick in `packages/supervision/rust/src/keeper.rs`; no new daemon or timer |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Heads record their release; release rotation starts from the active release](phase-01-heads-record-release-and-rotate.md) | - | src/session-host/head-start.mjs, test/session-host/head-start.test.mjs, src/session-rotation/rotate.mjs, src/session-rotation/handoff-store.mjs, src/util/spawn-detached-fgos.mjs, test/session-rotation/rotate.test.mjs, test/session-rotation/handoff-store.test.mjs, `packages/session-host/contracts/rotation-files.v1.json`, `test/session-host/head-request.test.mjs` | 1 | done |
| 2 | [One refresher per Claude login, pushed into live homes](phase-02-one-refresher-push-into-homes.md) | - | packages/execution/engine/src/credentials/**, packages/execution/engine/src/confinement/cleanup/record.rs, packages/execution/engine/tests/credentials.rs, packages/execution/engine/tests/confinement_cleanup.rs | 1 | done |
| 3 | [Keeper rotates stale heads and keeps logins fresh](phase-03-keeper-rotates-and-refreshes.md) | 1, 2 | packages/supervision/rust/src/keeper.rs, packages/supervision/rust/tests/keeper.rs, apps/fgos/src/wiring/supervision.rs, src/session-host/head-list.mjs, test/session-host/head-list.test.mjs, `bin/fgos.mjs`, `packages/host-runtime/contracts/command-manifest.json`, `apps/fgos/src/wiring/unit_run_host/execution.rs`, `src/session-host/head-start.mjs`, `src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-routes.json`, `test/session-host/head-start.test.mjs` | 2 | ready |
| 4 | [Specs and changelog](phase-04-specs-changelog.md) | 3 | docs/platform/agent-confinement/spec.md, docs/platform/session-host/spec.md, docs/platform/supervision/spec.md, changelog.d/261201-0831-heads-follow-release-and-own-login.md | 3 | ready |
| 5 | [Integrate and gate](phase-05-integrate-and-gate.md) | 1, 2, 3, 4 | plans/261201-0831-heads-follow-new-release-and-own-login/reports/** | 4 | ready |

Phases 1 and 2 share no file and run at once. `fgos resource-check --plan plans/261201-0831-heads-follow-new-release-and-own-login` (2026-12-01): accept, 5 units, 0 findings; `node scripts/plan-contract-check.mjs` passes. Phase 3 wires both into the keeper (one writer of `keeper.rs` and
`supervision.rs`). Capabilities: phases 1-4 `code:implement`, phase 5 `code:test`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. The host already copies the leased login into a confined home at start; pushing a newer copy of the same
store into the same home widens no trust boundary, and nothing moves from a home to the store. Rotation uses the
existing soft rotation. No new component, decision kind, grant or irreversible step.

### Split

Parallel phases by file boundary in one release (1 and 2 at once, the keeper after both): each phase is reversible by
reverting its merge, and nothing touches state outside its worktree before it lands. The live release check
(criterion 8) runs after land, on the next real release.

## Owner questions

None. Choosing "make the shared login safe" over "one account per head" follows the row's own Done-when 3 and needs
no new account; reported, not asked.

## Risks and rollback

- **The CLI keeps the token in memory.** If Claude re-reads the file only at start, the push alone does not help a
  running head; phase 2 measures it (criterion 5) and phase 3 then rotates the account's heads after a push. Proof
  point for validating: the strace measurement.
- **The CLI refreshes before the host does.** The host must renew earlier than the CLI's own refresh point. Phase 2
  takes the host threshold from the existing refresh-ahead window (60 minutes) and records in its report the CLI's
  observed refresh point if the measurement shows one.
- **Rotation interrupts work.** A head is rotated only at a turn boundary, through the soft rotation and its handoff;
  a head mid-turn waits for the next tick. The secretary is rotated like any head; its handoff carries the open chat
  thread.
- **Successor on the old payload.** The scout found rotation spawns `OWN_CLI` of the running release
  (`src/util/spawn-detached-fgos.mjs:11,25`). Phase 1 resolves the active release's entry from the activation record;
  criterion 2 proves it.
- **Rollback.** Each phase is one branch; revert its merge commit on main. The recorded `activationId` and the
  attempt-home `account` field are additive and ignored by the old code.
