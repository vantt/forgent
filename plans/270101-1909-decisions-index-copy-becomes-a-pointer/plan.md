---
contract: plan-v1
title: "The stale copy of the decisions index becomes a pointer to the live one"
status: draft
blockedBy: []
base: e4ede120194692704fba9136efd961f6460a7cac
footprint:
  - plans/270101-1909-decisions-index-copy-becomes-a-pointer/**
  - docs/knowledge/decisions-index/decision-record.md
  - docs/enduser-docs-index.json
source:
  - p-y4b2b4ghha
created: 2027-01-01
---

# The stale copy of the decisions index becomes a pointer to the live one

Mode: tiny

## Outcome

One decisions index remains, `docs/decisions/index.md`. The old copy at
`docs/knowledge/decisions-index/decision-record.md` holds no decision row any more, only a pointer to the live index,
and `docs/enduser-docs-index.json` no longer offers the copy as an answer (row `p-y4b2b4ghha`).

Facts read on `base`:

- The copy says `fgos decision-index` generates it. The verb writes only `docs/decisions/index.md`
  (`DECISION_INDEX` in `apps/fgos/src/wiring/knowledge_views.rs`), so the copy never changes with it.
- The copy has 37 decision rows, the live index 70. Every scope and timestamp of the copy is also in the live index, and
  so is every D-ADR number, so removing the rows loses no decision.
- `fgos docs-index` lists a page of `docs/knowledge/` only when its frontmatter has a `mode` naming a quadrant
  (`enumerate` in `packages/documentation/rust/src/knowledge/enduser_index.rs`). A pointer without `mode` leaves the
  index by the generator's own rule.
- The knowledge registry holds the page as the live document `decisions-index:decision-record`. `fgos knowledge status`
  fails (`doc-current-path-missing`) for a live document whose file is gone.
- Outside `plans/` and `docs/history/`, only `docs/enduser-docs-index.json` names the copy's path.

## Acceptance criteria

1. [core] `docs/knowledge/decisions-index/decision-record.md` has no table row, does not call itself generated, and links
   to `docs/decisions/index.md`. Check: the first two commands under Verify of the phase file.
2. [core] `docs/enduser-docs-index.json` has no entry whose `docPath` is the copy, still has the entry of
   `docs/decisions/index.md`, and no other `docPath` was added or removed. Check: the third command there.
3. [core] `docs/decisions/index.md` is unchanged, and the two index tests of `test/scripts/doc-health.test.mjs` pass.
   Check: the last three commands there.

## Non-goals

- Any change to `docs/decisions/index.md`, to `fgos decision-index` or `fgos docs-index`, or to the scope of a decision.
- Deleting the page or retiring its registry document (see Approach).
- The reports in `docs/history/` that mention the old page: they are history.
- A changelog entry: a user of fgOS sees no difference.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| pointer in place of the stale copy | `documentation` | survivor: docs/decisions/index.md; retired: the rows of docs/knowledge/decisions-index/decision-record.md; no new mechanism |

## Approach

Replace the body of the copy with a short pointer, drop `mode`, `framework` and `generated` from its frontmatter, and
regenerate the end-user index. The row allows either a pointer or retiring the page.

Rejected: deleting the file and running `fgos doc retire`. It leaves no file behind, but the registry write has no `allow`
row for any persona in `packages/session-host/contracts/head-permissions.v1.json`, so it would stop the run on an owner
question. Deleting the file without that write makes `fgos knowledge status` fail on a missing path, as it already does
for the page deleted in `beeca503de`.

Prior art: the copy came from the registry migration `4ee0e3a3c3`. `impact-analysis`: not used, since no symbol changes.

| Component | Risk | What proves it |
|---|---|---|
| the pointer page | low: the page stays in the index because a `mode` is left | criterion 2 |
| `docs/enduser-docs-index.json` | low: regenerating also brings unrelated drift | criterion 2 compares the whole set of paths |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Turn the copy into a pointer](phase-01-turn-the-copy-into-a-pointer.md) | - | `docs/knowledge/decisions-index/decision-record.md`, `docs/enduser-docs-index.json` | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base origin/main --worktree <path> | lead |
| land the plan branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase, because the page and the index generated from it must change together.

## Owner questions

None before the approval question.

## Risks and rollback

- Another plan that regenerates `docs/enduser-docs-index.json` can conflict at land; regenerate after merging the target.
- Rollback: revert the single land commit. Nothing outside the repository changes.
