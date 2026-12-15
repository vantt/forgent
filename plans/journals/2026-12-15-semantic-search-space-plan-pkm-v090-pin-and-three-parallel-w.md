---
title: "Semantic search space plan: pkm v0.9.0 pin and three parallel waves"
date: 2026-12-15
summary: "Plan 261210-1810 redrawn from six serial waves to three, pinned to pkm v0.9.0, red-teamed by four reviewers"
---

# Semantic search space plan: pkm v0.9.0 pin and three parallel waves

## What happened

- Plan `plans/261210-1810-semantic-search-space/` was updated on the owner's order: pin the newest pkm tag with per-entry units (`v0.9.0`, commit `8a4cefd1`) and let as many phases as possible run at once.
- Waves went from six serial ones to three: wave 1 runs phases 1, 2, 8, 9; wave 2 runs 3, 4, 5, 7; wave 3 is phase 6 (integration, one land from an integration branch).
- Four red-team reviewers raised 37 findings, 21 after merging duplicates; 20 were applied, 1 (model source key scope) is proposed as its own row.

## Decision

- Phase 2 and phase 6 are the only writers of `Cargo.lock` and the shared manifests; phases 3 and 4 remove pkm from code only.
- The plan lands once from an integration branch, so main never holds a half-moved state.
- Phase 2 was split: model rows became phase 8, the spec phase 9.
- The `authority` space covers component rows only and waits with a bound on a thread worker.

## What bit us

- Confined units build offline and the `v0.9.0` commit is not in the cargo cache: a host step outside confinement must pin, commit `Cargo.lock` and fetch first.
- The recall gate runs over the documents of commit `977e3f9e` with two gold files, not a live `docs/`.
- `fgos can-i` is not served by the activated release; `fgos friction record` refused subject `plan:261210-1810-semantic-search-space` as badly formed, so that friction is recorded here only.

## Next steps

- Owner reviews the draft and sets `ready`.
- Settle the order against plan `261215-1236-coding-pack-and-authority`, which renames `fgos authority` and moves the component-authority crate.
- First action of a run: host step "pin and cache".

> Historical work record — not durable authority. Prefer docs/specs/ADRs for current decisions.
