# Phase 15: Spec, decision record, changelog

Status: done (landed 9909bb1545). Capability: code:implement. Decisions: D24-D36, criterion 7, L5 question 6, documentation write door; D2 of ds-aj3jnoasai.

## Inputs
- `plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md` §4 (D9-D36) and §6 in full.
- `docs/platform/work-state/spec.md` (still Work's 11 statuses), `docs/platform/system-overview/spec.md` (shared entity "Work item"), `docs/platform/governance.md#decision-scope-to-holder-table`.
- D-ADR0082 §1, §6 in `docs/platform/runner/decisions/h-36d872fbb0e5.md` (read only: superseded, never edited).

## Footprint
- `docs/platform/work-state/**`, `docs/platform/system-overview/spec.md`, `docs/decisions/index.md`, `docs/reading-map.md`, `docs/platform/supervision/spec.md`, `docs/platform/event-store/spec.md`
- `changelog.d/261205-work-item-record.md`

## Steps
1. Locate each claim's unit with `fgos doc locate` and grow it (documentation write door); create no new document.
2. Rewrite `work-state/spec.md` for the `work-item` record: facts in the Event Store, the door and its verbs, the view and queries, the render and reverse load, goals; the three-layer status model with D9's wording kept verbatim, the root stage list, the transition table of §6 3.9 (criterion 7).
3. Mint the decision number (host step `fgos identity mint d-adr --json`; it asks the owner today, so only this step waits) and write the record in the spec's "Lịch sử quyết định": it supersedes D-ADR0082 §1 and §6 for structured facts only (prose stays file truth) and, by D2, items 1 (the index and frontmatter are renders), 5 (a plan turning done closes its rows by event), 6 (portfolio facts are store events, not git history) and 7 (the claim is the create-only claim ref, not the land push under the slot).
3a. (D2) `docs/platform/supervision/spec.md` (admission, planner claim, `held-other-machine`) and `docs/platform/event-store/spec.md` §2 ("Claims and leases are runtime state": name the claim ref as that runtime state's cross-machine exclusion): grow the units `fgos doc locate` returns.
4. Update the system overview's "Work item" entity to point at the record.
5. Regenerate `docs/decisions/index.md` with `fgos decision-index`; update `docs/reading-map.md` for `packages/work-item/`.
6. Write `changelog.d/261205-work-item-record.md`: the new verbs, no commit per fact write, `backlog add` without a commit, plan and discussion status through the door, the claim ref, the archive folder.

## Verify
`fgos decision-index --check` (or the repo's doc-health test, `node --test test/scripts/doc-health.test.mjs`) passes; the spec names every layer-a status and every row of the transition table.

## Rollback
`git revert` the phase commit; a minted number left unused is given back with `fgos identity mint d-adr --release <n>` while it is still the tip.
