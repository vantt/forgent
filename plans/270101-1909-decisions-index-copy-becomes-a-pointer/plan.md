---
contract: plan-v1
title: "The stale copy of the decisions index becomes a pointer to the live one"
status: running
blockedBy: []
lead: head:lead-forgent-270101-1909-decisi-4788e
host: fg-server2-jdp2bv
base: 868424e34fb640a4eddd7bf316ff66dac3d9b5fa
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
   `docs/decisions/index.md`, and no other `docPath` was added or removed. An other entry may differ only in
   `sourceCaptureId` or `aliases`, which the generator reads from the registry, and the closing report names each one.
   One more difference is allowed by the owner's answer to `q-wofdrc5x56`: the `title` of
   `docs/explanation/fgos-preflight-verb.md`, which the committed index had not followed since 2026-11-13.
   Check: the third command there.
3. [core] `docs/decisions/index.md` is unchanged, and the two index tests of `test/scripts/doc-health.test.mjs` pass.
   Check: the last three commands there, on the plan branch.

## Non-goals

- Any change to `docs/decisions/index.md`, to `fgos decision-index` or `fgos docs-index`, or to the scope of a decision.
- Deleting the page or retiring its registry document (see Approach).
- The registry alias that maps `docs/decisions/index.md` to the old page. It exists today and stays; a registry lookup
  of the live path still names the pointer page, which leads back to the live index.
- The reports in `docs/history/` that mention the old page: they are history.
- A changelog entry: a user of fgOS sees no difference.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| pointer in place of the stale copy | `documentation` | survivor: docs/decisions/index.md; retired: the rows of docs/knowledge/decisions-index/decision-record.md; no new mechanism |

## Approach

Replace the body of the copy with a short pointer, drop `mode`, `framework` and `generated` from its frontmatter, and
regenerate the end-user index. A worker edits the page; the lead regenerates the index on the plan branch, because the
default worker's command allow-list (`core/config-standard/runner.yaml`) has no `fgos docs-index`. The row allows either a pointer or retiring the page.

Rejected: deleting the file and running `fgos doc retire`. It leaves no file behind, but the registry write has no `allow`
row for any persona in `packages/session-host/contracts/head-permissions.v1.json`, so it would stop the run on an owner
question or fail on the read-only store. Deleting the file without that write makes `fgos knowledge status` fail on a missing path, as it already does
for the page deleted in `beeca503de`.

Prior art: the copy came from the registry migration `4ee0e3a3c3`. `impact-analysis`: not used, since no symbol changes.

| Component | Risk | What proves it |
|---|---|---|
| the pointer page | low: the page stays in the index because a `mode` is left | criterion 2 |
| `docs/enduser-docs-index.json` | low: regenerating also brings unrelated drift | criterion 2 compares whole entries |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Turn the copy into a pointer](phase-01-turn-the-copy-into-a-pointer.md) | - | `docs/knowledge/decisions-index/decision-record.md`, `docs/enduser-docs-index.json` | 1 | parked |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| regenerate the end-user index in the plan-branch worktree, after the phase is back | fgos docs-index | lead |
| commit it on the plan branch | fgos session save docs/enduser-docs-index.json --message <text> | lead |
| pre-land verify of the plan's own change | fgos coding verify --base origin/main --worktree <path> | lead |
| land the plan branch | fgos land <branch> | lead |

`fgos docs-index` has no row in the head permission table, so it is not forwarded: it runs in the lead's own sandbox,
where the plan-branch worktree is writable. `fgos can-i docs-index` answers `ask` all the same; file no question for it.

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase, because the page and the index generated from it must change together.

## Owner questions

`q-wofdrc5x56` (answered Approve, 2027-01-02): one title difference under criterion 2. None before the approval question. Another session (`forgent-claude-61`) asked by mail that this plan stay `draft` until
stage 3 of `261226-1826-allocator-ledger-and-board` opens, as a rehearsal; the approval question puts that timing to the
owner.

## Reality check

Reader: a fresh agent that did not write the plan, on 2027-01-01, given the plan, the row and the repository.
Worst case: the regeneration step fails in the lead's sandbox and the run stops before the land, or regenerating also
changes the source or aliases of other entries; one revert undoes everything. The plan has no formula or threshold.
Not checked: `fgos docs-index` was not run against the real registry, so drift in other entries is unmeasured; no real
worker or lead seat was tried, so who can run what is read from code; `fgos coding test run` and `fgos coding verify`
were not run.

| finding | disposition |
|---|---|
| The default worker may not run `fgos docs-index` (high) | accepted: the lead runs it on the plan branch; the worker edits only the page |
| Criterion 2 compared paths only, while the generator also rewrites `sourceCaptureId` and `aliases` | accepted: whole entries are compared and every other difference is reported |
| `test/scripts/doc-health.test.mjs` needs a built host that a fresh worktree may lack | accepted: the command sets `FGOS_HOST_BIN` |
| `fgos doc check` covers no page of `docs/knowledge/` | accepted: replaced by a test that the link target exists |
| The first check missed the HTML comment that calls the page generated | accepted: the pattern names it |
| The reason for rejecting `fgos doc retire` was imprecise | accepted: reworded |
| The registry keeps the live path as an alias of the old page | deferred: recorded under Non-goals |

## Risks and rollback

- Another plan that regenerates `docs/enduser-docs-index.json` can conflict at land; regenerate after merging the target.
- Rollback: revert the single land commit. Nothing outside the repository changes.
