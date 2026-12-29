# Coach run — 2026-12-30 00:51 (+07)

Start ritual: `fgos questions` returned `needsYou: 7` (`q-ggly4lorto`, `q-32nxu4epxo`, `q-x6dffml6ix`, `q-j4pomt6ajj`,
`q-b5yt37t4jn`, `q-p4e3vffvao`, `q-loum2fzoug`); none was asked by `coach`. `plans/backlog.md` and `fgos backlog query health`
(`openRows: 736`, `rowsWithNoEdge: 587`, `readyWithOpenNeighbour: 0`, `proposedWaiting: 1`) were read.

Three problems worked (`coach.maxSignatures` = 3, `coach.maxProposals` = 3): two new backlog rows opened (`p-x4tnoq35ya`
and `p-lg2tc6b7rz`, pending in the main checkout until the next `fgos backlog checkpoint`) and one `coordination-help`
event raised to the supervisor against an already-open returned regression (`p-tnzd2tweod`). No existing backlog row,
goal, rule, or memory was modified in place, and no owner question was asked.

## What this run read

- **Skill and references:** `core/skills/fgos-coach/references/goal-compass.md`, `views.md`, `curation.md`,
  `core/skills/_shared/owner-communication.md`, `core/skills/_shared/friction-capture.md`.
- **Goal sources:** `core/instructions/product-priority-order.md:21` (Ship Faster), `:22` (Release con người), `:24` (DoD);
  `core/instructions/mission-boundary.md:14-18`; `docs/platform/vision.md:29-56`.
- **Config budgets (`fgos config explain`):** `coach.maxSignatures` = 3, `coach.maxProposals` = 3,
  `coach.maxTranscriptsPerRun` = 20, `coach.transcriptScanMaxBytes` = 52,428,800.
- **Observe views (`fgos metrics query`):**
  - All 10 coach definitions under `core/coach/observe/definitions`: `coach-outcomes.v1`, `fix-effect.v1`,
    `friction-by-ref.v1`, `friction-cases.v1`, `friction-hot.v1`, `friction-returned.v1`, `producer-silence.v1`,
    `rule-evidence.v1`, `startup-tokens.v1`, `token-waste.v1` — all answered, none `unmeasured`.
  - All 14 reused coding and attention definitions named in `views.md` (`failure-rate-by-{provider,model,account,executor}`,
    `plan-failure-rate`, `m7-first-pass`, `plan-tokens`, `run-tokens`, `phase-time`, `plan-lead-time`,
    `plan-no-progress`, `m2-owner-wait`, `m3-interventions`, `plan-owner-wait`) — all answered, none `unmeasured`.
- **Rule & memory curation (`rule-evidence.v1` + `fgos.observe.health`):** 185 needles (49 nonzero, 136 zero).
  `fgos metrics query --kind fgos.observe.health --where subject.id=transcript-citations --by fgos.observe.health.last_error`
  returned `transcript-scan-cut: read 52447016 bytes, cap 52428800 (coach.transcriptScanMaxBytes); 1367982532 bytes in 92
  transcripts not read, so a zero citation count may be a miss`. Testing `--since -6h` and `--since -1h` gave the same
  49 nonzero / 136 zero split and health cut, so per `curation.md` no deletion candidates were proposed from zero counts.
- **Startup tokens & waste highlights:**
  - `startup-tokens.v1`: `claude-code` `supervisor` turn-1 average `total_tokens` is 72,770 (`ref`) / 83,256 (`nearest`) /
    85,182 (`none`) with `composed_bytes` 14,985–16,932; `shaper` 71,195–83,857; `secretary` 57,795; `worker` 32,314–32,381.
  - `token-waste.v1`: 368 rows (`execution-failure`: 168, `findings`: 102, `blocked`: 56, `provider-limit`: 38, `policy-refusal`: 4).
  - `m7-first-pass.query.json`: 64 rows (`findings`: 75, `timeout`: 20, `not-run`: 13, `pass`: 10).
