---
id: ds-odda2leple
title: "Discovery: Failure ladder and caps (supervisor, priority medium; source: supervisor-review §7 T4)"
status: open
source:
  - p-sdwybf7yre
created: 2026-12-24
case: wf-run-1798128768990-a15195fa
---

# Discovery: Failure ladder and caps (supervisor, priority medium; source: supervisor-review §7 T4)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The L0-L3 levels are settled (SR-D4) and the loop-cap mechanism exists (needs.maxRounds, raising needs-judgement), but the values and the owner of the L2 fix are not decided, and part of the ladder predates later decisions.

**Open: the missing point**

> (1) N: whether the L1 attempt cap is the existing rule 'two refusals of one code on one branch, then coordination-help' or another number and counting unit. (2) The lead restart cap: the number and the window it is counted over, and what happens at the cap (park or ask); the lead's need carries max_rounds: None today. (3) X: what 'an item stuck X ticks' counts now that the merge queue row p-r3qqgwtcai is wontfix, and its value. (4) The L2 fixer session: who repairs a branch or trunk when the submitter cannot, given that the supervisor never implements or lands code. (5) Whether SR-D4's 'red trunk freezes the queue' still holds, since D-ADR0086 says a plan records trunk red with an owner and goes on.

**Evidence**

> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:123 - SR-D4 fixes L0 self-heal (retry, regenerate, git recover), L1 N attempts, L2 supervisor (including red trunk freezes the queue, item stuck X ticks), L3 owner only via a supervisor question; lead restarts capped the same way. No numbers.
> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:282 - T4 waits for T7 (orchestration-skeleton) for its events and caps; only the levels are settled.
> plans/discussions/ds-yb4uz2p6hz-orchestration-skeleton/DISCUSSION.md:458 - OS-D13: the loop cap belongs to the domain frame; over the cap raises needs-judgement. It does not set N, X or a lead restart cap.
> packages/supervision/rust/src/keeper.rs:352 - the keeper already raises round-cap when a need's max_rounds is used up.
> packages/supervision/rust/src/sources.rs:58 - the running plan's lead need has max_rounds: None, so lead restarts are uncapped in the keeper.
> core/skills/fgos-supervisor/references/plans-and-releases.md:47 - a live lead with no progress is stopped and restarted; no restart limit is stated.
> docs/platform/supervision/spec.md:301 - after two refusals of one code on one branch the lead raises coordination-help; a killed land is fgos git recover.
> domains/coding/skills/fgos-coding-delivering/references/land-refusals.md:10 - land-recovery-required is raised to the supervisor, which runs git recover by hand; it is not automatic for the lead.
> core/config-standard/watcher.yaml:41 - stuckWakeLimit: 15 exists, but it counts wakes of a stuck supervisor (core/watcher/definitions/supervisor-stuck.query.json), not a stuck item.
> plans/backlog-archive/p-r3qqgwtcai-merge-queue-with-independent-review-supervisor.md:4 - the sibling merge-queue row is status wontfix (dropped).
> core/instructions/ready-plan-runs-unattended.md:24 - D-ADR0086 (2026-12-11): trunk red gets a named owner and the plan goes on, later than SR-D4 (2026-11-19).

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Failure ladder and caps (supervisor, priority medium; source: supervisor-review §7 T4)
> 
> 
> # Why
> 
> L0 self-heal (auto `git recover`), L1 attempt cap N, L2 events (cap, gone, cross-plan, red trunk freezes the queue, stuck X), L3 only through supervisor questions; the same cap for lead restarts. Open: N, X, and the L2 fixer session. Goes with p-r3qqgwtcai.
> 
> # Done when
> 
> One owning test per ladder transition; N, X and the fixer session are decided first.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> (1) N: whether the L1 attempt cap is the existing rule 'two refusals of one code on one branch, then coordination-help' or another number and counting unit. (2) The lead restart cap: the number and the window it is counted over, and what happens at the cap (park or ask); the lead's need carries max_rounds: None today. (3) X: what 'an item stuck X ticks' counts now that the merge queue row p-r3qqgwtcai is wontfix, and its value. (4) The L2 fixer session: who repairs a branch or trunk when the submitter cannot, given that the supervisor never implements or lands code. (5) Whether SR-D4's 'red trunk freezes the queue' still holds, since D-ADR0086 says a plan records trunk red with an owner and goes on.

Source: p-sdwybf7yre
