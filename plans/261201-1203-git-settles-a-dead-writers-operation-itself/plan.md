---
contract: plan-v1
title: "Git settles a dead writer's unfinished operation itself: the WAL records the writer's process, and every door that meets such a chain settles it without the supervisor or the owner"
description: "Lane 2B of the order of all work (D4 of ds-mqxkeqf44j, ring cause 3): each new WAL chain records its writer's process facts (pid, start time, boot); a chain whose writer those facts prove dead is settled by whichever door meets it (land catch-up, ref admission, event-store publication), not only by the supervisor's fgos git recover; writer liveness becomes a LandPorts field so session-write publish lands settle too; and doctor names a legacy chain no fact can prove dead with the owner's one argv."
status: running
priority: P1
blockedBy: []
base: d87dee0fe4142e4de9348d0e24f72255a77d36a2
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-ip5m4sbzyd
  - p-dgsxugpdgd
  - p-guquezcx6b
  - p-oirxsdlu3y
created: 2026-12-01
footprint:
  - plans/261201-1203-git-settles-a-dead-writers-operation-itself/**
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/tests/incidents.rs
  - packages/git/rust/tests/pending_op_liveness.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/src/refs.rs
  - packages/git/rust/tests/publication.rs
  - packages/git/rust/tests/refs_remote.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/session_write_publish.rs
  - apps/fgos/src/wiring/doctor/git.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/distribution/rust/tests/goldens/doctor-base-release.json
  - docs/platform/git/spec.md
  - changelog.d/261201-1203-git-settles-dead-writer.md
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/remote.rs
  - packages/git/rust/src/sync.rs
  - packages/git/rust/src/restore.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - packages/git/rust/src/recovery.rs
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - test/git/commit-parent-death.test.mjs
  - test/git/refs.test.mjs
lead: head:lead-forgent-261201-1203-git-se-cb6dc
host: fg-server2-jdp2bv
---

# Git settles a dead writer's unfinished operation itself

Park lifted 2026-12-01 17:25: Step 1b plans 261201-1155 and 261201-1157 are done (1157 closed in 67539ec413); `ready` again by the owner order of 2026-12-01 12:50 (answer A), relayed by lead:SUPERVISOR. Restart from [the park note](reports/lead-261201-1254-park-note.md).

Lane 2B of the order of all work (discussion `ds-mqxkeqf44j` D4 and §7 `#task-git-recovery`; ring cause 3 in
`scan-ring.md`: 20 help events, the lowest blocking tier). The discussion's goal: "a land or write whose writer died
is settled without the supervisor or owner". Verify: "a killed-writer fixture lands on retry with no privileged verb".

**Prior art and what is missing.**
- Plan `261125-1558-land-door-recovers-half-done-work` (done) added the bare-pid proof and let `fgos git recover`
  settle a dead writer's Land, ScopedCommit and catch-up chains.
- Commit `228ef6e8d1` lets a land's catch-up settle a dead writer's pending Land.
- `--confirm-writer-dead` lets the owner settle a writer nothing can prove dead.

Three gaps remain:

1. **The only proof is Identity.** `session_proven_dead` (`packages/identity/rust/src/directory.rs` about 644) needs
   Identity to still hold the session. The WAL `Intent` (`packages/git/rust/src/wal.rs` 860-870) records only a
   `writer_identity` string, so a pruned or never-registered writer can never be proven dead (`p-ip5m4sbzyd`). The
   per-operation `git-operation` lock is not a safe proof: it is advisory (an operation goes on when taking it
   fails, `wal.rs` 2274-2276), it is absent on chains begun before 2026-11-19, and it is freed when the `Wal` drops.
2. **The doors that meet a chain refuse instead of settling.** Publication `admit_pending` (`publication.rs` about
   253-290) refuses any pending non-publication chain with `operation-recovery-required` and checks no liveness. That
   is what blocks every event-store write in `p-dgsxugpdgd` (`remote-<pid>-...` is the operation id of a
   RemoteTransfer). Ref admission (`refs.rs` 158-168) answers `resource-recovery-required` for a free lock. Only the
   supervisor (`head-permissions.v1.json`, `git recover` allow) or the owner can clear either today.
3. **Session-write publish lands cannot prove anything.** `CommandRunner::writer_is_dead` defaults to `false`
   (`packages/supervision/rust/src/land.rs` 189-199), and `session_write_publish.rs` passes `ShellRunner`
   (`p-guquezcx6b`).

`p-oirxsdlu3y` is already met on main: `core/skills/fgos-lead/SKILL.md` and its render route
`land-recovery-required` to the supervisor (`3f910d1872`). This plan only records that in its closing report so the
secretary can close the row.

No `host`: no machine is named.

## Outcome

1. Every new WAL chain records its writer process: pid, process start time and boot id. These are read through the
   one process-facts door (`fgos_process::facts::self_identity`) and stored in an optional `writerProcess` field of
   the `Intent`. A record without the field (any chain begun before this lands) reads as before.
2. One proof, `writer_proven_dead(chain, identity_proof)`, in the git crate. It is true when Identity proves the
   writer dead (today's rule), or when the chain's `writerProcess` is judged `Dead` by `fgos_process::facts::judge`:
   the pid is gone, its start time differs (a reused pid), or the boot differs. A live or unknown judgement is never
   proof. `settle_pending_chain`, `free_retained_land`, `release_dead_writer_land` and the land catch-up all use it.
3. Every door that meets another writer's pending chain settles it when the proof holds, then goes on, and refuses
   with its current code only when the proof fails. These doors are publication admission (event-store writes, remote
   transfers included), ref admission, and the land catch-up. No supervisor or owner step is needed for a chain whose
   writer is proven dead.
4. Writer liveness is a `LandPorts` field (the Identity half of the proof). Every caller passes it, the defaulted
   `CommandRunner::writer_is_dead` is deleted (L10), and a session-write publish land settles a dead writer's chain
   like a normal land.
5. `fgos doctor`'s `git-operation-journal` row names a pending chain that nothing can prove dead (no `writerProcess`,
   writer unknown to Identity), with the one owner argv `fgos git recover --confirm-writer-dead <writer>`. It is a
   read-only pointer that warns and never repairs, per the install/setup/doctor gate.

## Acceptance criteria

1. [core] A chain begun by a process that then dies is settled by the next ref admission that meets it, and by
   `fgos git recover`, with no Identity entry for its writer at all. A chain of a
   live writer, and a chain whose pid was reused (same pid, other start time, so dead), are judged correctly
   (`cargo test -p fgos-git --test incidents --test pending_op_liveness`).
2. [core] An event-store style publication meeting a dead writer's pending RemoteTransfer chain settles it and
   publishes. Meeting a live writer's chain still refuses `operation-recovery-required` (`cargo test -p fgos-git
   --test publication --test refs_remote`).
3. [core] A killed-writer fixture: a land whose writer is killed mid-land is retried by another writer and lands,
   with no privileged verb (`cargo test -p fgos-supervision --test land`).
4. [core] `LandPorts` carries the writer-liveness port; `rg -n "fn writer_is_dead" packages/supervision` finds no
   `CommandRunner` method; `session_write_publish.rs` passes the Identity-backed proof, and a session-write publish
   land settles a dead writer's chain (`cargo test -p fgos --test session_write_publish`).
5. [core] A WAL record without `writerProcess` reads and recovers exactly as before (an existing fixture in
   `tests/incidents.rs` stays green unchanged).
6. [core] `fgos doctor` names an unprovable pending chain with its writer id and the `--confirm-writer-dead` argv,
   as a warning (`cargo test -p fgos --test cli_tests` doctor case; the doctor registry row and golden updated).
7. [debt-ok] On fg-server1, the owner's one-time `fgos git recover --confirm-writer-dead e0397c00-5319-463e-8e23-86031fbc824b`
   clears operation `2443e5e5` (a legacy chain with no `writerProcess`), and `fgos questions ask` works there again.
   This is recorded in the closing report as the one owner argv, batched per the standing order of 2026-11-30 11:01.
8. [debt-ok] `docs/platform/git/spec.md` states the recorded writer process, the one proof and the settle-on-meet
   rule; `changelog.d/261201-1203-git-settles-dead-writer.md` exists; the closing report says `p-oirxsdlu3y` is
   already met (`3f910d1872`).
9. [core] `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree
   <integration worktree>`).

## Non-goals

- Treating a writer that Identity no longer holds as dead without a process fact. A pruned session and an unknown one
  look the same, so that stays the owner's `--confirm-writer-dead` (existing door).
- Using the `git-operation` lock as proof of death (advisory, missing on old chains, freed on `Wal` drop).
- Granting `fgos git recover` to more personas. After this plan the doors settle what is provable, so no head needs
  the verb for that.
- Whether `git-wal-unreadable` on fg-server1 has a second cause in `wal.active` (bound, stray entry, corrupt chain).
  If criterion 7's live clear shows one, it is its own backlog row.

## Authority map

The git component owns the WAL, recovery and the admission doors (`docs/platform/git/spec.md`). The process facts
come from the `process` component's one door. Identity keeps the session half of the proof.

| New thing | Model row | Note |
|---|---|---|
| Optional `writerProcess` (pid, start time, boot) on a WAL `Intent` | git | additive optional field; `deny_unknown_fields` stays, older records read without it |
| `writer_proven_dead` (one proof: Identity or process facts) | git | survivor: the `writer_is_dead` parameter of `settle_pending_chain`, `free_retained_land`, `release_dead_writer_land`, now built from one function; facts judged by `fgos_process::facts::judge` (no copy of `/proc` reading) |
| Settle-on-meet in publication and ref admission | git | survivor: `settle_pending_chain`; retired: the bare `operation-recovery-required` / `resource-recovery-required` refusal for a provably dead writer |
| Writer-liveness port on `LandPorts` | supervision | survivor: a `LandPorts` field; retired: `CommandRunner::writer_is_dead` (L10, every caller moved) |
| Doctor pointer for an unprovable chain | git | extends the existing `git-operation-journal` row; no new row kind |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The WAL records the writer process; one proof](phase-01-writer-process-and-one-proof.md) | - | packages/git/rust/src/wal.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, packages/git/rust/tests/pending_op_liveness.rs, `packages/git/rust/src/land.rs` | 1 | done |
| 2 | [Writer liveness is a LandPorts field](phase-02-landports-writer-liveness.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs | 1 | done |
| 3 | [Admission doors settle a proven-dead writer's chain](phase-03-admission-settles-on-meet.md) | 1 | packages/git/rust/src/publication.rs, packages/git/rust/src/refs.rs, packages/git/rust/tests/publication.rs, packages/git/rust/tests/refs_remote.rs, `packages/git/rust/src/remote.rs`, `packages/git/rust/src/sync.rs`, `packages/git/rust/src/restore.rs`, `packages/git/rust/src/scoped_commit.rs`, `packages/git/rust/src/land.rs`, `packages/git/rust/tests/pending_op_liveness.rs`, `packages/git/rust/tests/scoped_commit_sync.rs`, `packages/git/rust/src/recovery.rs` | 2 | ready |
| 4 | [Doctor pointer, spec, changelog](phase-04-doctor-spec-changelog.md) | 1, 3 | apps/fgos/src/wiring/doctor/git.rs, apps/fgos/tests/cli_tests.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/distribution/rust/tests/goldens/doctor-base-release.json, docs/platform/git/spec.md, changelog.d/261201-1203-git-settles-dead-writer.md, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `test/git/commit-parent-death.test.mjs`, `test/git/refs.test.mjs` | 3 | ready |
| 5 | [Integrate and gate](phase-05-integrate-and-gate.md) | 1, 2, 3, 4 | plans/261201-1203-git-settles-a-dead-writers-operation-itself/reports/** | 4 | ready |

Phases 1 and 2 share no file and run at once. Phase 2 moves the Identity half of the proof into a port, and phase 1
adds the process half inside git; they meet in the land use case through the existing `writer_is_dead` closure shape,
so neither waits for the other. Phase 3 needs phase 1's proof. Capabilities: phases 1-4 `code:implement`, phase 5
`code:test`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant changes: doors that already run settle what they can prove, and the owner-only
`--confirm-writer-dead` stays as it is. The WAL field is additive and old records read unchanged. No component,
decision kind or irreversible step.

### Split

Parallel phases by file boundary in one release (1 with 2, then 3, then doctrine). Each phase is reversible by
reverting its merge. The one state that outlives a revert is a WAL record carrying `writerProcess`; phase 1 picks a
format the reverted reader still reads (see Risks).

## Owner questions

None. The legacy chain on fg-server1 needs the owner's existing argv once (criterion 7); that is the standing
order's one batched ask per plan, made by the lead at close, not a question for the plan.

## Risks and rollback

- **A false "dead".** A wrong death proof would settle a live writer's chain. The proof takes only `Dead` from the
  process facts judge, which compares pid, start time and boot. `Unknown` (unreadable `/proc`, another machine) is
  never proof. Criterion 1 tests a live writer and a reused pid.
- **Chains from another machine.** A chain written on another host carries that host's boot id; the judge answers
  `Unknown` for a foreign boot, never `Dead`, so remote chains stay with their own machine. Phase 1 proves this with
  a fixture.
- **Older readers meet the new field.** `Intent` has `deny_unknown_fields`, so a release older than this one would
  refuse a record carrying `writerProcess`. Phase 1 decides between `serde(default)` plus a reader version, or
  keeping the facts in a sibling record keyed by operation id, after checking which releases still run on the
  machine. It records the choice and the reason in its report. The plan does not land a format an active release
  cannot read.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.
