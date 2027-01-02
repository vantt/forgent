---
id: p-mg6mwbg2z4
title: "Land gate: check whether an approved or verified change keeps its approval when only the landing branch moved, and whether the gate reads its recipe from the landing branch (coding pack, land door)"
status: proposed
area: coding
workType: task
created: 2026-12-24
createdBy: agent:claude-noyb@fg-server
---

# Why

Archon's landgate (archon-software-factory landgate.yaml, read 2026-12-24) separates three things fgOS may fold together. (1) It finds the commits on the head that no approving check read, with outcomes none, unrecorded, same or moved. With moved it also reports own_unchanged: the change's own lines against the landing branch are the same as at the approved commit, so only the landing branch came in since. An earlier operator ruling `land` then still covers the change and is carried out once; hand-resolved merges since the ruling are judged by an agent for whether they reconcile (acted on since 2026-12-14, after a shadow run from 2026-12-01 and a backtest on the catch-ups of 2026-12-14). (2) It reads the land policy as the landing branch has it now, not the change's own branch, because reading it on the change's branch would judge a change by its own edit of the policy. (3) Every policy line that does not hold or cannot be established counts as failed; the change may land without an ask only when the policy is named and no line failed; the gate also reports its confidence (high, medium, low) and states checks, head commit, merge state, size and protected paths as read on the host. fgOS binds a verify-receipt and a consent to a tree digest (RUL-WF-13/14/15), so a tree change makes them stale (receipt-stale); main-checkout friction shows 124 merge-conflict records and a land catch-up path. It is not known whether a rebase or catch-up that leaves the change's own diff unchanged invalidates the receipt and forces a new verify and review, nor from which tree the land gate reads its release recipe and doctrine.

# Done when

1) Prove, with the code and one reproduction each, the two unknowns: (a) after fgos land --catch-up or a rebase that changes only the landing branch, which of verify-receipt, human-consent and review verdict go stale, and whether the change's own diff (against its merge base) is compared at all; (b) which tree the land gate and fgos release check read the release recipe, the permission table and the doctrine from (the change's worktree or the landing branch), and whether a change can edit the rule that judges it. 2) Write the answer in the owning spec (docs/platform/workflow/spec.md or the land area spec) in the same change, with the test that proves each. 3) Only if (a) shows needless re-verification or re-review, propose the smallest change in the existing receipt door: a receipt stays valid when the change's own diff against the merge base is byte-equal, still bound to the tested tree digest for the part it covers; no new guard or component (L10). Only if (b) shows the gate reads its own change's copy, make it read the landing branch's, a security fix that ranks above the rest of this row. 4) If both unknowns come back already safe, close the row with the evidence and change nothing (RUL104 (better, not bigger)).

# Notes

Order position 6 of 7 by value, chosen by the owner on 2026-12-24 (see plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md and the later reading of landgate.yaml). Do not copy: Archon's land policy is prose read by an agent (fgOS prefers machine checks and digest guards); do not copy 'only the repair lands while the branch is red' (fgOS lands when there is no new red against the branch point, D-ADR0086 (done means others can rely on it), Ship Faster). Archon evidence is in the factory pack: landgate/landgate.yaml nodes onto, unchecked, sizes, ruling, policy, gate; policy/land.md; the gate stays in shadow mode (asks every time, records what the policy would have done) until the setting land_gate is policy. Unverified on the fgOS side: everything in doneWhen 1. Related rows: p-ch3ylgdvwj (trunk red detected and owned after the land), p-xq3shspjlt (checkpoint).

## Distillery evidence (added 2026-12-25)

Pinned at archon-software-factory@97958297ad02; the lessons are in `docs/distillery/lessons/` (source `archon-software-factory`, status candidate, none decided).

- `landgate-approval-survives-landing-branch-moves`: landgate/scripts/ruling.ts#L5-L25 and #L90-L111 (a ruling covers a head only when the own diff is unchanged or only clean merges of the landing branch came in; void on rewrite; carried once per head), .shared/own-diff.ts#L1-L57 (same change = the lines added and removed against the landing branch are equal), catchup/catchup.yaml#L2-L9 (short path back to land when the own lines are unchanged).
- `land-policy-read-from-landing-branch-not-the-change`: .shared/scripts/policy.ts#L1-L12 states that a change can otherwise be judged by its own edit of the policy; land/land.yaml#L106-L111. Verified by reading these lines on 2026-12-25. This is the evidence for unknown (b) of this row.
- `land-gate-shadow-before-policy`: .shared/scripts/landing.ts#L26-L42 and .pack/pack.yaml#L80-L90 (shadow by default, policy mode opt-in, no policy named means ask).
- `combined-tree-check-in-throwaway-worktree-before-merge` and `merge-only-onto-the-base-that-was-checked`: .shared/scripts/combined.ts#L1-L24, land/scripts/merge.ts#L1-L8 and #L38-L51. Related to the row's question about which tree is judged, but a separate mechanism; decide it in this row's plan or open it apart.
- `hold-landing-while-branch-red-only-repair-lands`: land/scripts/hold.ts#L1-L8. Not copied (see Notes): listed only so the plan can say why.

Not independently confirmed: the agents that inventoried these areas reported the behaviour; only the policy-read, hold, merge-retry and combined-tree lines above were re-read by hand.
