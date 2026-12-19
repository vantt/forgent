# Phase 4: Reduce component-boundary.md and architecture-map.md to their own content

Row p-xtgvunuvxy. Capability: `docs:write`. This phase touches only documentation, and its files are disjoint from
phases 1 and 2.

## What is already met (checked 2026-12-19 on main at d61a2fb0fc)

- **Summaries.** The `summary` field exists (plan `261127-1247-component-authority-layerings`, `done`), and all 54
  components in `packages/component-authority/model/components.yaml` carry one. The row's "about 70 rows need a
  one-line text" is met. The documents already read it through the generated blocks.
- **Layering layout.** `architecture-map.md` §3 holds the generated block
  `architecture-map-layerings`, rendered from `layers.yaml` by `fgos coding authority render`
  (`domains/coding/rust/src/authority/render.rs`).

So the remaining work is the reduction. `component-boundary.md` is 1237 lines, and lines 160-1232 are
"component-boundary-advisory source carriage". That is a verbatim copy of an old advisory whose own header says
"Canonical for: nothing; architectural advisory only". `architecture-map.md` is 1263 lines, and lines 266-1263 are
"Architecture-map source carriage". Inside that carriage sit the generated `architecture-map-components` and
`architecture-map-contracts` blocks (lines 581-640 and 674-863).

## Inputs

- `fgos backlog show p-xtgvunuvxy --json` (Done when).
- `plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md` §4 row 26 (CAS-D25: the
  advisory part of `component-boundary.md` overlaps `owns`, and §3 of `architecture-map.md` overlaps the layerings).
- The existing pattern for moved provenance: `docs/platform/system-architecture/history/component-boundary-source-carriage.md`,
  which `component-boundary.md` "Historical source carriage" points at.
- The documentation write door: `fgos doc locate`, `fgos doc retire`, `fgos doc supersede` (rule
  `documentation-door`).

## Files this phase may write

- `docs/platform/component-boundary.md`
- `docs/platform/architecture-map.md`
- `docs/platform/system-architecture/history/` (snapshot files for the moved carriage)
- Repoint links only, in the files that link into an anchor of either document:
  `docs/knowledge/decisions-index/decision-record.md`, `docs/platform/README.md`,
  `docs/platform/holder-lock/spec.md`, `docs/platform/host-invocation-routing/README.md`,
  `docs/platform/host-invocation-routing/verification/source-preservation-audit.md`,
  `docs/platform/packaging-distribution/spec.md`, `docs/platform/process/spec.md`, `docs/platform/runner/README.md`,
  `docs/platform/run-supervisor/spec.md`, `docs/platform/ui-spec/README.md`.

## Steps

1. Before editing, record the inbound links. Run `git grep -n -e 'component-boundary\.md' -e 'architecture-map\.md' --
   ':!plans' ':!*.jsonl'` and save the list of anchors other files point at in `reports/phase-04-inbound-links.md`.
2. **component-boundary.md.** Keep §1-§6 and the generated block `component-boundary`. Move the "advisory source
   carriage" section verbatim into a new snapshot `docs/platform/system-architecture/history/component-boundary-advisory-carriage.md`,
   with the same provenance line, and leave one pointer line where it was, in the same form as "Historical source
   carriage". Merge the two carriage pointers into one "Provenance" section. Update §2's table, which still names the
   advisory as a current source. Fix the `Related` header line that points at `#fgos-component-boundary-advisory`.
3. **architecture-map.md.** Keep §1-§5 and all three generated blocks. Move the two generated registry blocks
   (components, contracts) out of the carriage into their own numbered sections. Keep the marker comments exactly,
   because `render` finds a block by its marker in this file. Move the rest of the carriage verbatim to
   `docs/platform/system-architecture/history/architecture-map-carriage.md`, and leave one pointer. §2 "Reading Model"
   and §3 must not repeat text the layerings block already renders. Where they do, keep the generated block and
   delete the hand-written copy.
4. **Duplicate tables.** Where both documents carry the same table (a component or contract list), keep the generated
   one and delete the copy.
5. **Live facts.** The carriage is provenance by its own header, so this phase moves it and does not rewrite it. If a
   carried passage states a fact that is live today and that the owning component's `spec` (the model row's `spec`
   field) does not hold, the phase does not edit that spec. It lists the passage, the component and the spec in
   `reports/phase-04-live-facts.md` as named debt (criterion 9 is `[debt-ok]`).
6. Repoint every inbound link from step 1 whose anchor moved, either to the snapshot or to the kept section. Then
   run `fgos coding authority render --check`, which must report no drift in the generated blocks.
7. Register the two snapshots, and record the reduction, through the documentation write door (`fgos doc locate`
   first. Then `fgos doc register` for each snapshot, or `fgos doc supersede` if the door says the carriage unit is
   superseded by the snapshot).

## Verify

- `fgos coding authority render --check` is clean.
- Every anchor in `reports/phase-04-inbound-links.md` resolves: a script in the phase report reads each `file#anchor`
  and finds the heading. Its output is kept in the report.
- `wc -l` of both documents is recorded before and after.

## Rollback

All writes are documentation and are restored by reverting the phase commit. The moved text is verbatim, so nothing
is lost.