- **Friction & owner questions:** `fgos friction rank --limit 40 --json`, `fgos friction list --json` (2,277 unsettled,
  140 since the 2026-12-28T17:23Z run), `fgos friction show`, `fgos questions` (7 open), `fgos questions --answered --json`
  (66 answered: 43 of 43 `stage: gate` questions had `recommended: "approve"`, with `p-ieorhtfdmv` already open for
  re-measuring merge consent by plan footprint), `fgos mailbox status --json`, `fgos gate show --json`.
- **Source & backlog checks:** `apps/fgos/src/wiring/questions_hook.rs:241-340`, `apps/fgos/src/wiring/questions.rs:160-276`,
  `packages/config/rust/src/provider.rs:58-61`, `packages/session-host/contracts/head-permissions.v1.json:118-188`,
  `packages/session-host/rust/src/forwarder.rs:220-295`, `apps/fgos/src/routing.rs:880-1020`,
  `apps/fgos/src/wiring/land.rs:280-340`; `fgos backlog show` on `p-btoie4ybcx`, `p-ygiuqi3y2e`, `p-3zmm5jihmg`,
  `p-5yh2vvo5r6`, `p-b2gs5epuy2`, `p-3p4v2masrz`, `p-kit5nmwfch`, `p-tnzd2tweod`, `p-nalq6tdg6j`, `p-ftn2uvbz6i`,
  `p-67eeysqi6h`, `p-p3k655czmx`, `p-s452niazmd`.

## How the problems were picked

Ranked by the Goal Compass (`core/instructions/product-priority-order.md:21-24`), then unsettled count, avoiding
re-escalating the three problems already sent to the supervisor 18 hours ago (`coach-261229-0023`) unless new regression
evidence warranted action.

| Slot | Signature(s) | Goal rank | Unsettled | Disposition |
|---|---|---|---|---|
| Problem 1 | `questions-hook-slow-read` (7) + `questions-hook-timed-out` (2) | 1, 2 | 9 (last 36h, unowned) | Filed `p-x4tnoq35ya` |
| Problem 2 | `plan-check-question-state-null` | 1, 3 | 6 in rank / 14 in list (returned after Dec 26 settle) | Escalated `coordination-help` against `p-tnzd2tweod` |
| Problem 3 | `config-patch-acknowledge-not-granted` (1) + `approved-config-change-has-no-head-door` (1) | 1, 2 | 2 (8h stall on 2026-12-29, unowned) | Filed `p-lg2tc6b7rz` |

---

## Problem 1 — Questions hook stream read exceeds 1 s slow bar and 2 s timeout

**Signatures:** `questions-hook-slow-read` (7 unsettled, 1,242–1,849 ms, 2026-12-28T12:46Z → 2026-12-29T12:27Z) and
`questions-hook-timed-out` (2 unsettled, 2,041 ms and 2,131 ms on 2026-12-29T04:00Z and 12:27Z). Producer:
`questions-hook`, layer: `state`, across three sessions (`d7a0c69c-f72e-49aa-a964-16a789e88ad8`,
`91842cba-0917-4c44-bc29-486cb74f5edc`, `b0ba4a6c-e9e8-484c-aacb-baaa0775f38b`).
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` (1.2–2.1 s hook latency on prompt/tool turns)
and Release con người — `:22` (timeout falls back to a cached view that cannot guarantee remote answers).

**Diagnosis.** On every hook invocation, `receipt_view` (`apps/fgos/src/wiring/questions_hook.rs:280-301`) spawns
`read_stream` (`:265-270`), which calls `fgos_git::GitDriver::topology_at(project)` followed by
`super::questions::receipt_fold(project)` (`apps/fgos/src/wiring/questions.rs:271-276`), opening the questions store
and folding `QUESTIONS_FOLD` (`:176-227`). In the last 36 hours this crossed `SLOW_READ` (1 s, `questions_hook.rs:248`)
seven times and `STREAM_DEADLINE` (2 s, `:242`) twice. When it times out, `receipt_view` falls back to the bounded
`.fgos/cache/` file (`:296-298`), which its own doc comment (`:277-279`) states cannot certify it contains a remote
answer. Existing row `p-lkankv25yz` covers full-gate test load timeouts; no row owned the production `questions-hook`
latency.

**Proposal 1 (filed).**
Goal: Ship Faster — `core/instructions/product-priority-order.md:21` and Release con người — `core/instructions/product-priority-order.md:22`.
Opened backlog row `p-x4tnoq35ya` (area `questions`, `workType: bug`) to measure why `receipt_fold` / `topology_at`
exceeds 1 s and bring `questions_hook` reliably under `SLOW_READ`, linked `--related` to `p-lkankv25yz` and
`p-cyozl74xji`.

---

## Problem 2 — Returned regression: `plan-check-question-state-null` keeps failing confined planners

**Signature:** `plan-check-question-state-null` (6 unsettled in `fgos friction rank`, 14 in `fgos friction list`,
last seen `2026-12-29T06:20Z`). Producer: `planner`, `lead`; layer: `tool`, `verification`.
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` (confined planners hit refusal, diagnose, and
work around via `backlog set --status ready`) and DoD — `:24` (`fgos coding plan check --as ready` fails valid
Beyond-the-rule owner approvals).

