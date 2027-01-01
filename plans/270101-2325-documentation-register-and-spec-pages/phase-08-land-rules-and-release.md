# Phase 8: First land: the rules, then a release

Capability: `code:implement`. Decisions: KD-D4, D5, D11. Criteria 11, 12.

## Inputs

- The plan branch with phases 1 to 7 merged.

## Files

The footprint of row 8. No page in the new form is added in this phase.

## Steps

1. One test walks a whole change in a scratch project with the built host: two Areas, one page with two sections, two views. The change is approved (the catalog names it on the page) and edits one
   section; the closing check first names what is missing and then passes, and only the View on that section is marked. The same project with no component list still gets its catalog.
2. Update the documentation specs in their present form: the map with the catalog and the build order, the write door, doc checks, document identity, and admission for who approves an Area. State what
   is true now. Retire the sentence on `areas` in `documentation-system-design.md`. Write the changelog entry.
3. Set the date from which a plan needs `specImpact`: at least 7 days after this land.
4. Prove that the land is safe under the old release: the changed paths hold nothing under `docs/platform/areas/`, a `topics/` folder or `docs/views/`, and the active `fgos doc check --diff <base>` is
   clean on the branch.
5. Merge main, regenerate, run the pre-land verify, land, and raise `release-requested`.
6. Wait for the activation on **every** machine whose sessions commit to this repository (fg-server and fg-server2 on 2027-01-01). On each, `fgos doc catalog --json` must answer. Ask the supervisor for
   the answer of a machine you are not on. Write the answers to `reports/first-land.md`. Only then does phase 9 start.

## Verification

`cargo test -p fgos --test all doc_change_walk`; `fgos coding verify --base main --worktree <plan-branch worktree>` answers `passed`; the report holds one answer per machine.

## Rollback

Revert the land commit. No page depends on it yet.
