---
contract: plan-v1
title: "Confinement live after-table: prove the confinement-to-Rust claims inside confined heads on the first activated rc that contains 180703e57d"
status: done
lead: head:lead-forgent-261208-1813-confinement
base: 46267d50555d1db7449d1ad00c4060a6c49f1d57
priority: P1
blockedBy: []
footprint:
  - plans/261208-1813-confinement-live-after-rc/**
  - plans/261124-1853-confinement-to-rust/reports/integration.md
  - plans/backlog/p-dtvtgigpcf-*.md
  - plans/backlog/p-mle4cta4rt-*.md
  - plans/backlog/p-sqoycz664j-*.md
source:
  - p-dtvtgigpcf
  - p-mle4cta4rt
  - plans/261124-1853-confinement-to-rust/reports/lead-261208-1031-confinement-closing-report.md
created: 2026-12-08
---

# Confinement live after-table

Follow-up to the done plan `261124-1853-confinement-to-rust` (a new plan, not a reopen: that plan is closed, its work
was code, this one is evidence only). Its acceptance criterion 4 closed as named debt: the live after-table rows never
ran, because they need an activated release and head sessions, which a lead cannot start. The backlog rows
`p-dtvtgigpcf` (supervision, 2026-12-07) and `p-mle4cta4rt` (agent-confinement, 2026-12-08) are near-duplicates; this
plan answers both and closes both.

**Wait condition (honest, not expressible as `blockedBy`).** `blockedBy` names plans; nothing names "an rc that
contains commit `180703e57d` is built and activated". Until the supervisor reports that activation, this plan stays
`draft` and phase 1 is its gate, `parked` (`Parked: next rc not activated; lifts: lead:SUPERVISOR`). The nearest rc is
rc1 of `261207-1719-speed-stability-umbrella` (its phase 6, ready, rc1 not yet built). The installed release is
`v0.2.0-rc.15`; whether it contains `180703e57d` is unproven (the activation file carries no source sha), so phase 1
proves it from the rc tip the supervisor names. The plan goes `running` only after phase 1 records the activated digest
and the ancestry check.

## Outcome

On an activated release that contains `180703e57d`, every live claim of the confinement-to-Rust plan has a recorded
result: confined supervisor and secretary heads run the declared verify commands and write to their per-role cargo
build directory, both record friction and send mail, the secretary answers a question, the head-grant probe passes in
both heads, and the two-peer spike has a LIVE answer. The after table in
`plans/261124-1853-confinement-to-rust/reports/integration.md` is filled and both backlog rows are closed.

## Acceptance criteria

1. [core] `git merge-base --is-ancestor 180703e57d <activated rc tip>` exits 0, and the rc digest from
   `.fgos/installation/activation.json` and the tip sha are recorded in `reports/activation.md` (phase 1).
2. [core] In a confined supervisor head and in a confined secretary head, `node test/live/head-grant-probe.live.mjs`
   exits 0 with no `failed` row; the JSON output is saved as `reports/probe-supervisor.json` and
   `reports/probe-secretary.json` (phases 2, 3). Closed as named debt (owner answer q-wq56vloqrf, 2026-12-09): see reports/lead-261209-1520-plan-close.md.
3. [core] In each of those two heads a small cargo command and a small npm test exit 0 with `CARGO_TARGET_DIR` under
   `targets/head-<role>`, and the report states the directory used: `cargo test -p fgos-execution-engine --test
   confinement_request --locked` and `npm test -- test/scripts/check-decision-citation-drift.test.mjs` (rows 3 and 4 of
   the before table in `plans/261124-1853-confinement-to-rust/reports/cage-diagnosis.md`) (phases 2, 3). Closed as named debt (owner answer q-wq56vloqrf, 2026-12-09): see reports/lead-261209-1520-plan-close.md.
4. [core] `fgos friction record` and `fgos mailbox send` each succeed from the confined secretary and from the confined
   supervisor, and `fgos questions answer` succeeds from the confined secretary (the head table denies it to the
   supervisor; that refusal is recorded as expected), each with its transcript in the head's report (phases 2, 3). Closed as named debt (owner answer q-wq56vloqrf, 2026-12-09): see reports/lead-261209-1520-plan-close.md.
5. [core] The two-peer spike of `plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md` ("Owner:
   verify live", steps 1-3) runs with a temporary `CLAUDE_CONFIG_DIR` pair and `XDG_RUNTIME_DIR` under `mktemp -d`,
   never the real `~/.claude/sessions`; the result with and without `--unshare-pid` is in `reports/two-peer-spike.md`
   and says whether `p-oqs75qwyco` stays open (phase 4).
6. [core] The after table in `plans/261124-1853-confinement-to-rust/reports/integration.md` has one row per live item
   above, each linking its report, with no unexplained failed row (phase 4).
7. [debt-ok] A failed row that traces to a cause outside the cage (load, a failure identical on main) is recorded with
   that comparison and opens a backlog row through the secretary instead of blocking close (phase 4).
8. [core] `p-dtvtgigpcf` and `p-mle4cta4rt` are closed in the plan's last land, citing this plan (phase 4).

## Non-goals

- No code, spec, config or test change. A failed row opens a backlog row; it is not fixed here.
- A size budget for `head-<role>` build directories and removal of the `mailbox-record` bind (owner decisions
  2026-12-07: separate rows; the bind stays unless the live check proves it removable, reported only as an
  observation).
- A peers head keeping its own pid namespace (`p-oqs75qwyco`: needs a new run-supervisor verb and a Claude Code change).
- Building or activating the rc: lead:SUPERVISOR does that by the manual route; this plan only waits for it.
- Starting a head by hand outside the supervisor.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Nothing new: no decision, function, module, verb or contract; the evidence rows read the permission table and the head-request contract as they are | session-host/head-permissions.v1 | read, not changed; the probe `test/live/head-grant-probe.live.mjs` is owned by plan 261124-0004 |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Gate: rc activated and contains the branch](phase-01-gate-rc-active.md) | - | plans/261208-1813-confinement-live-after-rc/reports/activation.md | 1 | done |
| 2 | [Live rows in the confined supervisor](phase-02-live-rows-supervisor.md) | 1 | plans/261208-1813-confinement-live-after-rc/reports/probe-supervisor.json, plans/261208-1813-confinement-live-after-rc/reports/live-rows-supervisor.md | 2 | done |
| 3 | [Live rows in the confined secretary](phase-03-live-rows-secretary.md) | 1 | plans/261208-1813-confinement-live-after-rc/reports/probe-secretary.json, plans/261208-1813-confinement-live-after-rc/reports/live-rows-secretary.md | 2 | done |
| 4 | [Two-peer spike, after table and close](phase-04-spike-after-table-close.md) | 2, 3 | plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md, plans/261124-1853-confinement-to-rust/reports/integration.md, plans/backlog/p-dtvtgigpcf-*.md, plans/backlog/p-mle4cta4rt-*.md, `plans/backlog/p-sqoycz664j-*.md` | 3 | done |

Contract reading: required keys and sections are present, every phase sits in a later wave than its dependencies, and
phases 2 and 3 (one wave) have disjoint footprints; `fgos resource-check --plan` and the check script confirm it.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| ask for the rc and report its activation (the activation itself is the manual route of lead:SUPERVISOR, see below) | fgos supervisor raise --kind coordination-help --ref plan:261208-1813-confinement-live-after-rc --reason "rc containing 180703e57d activated?" | lead |
| start the confined supervisor head, or confirm the live one runs the activated release | fgos session start supervisor --name live-after-rc | supervisor |
| start the confined secretary head | fgos session start secretary --name live-after-rc | supervisor |
| supervisor head records friction | fgos friction record | supervisor |
| supervisor head sends mail to the secretary head | fgos mailbox send | supervisor |
| secretary head records friction | fgos friction record | secretary |
| secretary head sends mail to the supervisor head | fgos mailbox send | secretary |
| secretary head answers one throwaway question | fgos questions answer | secretary |
| list the head cargo directories to prove each is the one used | fgos worktree targets | supervisor |
| land each head's report (portfolio files only) | fgos land --paths <report paths> | supervisor |
| stop the heads started here once their reports landed | fgos session stop <head> | supervisor |

Commands that are not `fgos` argv (`node test/live/head-grant-probe.live.mjs`, the cargo and npm smoke, the spike
shell steps) run in the head's own shell inside its cage, as that head's persona; they are the proof itself and have
no host door. Permission reading: `fgos can-i` answered here only with an error ("operation 'can-i.decide' not found in
catalog", outside a head), so the table `packages/session-host/contracts/head-permissions.v1.json` was read directly,
and each head re-runs `fgos can-i <argv>` for its rows as its first step. Supervisor: allows `session start`,
`session stop`, `friction record` (inherited from head), `mailbox send`, `worktree remove --delivered-to`, `land`.
Secretary: inherits the supervisor rows, allows `questions answer`, lands portfolio files only. Lead: may `release
check` and `supervisor raise`, never starts a session or activates a release. Head `questions answer` is denied, so the
supervisor's attempt is an expected refusal. `fgos worktree targets` and `fgos session stop` have no row for the
supervisor in the table (unmatched argv is `ask`): the supervisor head confirms each with `fgos can-i` and, when it
answers `ask`, raises `coordination-help` instead; this keeps those two rows from `ready` until confirmed.

**Step no persona can run:** activating the rc (`fgos release activate` is denied to head, supervisor, secretary and
lead). It is the manual route of lead:SUPERVISOR and the owner. This keeps the plan from `ready` until the activation
is recorded; nothing is asked of the owner here, the wait is recorded.

### Cleanup
Standing rule, plus: each head started for this plan is stopped by the supervisor after its report lands; the
`mktemp -d` homes of the spike are removed by the head that made them, by the exact path it created; the `head-<role>`
build directories stay (their budget is a separate row).

### Beyond the rule
None.

### Split
Phase 1 is a wait gate, phases 2 and 3 run in parallel in separate heads, phase 4 integrates; no staged-release split,
because the plan changes nothing and its reverse path is deleting the reports.

## Owner questions

None. (The throwaway question in phase 3 is created and answered inside the test and then cancelled; it is not an
owner question.)

## Risks and rollback

| Risk | Level | Note |
|---|---|---|
| The next rc does not contain `180703e57d` | low | phase 1 checks ancestry and stays parked otherwise |
| A cold cargo build in a head fills the disk (about 46 GB; the disk filled once on 2026-12-07) | high | `df` check before each cargo row; the narrow `--test confinement_request` only, never `--workspace`; stop and record the row when free space is under 60 GB; `fgos worktree targets --reap` when idle |
| Load near 30 makes a row time out | medium | a timeout is recorded as such and rerun once; not read as a cage failure without the no-cage comparison (criterion 7) |
| The spike registers in the real `~/.claude/sessions` | medium | temporary `CLAUDE_CONFIG_DIR` and `XDG_RUNTIME_DIR` only; the head lists the real registry before and after |
| The throwaway owner question reaches the owner | low | its text says "live check, ignore" and it is cancelled at once |

Rollback: delete `plans/261208-1813-confinement-live-after-rc/reports/` and revert the integration.md and backlog row
edits; nothing outside the repository changes.
