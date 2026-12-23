# Phase 1: Execute fast-lane row p-fkbm6ao62y

## Inputs

- `plans/261224-0020-fast-p-fkbm6ao62y/plan.md` (Outcome, Acceptance criteria, Non-goals).
- Backlog row `p-fkbm6ao62y` (`fgos backlog show p-fkbm6ao62y --json`).
- `domains/coding/AGENTS.md` and `core/skills/fgos-lead/SKILL.md` (Fast lane section).

## Files this phase may write

Widened on 2026-12-24 for criterion 1, beside `plans/261224-0020-fast-p-fkbm6ao62y/**`:

- `packages/git/rust/src/wal.rs`
- `packages/git/rust/src/publication.rs` (the comment of `TRANSFER_ID_PREFIX` only)
- `packages/git/contracts/mutation-census.v1.json` (regenerated, never edited)
- `packages/git/rust/tests/incidents.rs`
- `docs/platform/git/spec.md`
- `changelog.d/261224-0020-claim-transfer-chains-leave-the-git-journal.md`

## Facts (measured 2026-12-24)

- The first half of criterion 1 already holds: `fgos doctor --json` reports `pendingCount` 0 and 3,616 ledger entries, 278 days before the scan bound; `fgos git recover` settles pending operations and `fgos git compact` archives old ledger entries.
- What is left is the retained chains: 2,876, of which about 2,850 have `claim-*` ids.
- Cause: `drains_by_housekeeping` (`packages/git/rust/src/wal.rs`) drains a transfer whose first resource is under `refs/fgos/` only at `Phase::PinReleased`. No transfer takes a pin. The Remote port (`packages/git/rust/src/remote.rs`) ends a claim or presence fetch or push at `Phase::Outcome`; Publication compacts its own transfers in `transfer_finish` (`packages/git/rust/src/publication.rs`). So the condition is never met and each such chain stays.
- Why the condition exists: commit 4775f40977 assumed that a transfer under `refs/fgos/` is a Publication transfer that settles at a released pin. Replay of a compacted Remote transfer id from the ledger came after it, in e00a52e1b9, so draining these chains loses no answer.

## Decisions

- A `RemoteFetch` or `RemotePush` chain drains when an outcome is recorded and it is not `Transfer{unknown:true}`, on every ref, with one exception: a chain Publication owns. An unfinished chain and one with an unknown outcome stay for `fgos git recover`.
- A chain Publication owns has an id that starts with `TRANSFER_ID_PREFIX` (`remote-`, `packages/git/rust/src/publication.rs`) and a first resource under `refs/fgos/`. The drain never takes it: `transfer_finish` and `recover` append its outcome and then compact it themselves, and the drain holds no lock that would keep it out of that window. Publication's admission (`admit_pending`) compacts what an interrupted call left, under its own lock, except the newest four chains of each ref; it skips a push on a claim or presence ref, which no production caller makes through Publication. No such chain was among the retained ones measured above.
- The ledger archive ages do not change (owner decision of 2026-12-13): a drained `claim-*` chain leaves a ledger entry for 30 days.

## Validation findings and dispositions

First validation: `unit-run-1798046667324-4dd6844e`, verdict not ready.

- `recover_transfer` (`packages/git/rust/src/remote.rs:929`) reads the live chain and not the ledger, so it would miss a compacted id: **rejected for this slice**. Its one direct production caller is `close_push` (`packages/land/rust/src/land.rs:2057`), which passes the id of a Land push to `refs/heads/<target>`. That chain is not under `refs/fgos/`, the rule already drains it today, and this slice does not change it. A Remote-port transfer under `refs/fgos/` reaches recovery through `reconcile_operation_inner` (`packages/git/rust/src/recovery.rs:263`), which answers from `wal.compacted(id)` before it reads the chain; `PublicationPort::recover` serves Publication's own transfers, which the drain does not take. The other caller is a test (`packages/git/rust/tests/recovery_matrix.rs:505`).
- The proof surface has no test of `recover_transfer` on a compacted chain: **rejected**, for the same reason; the behaviour this slice changes is the drain, and the extended test in `packages/git/rust/tests/incidents.rs` owns it.
- No impact-analysis posture recorded: **accepted**, recorded here.