**Diagnosis.** `friction-returned.v1` shows 8 `plan-check-question-state-null` records settled on `2026-12-26T05:23:23Z`
(to `p-tnzd2tweod`), yet 6+ new records fired after that settle (`2026-12-26T12:21Z` → `2026-12-29T06:20Z`) across
`261226-1756`, `261226-1826`, `261228-2356`, `261229-1159`, and `261229-1246`. Inside a confined head,
`fgos questions show <id> --json` returns `{"question":{...}}` without a `data` envelope, while the check in
`domains/coding/rust/src/host.rs` reads `data.question.state`, yielding `unknown state null`. `fgos backlog show p-tnzd2tweod`
confirms the row already exists (`effort: S`, `risk: medium`, `goal: p-xhbbdcvpct`, `ceiling: execute`, `status: backlog`,
`claimed: false`, with `p-kit5nmwfch` merged into it), so no duplicate row is needed.

**Proposal 2 (`coordination-help` to supervisor).**
Goal: Ship Faster — `core/instructions/product-priority-order.md:21` and DoD — `core/instructions/product-priority-order.md:24`.
Raise `coordination-help` naming this report, the 6 post-settle recurrences, and `p-tnzd2tweod` (`effort: S`, `ceiling: execute`)
as a returned regression ready for `fast-lane` or immediate scheduling.

---

## Problem 3 — Owner-approved config patches stall on `comment-would-be-lost` and unlandable `.fgos/config.yaml`

