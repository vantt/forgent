---
contract: plan-v1
title: "Lead-in-case follow-ups: session-host verb rows, inheritance proof, review brief on the records port, lead-verify decision"
status: draft
priority: P3
blockedBy: []
footprint:
  - plans/261218-2315-lead-case-followups/**
  - docs/platform/session-host/spec.md
  - packages/workflow/rust/tests/case_state.rs
  - core/skills/fgos-lead/SKILL.md
  - core/skills/_shared/plan-contract.md
  - docs/platform/workflow/spec.md
  - core/watcher/briefs/periodic-review.md
  - docs/platform/run-supervisor/spec.md
base: b08bf36ecba1d0d545f08ecc4ef73f8116658e14
source:
  - plans/261125-1125-orchestration-skeleton-players/reports/lead-261218-1323-closing-report.md
  - p-iebggzhqg6
  - p-tdbr3heele
  - p-ddnlv3ebgt
  - p-nn3g6o2jiq
  - p-msda3ux2m3
keepOpen:
  - p-msda3ux2m3
created: 2026-12-18
---

# Lead-in-case follow-ups

Five rows came out of the close of plan `261125-1125-orchestration-skeleton-players` (its phase 14, "lead runs inside
cases", is on main in `2cff766ed6`, carried by rc.44 and rc.45; the activated release is rc.45). Item text of the rows
is data, read here as such.

## Outcome

- The session-host spec §8.9 table lists the lead's four workflow verbs exactly as `head-permissions.v1.json` grants them.
- Case inheritance across the parallel phase worktrees of one plan is either proven by one test, or the skill and contract
  text that promises it is corrected to what the code does.
- The periodic review brief reads the keeper's records through `fgos supervisor records --json`, not by parsing the stream.
- The owner has decided whether a confined lead may verify its own slices, and the decision is on record in the run-supervisor spec.
- A live proof on the activated release (row `p-msda3ux2m3`) stays one named, owned follow-up and holds nothing.

## Acceptance criteria

1. [core] `docs/platform/session-host/spec.md` §8.9 has rows for `workflow propose`, `workflow status`, `workflow start`,
   `workflow gate` (who, access, what it does) that agree with the four rows in
   `packages/session-host/contracts/head-permissions.v1.json` (`rg "workflow (propose|status|start|gate)" docs/platform/session-host/spec.md`
   shows four rows; `fgos doc locate` was asked first). Closes `p-ddnlv3ebgt`.
2. [core] One test in `packages/workflow/rust/tests/case_state.rs` opens a closed source case and two successor cases from two
   worktree paths of one plan (`<plan dir>-p01`, `<plan dir>-p02`) and proves what `--inherit` takes over
   (`decisions-locked`, `plan-validated`) for each and that it refuses `inherit-source-open` while the source is open
   (`cargo test -p fgos-workflow --test case_state inherit`). Where the code does less than the text says, the text of
   `core/skills/fgos-lead/SKILL.md`, `core/skills/_shared/plan-contract.md` (Execution) and `docs/platform/workflow/spec.md`
   is corrected in the same change. Closes `p-tdbr3heele`.
3. [core] `core/watcher/briefs/periodic-review.md` names `fgos supervisor records --json` as the keeper-decision read and no
   longer tells the reviewer to parse `supervision.keeper-*` events through `fgos events`
   (`rg "keeper-start|fgos events" core/watcher/briefs/periodic-review.md` finds nothing); `cargo test -p fgos-supervision --test watcher`
   and `--test definitions` stay green. Closes `p-nn3g6o2jiq`.
4. [core] The owner's answer to the lead-verify question (listed under Owner questions) is recorded in the
   `docs/platform/run-supervisor/spec.md` decision history with its reason. Closes `p-iebggzhqg6` when answer A, keeps
   its follow-up in the closing report when answer B.
5. [debt-ok] If the review Unit cannot call `fgos supervisor records` from its sandbox, the brief change of criterion 3 is not
   made and the finding goes to the closing report as named debt on `p-nn3g6o2jiq` (add it to `keepOpen` then).
6. [core][live-proof: run-supervisor] On the activated release (rc.45 carries phase 14), a confined lead session opens a case
   with `workflow start`, runs `workflow gate` through the head relay and the case settles with its receipt: evidence is
   the case ledger read by `fgos workflow records --json` and the lead's `request result` ticket. It never holds this plan:
   at close the lead records it as one named follow-up with owner run-supervisor; row `p-msda3ux2m3` already exists and stays
   open (`keepOpen`).

## Non-goals

- No change to the relay's handling of `--verify`; that is the owner's call (Owner questions), and any widening is a separate plan.
- No new verb, port or mechanism. The records port, the head permission table and the inheritance code exist; this plan only
  documents, proves or points at them (RUL104, L10).
- The row `p-a3pwwllx27` (a lead's `workflow propose` refusal is cut off) is not touched; it shares no file with this plan.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| §8.9 rows for the lead's workflow verbs | session-host | docs only; `session-host/head-permissions.v1` stays the single source, the spec table is a view of it |
| inheritance proof test | workflow | extends the existing inherit refusal test in `case_state.rs`; survivor: the existing test, no second proof |
| review brief reads the records port | supervision | reuses `fgos supervisor records`; retired: the brief's direct `fgos events` read of keeper decisions (`core/watcher/briefs/periodic-review.md`) |
| lead-verify decision narrative | run-supervisor | decision-history entry in the owning spec |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Session-host §8.9 lead workflow rows](phase-01-session-host-verb-rows.md) | - | docs/platform/session-host/spec.md | draft |
| 2 | [Prove or correct case inheritance across phase worktrees](phase-02-inheritance-proof.md) | - | packages/workflow/rust/tests/case_state.rs, core/skills/fgos-lead/SKILL.md, core/skills/_shared/plan-contract.md, docs/platform/workflow/spec.md | draft |
| 3 | [Review brief reads the records port](phase-03-review-brief-records.md) | - | core/watcher/briefs/periodic-review.md | draft |
| 4 | [Record the lead-verify decision](phase-04-lead-verify-decision.md) | - | docs/platform/run-supervisor/spec.md | draft |

Phases 1 to 3 have disjoint footprints and run in one wave in their own worktrees; phase 4 was parked on the owner's answer (A, recorded 2026-12-18)
and starts the moment it lands; the other three do not wait for it. Shared-file collisions: `core/skills/_shared/plan-contract.md`
and `core/skills/fgos-lead/SKILL.md` are hot files other plans touch; phase 2 is their only writer here, and
`fgos resource-check --portfolio --plan plans/261218-2315-lead-case-followups` is the judge before `ready`. The row
`p-msda3ux2m3` (live proof) and the rows' shared source report are read-only for every phase. Skill surfaces regenerate
(`npm run build:skills`) in the same commit as phase 2's skill edits, never by hand.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| affected tests per phase | fgos coding test run --base <branch point> | lead |
| doc admission lookup (phase 1, 4) | fgos doc locate "<claim sentence>" | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. (The lead-verify question is asked and answered through the question store; it touches only phase 4, which is parked.)

### Split
One plan, three parallel phases plus one parked: the work is docs, one test and one prose brief, all reversible by revert, so the
cost of waiting on five separate plans (five admissions, five land slots) outweighs the cost of being wrong; the only
trust-boundary item (lead verify) is separated into its own parked phase so a pending owner answer blocks nothing else, and
the live proof is split off as a follow-up because it needs a real lead on the activated release, not a merge.

## Owner questions

- `q-kvrn4kccs2` Should a confined lead verify its own slices? (phase 4; grant-boundary question, no default applies)

## Risks and rollback

- Phase 2 may find the text promises more than the code does (`--inherit` takes over milestones from a closed source case, never an approval, and a
  parallel wave cannot inherit from a sibling still open). Mitigation: correct the text; do not add code.
- `plan-contract.md` is a hot shared file: a land conflict is met at land, not held.
- Rollback: each phase is a revert of its own commit; nothing outside the worktree is touched.
