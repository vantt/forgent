# Phase 1: Page kinds and the catalog, pure

Capability: `code:implement`. Decisions: KD-D5, D6, D11, D14, D15, D22, D24 to D27. Criteria 1, 2, 13, 14.

## Inputs

- `plan.md`, Approach 1 to 4 and 6; the discussion §6.
- `packages/documentation/rust/src/doc_checks/markdown.rs` (`list_headings`, `heading_anchor`, `clickable`, `local_destination`): reuse, do not write a second Markdown reader.
- `packages/documentation/rust/src/doc_checks/mod.rs` (`DocTree`): the port the catalog reads pages through.
- `packages/yaml-doc/rust`: the one YAML frontmatter reader.

## Files

The footprint of row 1. New module `catalog/` with `page.rs`, `build.rs`, `digest.rs`, `impact.rs`, `area.rs`, `mod.rs`.

## Steps

1. Write the three contracts. `page-kinds.v1.json`: per kind, required and optional keys, required headings, the word range 1,500 to 4,000 as advice, and `lostWords: 200`. `spec-impact.v1.json`: the
   rows of Approach 4. `component-list.v1.json`: `{components: [{id, parent, spec, paths}]}`. Give each a row in `contracts.yaml`, and the folder `catalog/` to `documentation` in `components.yaml`. Embed them; code holds no second copy of a key name list.
2. The population is every Markdown file under `docs/` outside the excluded folders, in an fgOS checkout too. `DocTree::files` gives only `docs/platform` there, so add a method for all of `docs/`. In
   `profile.rs`, `topics/` and `areas/` answer `current-truth`, and `areas` is no area value. `page.rs`: read a page's frontmatter into one of four typed kinds. A page with no `page` key is not a page of the catalog, never an error.
3. `digest.rs`: the digest of one section. It includes sub-sections; it leaves out the heading line, runs of white space, link targets and backticked repository paths with their section marks.
4. `build.rs`: `build(tree, components, changes) -> Catalog`. `components` and `changes` are ports whose answer may be "unreadable, because": the catalog is then `partial` and names it. Findings as
   in Approach 2. A question is equal after folding case, accents, punctuation and white space; a near one (four fifths of its words shared) is a warning.
5. The page of a component is the page that carries its id, else the `spec` of the component list. A child component appears under its parent. A component may share a page in this plan; say so in the answer, not as a finding.
6. Changes: from `specImpact`; for a plan without it, from `footprint` entries that name a catalog page exactly or by a glob. Draft plans are left out (KD-D5).
7. `impact.rs`: judge declared rows against the changed paths and the commits named in `landed`. Three answers per row: done, missing, cannot judge.
8. `area.rs`: compute the edits of add, remove and move as new page texts, with the list of what is affected. Keep comments and order of the frontmatter (`write_frontmatter`).

## Verification

`cargo check -p fgos-documentation --all-targets`, `cargo clippy -p fgos-documentation --all-targets`, `cargo test -p fgos-documentation`, then `fgos coding test run --base <branch point>`.
Cases that must exist: no Area at all; Areas with `documents` only; a component in two Areas; a section changed beside one that did not; a moved page with equal text (no mark); an unreadable
component list; a move that stopped half way and is run again; `{effect: none, why}` without a component; a View outside `docs/platform` in a tree that holds `governance.md`; locate
returning a topic page as `current-truth`. Also `cargo test -p fgos-coding authority_model_checks`.

## Rollback

Remove the module and the three contracts; nothing calls them yet.