**Signatures:** `config-patch-acknowledge-not-granted` (1, `2026-12-29T06:02Z`, supervisor) and
`approved-config-change-has-no-head-door` (1, `2026-12-29T14:37Z`, secretary). Plans: `261229-1230-fast-p-oly34yhexh`,
`261229-1144-on-demand-observer`; owner question: `q-nigrypkwu6`.
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` (an owner-approved `supervisor.fastLaneLeads`
slot increase stayed unapplied for ~8 hours) and Release con người — `:22` (forced escalation to an undrained manual
session or the owner).

**Diagnosis.** Three verified code constraints chain together:
1. `packages/config/rust/src/provider.rs:58-61` attaches the `comment-would-be-lost` hint
   `"the edit would drop a comment of the file; to apply it anyway pass --acknowledge-comment-loss (`unset` takes it)"` —
   `config patch` does not accept `--acknowledge-comment-loss`, and replacing a key's `@fgos:why` note via `--reason`
   still trips `comment-would-be-lost`.
2. `packages/session-host/contracts/head-permissions.v1.json:167` (`supervisor` and inherited `secretary`) allows
   `config patch` only with `<file> [--reason <text>]` (`packages/session-host/rust/src/forwarder.rs:225-248`).
3. Neither `supervisor` nor `secretary` has write/land permission for `.fgos/config.yaml`, so even a partial patch leaves
   `.fgos/config.yaml` dirty in the main checkout while falling back to `lead:SUPERVISOR` hits a mailbox recipient that
   never drains (`fgos mailbox status` shows `forgent-claude-46` with 9 pending mails, `lastDrainAgeMs: null`).

**Proposal 3 (filed).**
Goal: Ship Faster — `core/instructions/product-priority-order.md:21` and Release con người — `core/instructions/product-priority-order.md:22`.
Opened backlog row `p-lg2tc6b7rz` (area `config`, `workType: bug`) covering truthful/comment-preserving `config patch`
with `--reason` and clean settlement/landing of owner-approved non-protected `.fgos/config.yaml` patches from
`supervisor`/`secretary`, linked `--related` to `p-llnyu7m4o7` and `p-llu2q6o2jl`.

---

## Read, and not worked (other active signatures)

- **`reply-too-large` (87) + `session-list-reply-too-large` (14):** Still firing (20 new `reply-too-large` records since
  `coach-261229-0023`); already owned by `p-ygiuqi3y2e`, `p-3zmm5jihmg`, `p-plowcjzpob` (all `backlog/init`) and
  escalated in the previous coach report (`9d063347246f9d3e`).
- **`unexplained-id` (59 in rank / 113 in list) + `misread-goal` (34 in rank / 55 in list):** Still firing (17 + 13 new
  records since last run); owned by `p-5yh2vvo5r6` (`backlog/init`) and already queued for secretary re-scope (`46251a26e92dbf32`).
- **`verb-timeout` (49) + `verb-timeout-confined-checkpoint` (5):** Already owned by `p-b2gs5epuy2` (`backlog/init`) and
  escalated (`08ce4191181146c9`).
- **`merge-consent-missing` (27 in rank / 39 in list):** 5 new records since last run; `p-btoie4ybcx` owns the
  label-copy refusal text half and `p-ieorhtfdmv` (`261226-1425-merge-consent-footprint-remeasure`) owns the footprint re-measure.
- **`head-run-resume-needs-a-prompt` (4) + `mailbox-recipient-never-drains` (3) + `mailbox-unread-nudge-blocks-later-wake` (2):**
  Active on `2026-12-28`–`29`, already owned by `p-uakc3mczcz` and `p-llnyu7m4o7` (both `backlog/init`).
- **`read-only-cargo-target` (8) + `shared-cargo-target-stale-artifacts` (6) + `scout-hook-blocks-common-word` (9):**
  Already owned by `p-p3k655czmx`, `p-7uqio5zlge` (done), `p-67eeysqi6h`.
- **Single-record unowned tool gaps noted for future triage:**
  - `unit-verify-timeout-under-load` (`apps/fgos/src/routing.rs:956-995` omits `"verify"` from `frame_flags("run")`,
    burning 3 × 35 min on build seats in `261228-2356`).
  - `ticket-wait-not-granted-to-coach` (`packages/session-host/contracts/head-permissions.v1.json:118-132` grants `coach`
    `land` without `ticket`, unlike `lead`/`planner`/`shaper`/`supervisor`/`secretary`).

## Settle what was filed

- **`p-btoie4ybcx` (filed by `coach-261229-0023`):** `fgos backlog show p-btoie4ybcx` confirms the row exists
  (`backlog/init`). It came from one record (`rnd:9516010af384946fb8ad9a3b2e0e0c61`, subject
  `plan:261228-1700-close-heads-and-land-fix-rows`) under `errorClass: merge-consent-missing`. Because `merge-consent-missing`
  holds 27 unsettled records in `rank` (39 in `list`) that are mostly real missing-consent gates, and
  `fgos friction resolve` accepts only `--class` or `--subject <run|session|executor|case|work>` (not `--id` or `plan:`),
  no `--class` resolve was run. Count before/after: 27 → 27 (`rank`), 39 → 39 (`list`). Recorded as `coach-query-gap`.
- **`p-ygiuqi3y2e`, `p-3zmm5jihmg`, `p-plowcjzpob`, `p-5yh2vvo5r6`, `p-b2gs5epuy2`:** All remain `backlog/init`,
  `claimed: false`, and their signatures are still active; not settled.

## Judging the coach itself (`coach-query-gap`)

1. Recorded `coach-query-gap` on `case:coach-261230-0051` (ref `backlog:p-btoie4ybcx`): `fgos friction resolve` cannot
   settle a single friction record (`--id`) or a `plan:<dir>` subject, leaving single-subcase rows under multi-cause
   signatures (`merge-consent-missing`) unsettleable via `--class`.
2. `rule-evidence.v1` still hits `transcript-scan-cut` (52.4 MB cap vs 1.37 GB unread) across all windows tested,
   preventing zero-citation deletion curation.

The coach stops after this report lands.