Impact-analysis posture: `fgos dispatch decide --for impact-analysis --json` answers `configured: true`, `mechanism: in-process`, `tool.present` in the lead's session (a confined worker may read `tool.unprobeable`). The GitNexus tool is not among the lead session's tools, so blast radius was traced with `git grep` instead: `drains_by_housekeeping` is private with one caller, `Wal::compact_finished`, which only `compact_git_journal` calls (the verb and the supervision sweep).

Second validation: `unit-run-1798047172778-277e8186`, five seats ready, the red team not ready.

- Draining every `refs/fgos/` transfer races Publication, which would report a finished fetch or push as `RecoveryRequired`: **accepted**. The first decision above was changed to leave Publication's own chains out; the implementation review rechecks it.
- The first disposition overstated the recovery routes: **accepted**, corrected above.

Implementation review of `2b7f428786` (unit `unit-run-1798047633969-1ff49a3b` plus an independent review): no blocking finding.

- The recovery check of the owning test matches the text `interrupted`, which the new id `claim-interrupted` also contains: **accepted**, assert both exact ids.
- The comment of `TRANSFER_ID_PREFIX` says every transfer id starts with it, while the drain now relies on it meaning Publication's own: **accepted**.
- "Mirrors" is too narrow in the changelog and the history entry, because claim pushes drain too: **accepted**.
- This file overstated `admit_pending`: **accepted**, corrected above.
- Recheck: the recovery assertion accepted `kept`, which only shows that recovery tried: **accepted**, it must require `recovered`.

Red that predates this change: `cargo test -p fgos --bin fgos` inside the confined session fails the same 12 tests on trunk `7976f7dd46` and on the branch `6c8ed34f2b` (795 pass on both). Eight are the ones row `p-o6jwhzcwkp` describes; the other four are three in `wiring::mailbox_identity` and one in `wiring::execution_routes`. The unit's own `cargo test --workspace` stops at this binary, which is why its runs settle as `findings`.

## Steps

1. Read `fgos backlog show p-fkbm6ao62y --json` and the affected source and test files.
2. Widen once with `fgos supervisor widen 261224-0020-fast-p-fkbm6ao62y --phase 1 --path <p>... --criterion 1` to the concrete files needed.
3. Write the slice list and propose it (`fgos workflow propose`, Per wave step 2), then open ONE case with `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, and run one implementation unit in the phase worktree for `p-fkbm6ao62y`'s Done when. Admission to the fast lane approved this frame: ask the owner nothing.
4. Review the branch diff (`git diff origin/main...HEAD`) with a `code-reviewer` subagent; run at most one fix unit if blocking findings appear.
5. Run the pre-land verification of `domains/coding/AGENTS.md` without its closing gate (do not run `fgos release check --worktree`), then land with `fgos land <branch>`.
6. Set phase 1 `done` with `fgos backlog set plan:261224-0020-fast-p-fkbm6ao62y#phase-1 --status done` and the plan `done` with `fgos backlog set plan:261224-0020-fast-p-fkbm6ao62y --status done` (the next checkpoint closes `p-fkbm6ao62y`).
7. Escalate if blocked (`fast-lane-not-small`, owner question, new contract/component, or unresolved blocking review after one fix unit): set the plan `withdrawn` with `fgos backlog set plan:261224-0020-fast-p-fkbm6ao62y --status withdrawn`, keep the worktree, and raise `fgos supervisor raise --kind coordination-help --ref plan:261224-0020-fast-p-fkbm6ao62y --reason "fast-lane-escalated p-fkbm6ao62y: <rule>; worktree <path>"`.

## Verify

The pre-land verification passes on the branch, then `fgos land <branch>` lands it.

## Rollback

Revert the land commit; if withdrawn before land, the kept worktree preserves unlanded work for the full path.
