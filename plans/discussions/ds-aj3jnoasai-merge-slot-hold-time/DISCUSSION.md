---
id: ds-aj3jnoasai
title: "Cut the time a land holds the merge slot, so a small doc or config land is not stuck behind a slow one"
status: open
source:
  - p-522xoxmaqm
created: 2026-12-07
---

discussion: open

## 1. Trạng thái hiện tại

Opened by the secretary at the owner's word (2026-12-07 11:3x): "merge slot thì cần phải thảo luận". Nothing is decided yet.

The owner's question: why does a small doc or config land get stuck behind the merge slot, and can the contact time of the landing door be cut to the minimum, for example by resyncing to the own branch and testing there first, then landing.

What is known (from the supervision spec "lead to land", not re-verified in code): the slot is held across fetch, prepare, gates, regenerate and commit. In this session a paths land was refused at the backlog index step with `git-timeout` while the slot was held, and a `backlog add` was refused `merge-slot-busy` twice.

Options already put to the owner, for the shaper to scout and test against the code (none chosen):

1. Heavy work outside the slot: gates run on the own branch rebased on the newest tip; the slot is taken only to check the tip did not move and to fast-forward. A moved tip means rebase and rerun, or rerun only on footprint overlap.
2. Doc, plan and config lands skip heavy gates through `land.gates` `when` globs.
3. Fewer commits to main (rule writes-to-main).
4. Wait for the slot instead of refusing (`p-yiowsownsw`).

Trade-offs named so far: reruns under contention; two changes that are green alone and break together, so gates must run on the rebased tip.

Related rows to reconcile: `p-yiowsownsw`, `p-vyzy7isj3z`, speed plan phase 17 (landed), and the six-blockage plan row `p-izacbgl3ou`.

## 2. Câu hỏi mở

- What does the slot still have to cover, and what can move out of it without breaking the "one land at a time" guarantee?
- How is a moved tip handled, and what does it cost at about 13-21 commits an hour?
- Which lands may skip heavy gates, and who decides the globs?

## 4. Quyết định đã chốt

None yet.
