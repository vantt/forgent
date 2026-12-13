---
id: p-dq4ua57vap
title: Clean up the 1788 pre-existing citation-format violations grandfathered into…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Clean up the 1788 pre-existing citation-format violations grandfathered into check-decision-citation-drift's baseline

check-decision-citation-drift.mjs (tsk-37i) ratchets against a checked-in baseline: it only blocks NEW citation-format violations, never the pre-existing backlog. That backlog currently sits at 1788 real findings across 73 files (checked live, scripts/check-decision-citation-drift.baseline.json), grown from 1645 at the point this backlog was first named -- the growth is legitimate (tsk-1lv-4's grandfathered ADR-narrative migration, explained per-commit, not silent drift), but the underlying count of unfixed violations never went down. No work item has ever owned actually fixing this content; only the baseline's own bookkeeping has been kept honest.

Real breakdown, checked live today:
- d-local-outside-home: 1418 (79%) -- a D-local id (D<n>) cited outside its own home CONTEXT.md. Per decision 0017's own locked rule, the only correct fix is inlining the actual decision content at the citing location and deleting the id -- this is NOT mechanical; each one needs a real read of what that D-id said and a real rewrite, one at a time.
- bare-citation: 370 (21%) -- an ADR<n>/RUL<n> cited with no one-line gloss. Fix: add "<ID> (<one-line gloss>)" -- also needs real understanding of what the id means, but a shorter fix per occurrence than d-local inlining.
- dead-framing: 0 today -- the supersession-acknowledgment check currently has nothing to find against (docs/decisions/*.md is down to 2 real files post tsk-1lv-4's retirement, most of the corpus it used to check against no longer exists as frontmatter-bearing files). Not part of this item's real scope.

Concentration, checked live: the top 2 files alone (docs/specs/work-state.md: 425, docs/specs/runner.md: 412) account for 47% of the total. Top 10 files account for the large majority. Long tail across the remaining ~60 files.

Goal: real content fixed, not the baseline re-stamped to hide it. Given the scale (1788 real occurrences requiring individual human/agent judgment, not a mechanical sweep), this item's own planning stage should very likely split into per-file or per-kind children rather than attempt a single monolithic fix -- explicitly NOT scoped to "fix everything in one pass." A reasonable first slice: the top 2-3 files (already ~55% of the total) as a proof-of-approach batch, with the rest planned as follow-on children once that slice's real fix pattern (and how long each occurrence actually takes) is known from real work, not estimated in advance.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2yu
old status: blocked
kind: bug
deps: tsk-37i, tsk-1lv
refs: none
