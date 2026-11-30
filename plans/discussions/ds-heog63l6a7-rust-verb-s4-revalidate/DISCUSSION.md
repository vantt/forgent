---
id: ds-heog63l6a7
title: "Revalidate the rust verb migration S4 plan"
status: paused
source: []
created: 2026-11-29
---

discussion: paused

Parked on purpose: this discussion's outcome lives in the backlog rows it opened, so no plan is started from it (owner order 11:20, no new plans).

## Hand-off {#handoff}

**To:** the supervisor (who lands plan status updates), not a planner. **No new plan.** S4 is already executed and
landed on main; the only work left is a one-line status correction of the plan file.

**Outcome.** `plans/261115-1501-rust-verb-migration-s4/plan.md` says what is true: `status: done`. It stops showing
up as a draft that waits for a planner.

**Constraints.** Change only the `status:` line of that plan (the plan-v1 vocabulary,
`core/skills/_shared/plan-contract.md:43`, has `done`). No code, no phase reruns, no reopening of S4 scope. Remaining
S4 residue stays where it already lives (backlog rows and the program plan's S5-S7 rows, below).

**Non-goals.** Re-executing or re-planning any S4 phase; moving bridged doctor rows (owned by the program plan's
S6a, S6b and S7 rows); fixing the other plans the same status sweep relabelled (separate item, §7 `#task-status-sweep`).

**Acceptance criteria.**

- `[core]` The plan's front matter reads `status: done`; `grep -m1 '^status' plans/261115-1501-rust-verb-migration-s4/plan.md` prints `status: done`.
- `[core]` Nothing else in the plan directory changes (`git diff --stat` names only `plan.md`, one line).
- `[debt-ok]` The two open close items of exit criterion 6 (literal `Ready`, exit 0 of `fgctl init` on a real HOME)
  stay recorded as accepted-partial in the close report; no new work is opened for them by this hand-off.

**Open points that block only some parts.** None.

**Source ids.** Owner order of 2026-11-29 via `plans/reports/supervisor-261129-0242-wake-drain.md` (rank 3); D1, D2 below.

## 1. Trạng thái hiện tại

Settled 2026-11-29 in one round, from repository evidence; no owner question was needed or asked (none of the open
questions in `fgos questions` concerns this discussion). The premise "draft plan cannot go ready because a planner
binds only to a discussion" does not hold: S4 ran to its close and landed on main on 2026-11-17. The plan reads
`draft` only because a vocabulary sweep (`186371db02`, 2026-11-21) mapped its old `pending` to `draft`. Hand-off: set
the status to `done` (supervisor). Nothing is open.

## 2. Mục tiêu & đề bài

The owner asked to revalidate the draft plan `plans/261115-1501-rust-verb-migration-s4` against main as it is now —
what changed or landed since it was written and what is still needed — and to shape it to a settled hand-off so the
supervisor can start a planner. Revalidation shows every phase (00-12) ran, each has a report under
`plans/261115-1501-rust-verb-migration-s4/reports/`, and the S4 series is on main; the program plan's S4 row says
"landed on main ec27d2be8, 2026-11-17" (`plans/261114-2051-rust-verb-migration-program/plan.md:80`) and S5, S6a have
since landed on top of it (rows 81-82). So the right hand-off is a status correction, not a planner run.

## 3. Vấn đề rõ / chưa rõ

| Point | State | Evidence |
|---|---|---|
| Did S4 run and land? | Clear: yes | 13 phase reports in `reports/` (p00-p12); `git merge-base --is-ancestor ec27d2be8 HEAD` and `1677ebe6a3` (last S4 fix) both on main; program plan row S4 "landed on main ec27d2be8, 2026-11-17" |
| Why does the plan say `draft`? | Clear: mislabel | `186371db02` "fix(plans): hold every plan status to the plan-v1 vocabulary" changed `status: pending` to `status: draft` in this plan (and 20 others) |
| Exit 1: routes | Clear: met on main today | `packages/host-runtime/contracts/command-routes.json`: no `setup` selector; `doctor.run`, `init.run`, `uninstall.run`, `wire-agents.run` present |
| Exit 3: one registry, bridge bound | Clear: met at close | `packages/distribution/contracts/doctor-registry.v1.json`, `doctor-bridge.v1.json` exist; close report: 109 rows, 56 in Rust, 53 bridged (S5 8, S6a 31, S6b 6, S7 8), no `bridge:S4` |
| Exit 4: parity | Clear: met at close | close report: doctor 81/81, init 30/30, uninstall 42/42, wire-agents 39/39 |
| Exit 6: `fgctl init` Ready + external-consumer proofs | Accepted partial at close (OPC); proofs now run in CI | close report "Decisions recorded (OPC)"; `scripts/ci-external-consumer.sh` runs in `.github/workflows/ci.yml:468` and `release-assets.yml:172-186` (Linux and Windows) |
| Exit 8: latency | Accepted at close as known risk (`doctor --fix` +5.6%, shrinks with S6a/S7) | close report latency table; backlog `p-eiwz6yypdg` |
| Bridged doctor rows still in Node | Owned elsewhere | program plan rows S6a, S6b, S7 carry "move the step's bridged doctor rows"; S7 deletes `src/setup/doctor-bridge.mjs` |
| Leftover S4 debts | Owned elsewhere (backlog, proposed) | `p-eyzxyvsbhx` (MAIL-frozen hook module), `p-eiwz6yypdg` (latency), `p-abazvjazgt` (`doctor --fix` on unactivated project); `p-bkmh4egqlv`, `p-tgqxcemygh`, `p-wheblpunzi` are `done` |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Source |
|------|----------|------|--------|
| D1 | No planner and no new plan for S4: the plan is fully executed and landed; the hand-off is a status correction `draft` -> `done` by the supervisor. | 2026-11-29 | repository evidence in §3 (phase reports, program plan row S4, `ec27d2be8` on main); decided inside the owner's revalidation order (priority 2: analysis picked one option) |
| D2 | S4 residue is not re-homed here: bridged rows stay with program rows S6a/S6b/S7, debts stay in their backlog rows, exit 6's real-HOME `Ready` stays accepted-partial. | 2026-11-29 | close report "Decisions recorded (OPC)"; program plan rows 82-84; `plans/backlog.md` |

## 5. Q&A log

- 2026-11-29, revalidation (shaper, no owner exchange): read the draft plan in full, the close report
  `reports/phase-261117-0859-s4-p12-close.md`, the program plan rows S4-S7, `git log` of the plan directory, and
  checked the live route table and backlog rows on this branch's base (`ebf6587a09`, main). Found S4 landed; the
  `draft` status came from `186371db02`. Settled D1, D2 as fact-backed; no question to the owner.

## 6. Thiết kế đã chốt {#design}

There is nothing to design. S4's design (D1-D18 of the plan, Q2 = (b), Q3 = (a)) is built and on main: `fgos setup`
is retired; `wire-agents`, `uninstall`, `init` and `doctor` run in the Rust host; the packaging layer lives in
`fgos-distribution`; doctor has one registry and one Node rows bridge bounded by step labels, which later steps
(S6a, S6b, S7) shrink and S7 deletes. The only defect is the plan's front-matter status, which a vocabulary sweep
set to `draft`; the hand-off sets it to `done`.

## 7. Danh mục hạng mục / task {#tasks}

### Correct the S4 plan status {#task-s4-status-done}

- Goal: `plans/261115-1501-rust-verb-migration-s4/plan.md` front matter `status: done`.
- Owner: supervisor (lands plan status updates); one line.
- D-IDs: D1.
- Verify: `grep -m1 '^status' plans/261115-1501-rust-verb-migration-s4/plan.md` prints `status: done`.

### Other plans the status sweep may have mislabelled {#task-status-sweep}

- Outside this discussion's scope (RUL11: noted as its own item, not fixed here). `186371db02` turned `pending` into
  `draft` in 21 plans; some of them may also be landed (S4 was). The two sibling revalidation discussions opened in
  `ebf6587a09` (`ds-pe5urfwk2i-checkout-crate-revalidate` and one more) may be the same case.
- Suggested owner: secretary, as one backlog row: "check each plan `186371db02` set to `draft` against main; set
  landed ones to `done`".
- Verify: `git show 186371db02 | grep -B8 '^+status: draft' | grep '^+++'` lists the 21 plans to check.
