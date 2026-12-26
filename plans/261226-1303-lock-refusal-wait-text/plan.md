---
contract: plan-v1
title: "The shared lock-refusal text gives heads the real wait and says which tickets mail them"
lane: fast
status: running
blockedBy: []
lead: head:lead-forgent-261226-1303-lock-r-0ff07
host: fg-server-sqs7es
base: dc55f2f89328f1b7a16f0dd001872aae65320ff9
source:
  - plans/discussions/ds-pxomhxf66s-discover-p-w3ix3kxwki/DISCUSSION.md
  - p-w3ix3kxwki
footprint:
  - plans/261226-1303-lock-refusal-wait-text/**
  - core/skills/_shared/head-doors.md
  - .agents/skills/_shared/head-doors.md
  - plugins/fgOS/skills/_shared/head-doors.md
  - changelog.d/261226-1303-lock-refusal-wait-text.md
created: 2026-12-26
---

# The shared lock-refusal text gives heads the real wait and says which tickets mail them

Mode: tiny

## Outcome

The section "Lock refusals" of `core/skills/_shared/head-doors.md`, which the secretary, supervisor and shaper skills
point to, matches the running system. One read of a ticket waits up to 110 seconds, not 50. A head knows it may end its
turn on a `land` ticket, because that ticket mails it, and that it must read a busy `session write` or
`questions answer` ticket again, because that one does not.

The outcome and criteria come from the settled discussion, not from the older Done when of row `p-w3ix3kxwki`: the owner
narrowed the row (`q-5v42crdcyn`).

## Acceptance criteria

1. [core] "Lock refusals" gives `fgos request result <id> --wait 110`, and `git grep -n -e "--wait 50" -- core domains`
   prints nothing.
2. [core] The same section says that a `land` ticket mails the head when it settles, so the head may end its turn, and
   that a busy `session write` or `questions answer` ticket sends no mail, so the head reads the ticket again.
3. [core] The rendered copies under `.agents/skills/_shared/` and `plugins/fgOS/skills/_shared/` agree with the source:
   `npm run build:skills` on the committed tree changes no file. The pre-land verification of `domains/coding/AGENTS.md`
   passes on the branch, without its closing gate step.

## Non-goals

- Any change to a verb, a wait cap or a mail. The owner's approval covers text only.
- Tests for the land steps that were removed. The missing trim test is row `p-5ao6esh7ri`.
- The `--wait 30` lines of the release texts: 30 is a valid shorter wait.
- The hint `--wait 50` that `fgos questions answer` prints (`apps/fgos/src/wiring/questions.rs`): it is code. The wait
  is valid, only shorter than the cap.

## Approach

Edit the one section in place and regenerate its copies. Rejected: pointing to the `lock-busy` row of
`leading-a-plan.md`, which is written for leads and says nothing about mail either.

| Component | Risk | Proof |
|---|---|---|
| wording of the shared fragment | low: a wrong sentence makes a head wait for a mail that never comes | the review compares each sentence with Facts |
| rendered copies | low | criterion 3 |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; corrects text about the tickets of a head's requests | `run-supervisor` | adds nothing, changes no code |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Correct the section](phase-01-correct-lock-refusals.md) | - | `plans/261226-1303-lock-refusal-wait-text/**`, `core/skills/_shared/head-doors.md`, `.agents/skills/_shared/head-doors.md`, `plugins/fgOS/skills/_shared/head-doors.md`, `changelog.d/261226-1303-lock-refusal-wait-text.md` | 1 | parked |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the plan branch after the review and the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase and one land: one section of one file changes, and reverting one commit undoes it.

## Owner questions

None open. `q-5v42crdcyn` (Approve, 2026-12-24) approved the narrowed scope and a fast-lane plan with no second approval.
That is why this plan carries `lane: fast` although a planner wrote it: rendering it from the row would have copied the
row's outdated Done when.

## Risks and rollback

- If the job stops being fast, follow "Escalate" in
  `domains/coding/skills/fgos-coding-delivering/references/fast-lane.md`.
- Rollback: revert the single land commit and rerun `npm run build:skills`.

## Facts

Read in the code on `d322518f1c`; no real busy lock was exercised.

- The cap of one confined read is 110 seconds: `CONFINED_WAIT_CAP_SECS` in `apps/fgos/src/wiring/supervision.rs`.
- A `land` ticket runs in the ticket runner, `run_ticket` in `apps/fgos/src/wiring/head_relay.rs`, which sends
  `mailbox send --wake` to the head after the ticket settles.
- A busy `session write` or `questions answer` waits in `wait_busy`
  (`packages/run-supervisor/rust/src/head_request.rs`), which settles the ticket and sends nothing. It retries up to
  `BUSY_CEILING_MS`, 15 minutes.
- The discussion's criterion 3 also names a digest in `packages/git/contracts/mutation-census.v1.json`. Commit
  `d4f6a66f74` (2026-12-24) deleted that file, and the census is computed when it is checked, so there is no digest to
  update and no guarded path in the footprint.
