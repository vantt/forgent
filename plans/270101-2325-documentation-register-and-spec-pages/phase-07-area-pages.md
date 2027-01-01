# Phase 7: The 11 Area pages

Capability: `docs:write`. Decisions: KD-D13, D22, D24, D25, D26. Criteria 1, 13.

## Inputs

- `plan.md`, "Where each top-level component goes". It is approved by the owner: do not rearrange it.
- The Area template of phase 5 and the questions of the discussion §3, rounds 44 to 47.
- `packages/component-authority/model/components.yaml`: `meaning` and `spec` of each row.

## Files

The footprint of row 7. `docs/platform/README.md` has a generated block: edit outside it only.

## Steps

1. Write the 11 pages through the write door: what the Area takes care of, its components, how they connect. Short: a page an agent reads in one go. Title as the owner named it, text in English.
   Facts come from the component specs; do not repeat them, link to them.
2. Each page's question is one sentence a reader would ask. The owner of each is the owner of the project.
3. List every component of the table, with its page while it has the old header, and the documents with no component.
4. Reading map and platform README: "find something" now starts at the Areas and `fgos doc catalog`.

## Verification

From the working tree: `npm run fgos:dev -- doc catalog --json` shows 11 Areas, 53 components each in exactly one, no orphan among the new pages, and no duplicate question; `fgos doc check` is clean on the changed files.

## Rollback

Revert the phase commit.
