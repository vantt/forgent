# Phase 04: The word vision names only the product vision

Row: p-6ghv7ioeae. Capability: `docs:write`. Decisions: D1, D5 (vision is a level of the chain, owned by
`project-direction`).

## Inputs

- The row `plans/backlog/p-6ghv7ioeae-*.md`.
- `rg -l "packaging-distribution/vision\.md"` (nine files on `a07bdb6222`: `AGENTS.md`, `docs/reading-map.md`,
  `core/instructions/install-setup-doctor-gate.md`, `.fgos/instructions/effective/rules.json`,
  `docs/platform/vision.md`, `docs/platform/packaging-distribution/README.md`,
  `docs/platform/packaging-distribution/history/distribution-baseline.md`,
  `docs/platform/packaging-distribution/history/distribution-vision.md`,
  `docs/platform/agent-coordination/history/documentation-migration/source-inventory.md`).
- Convention rule `doc-roadmap-1` (`docs/platform/<area>/roadmap.md`).
- How the always-loaded instructions render: the commit that last changed
  `core/instructions/install-setup-doctor-gate.md` with `AGENTS.md` (`git log -- core/instructions/install-setup-doctor-gate.md`).

## Footprint

`docs/platform/packaging-distribution/**`, `docs/platform/vision.md`,
`docs/platform/agent-coordination/history/documentation-migration/source-inventory.md`,
`core/instructions/install-setup-doctor-gate.md`, `AGENTS.md`, `.fgos/instructions/effective/rules.json`,
`docs/reading-map.md`.

## Steps

1. `git mv docs/platform/packaging-distribution/vision.md docs/platform/packaging-distribution/roadmap.md`, retitle it
   as the component's direction or roadmap, and repoint every reference found by the `rg` above. History files keep
   their names; only their links change.
2. Edit the source unit `core/instructions/install-setup-doctor-gate.md`, then regenerate `AGENTS.md` and
   `.fgos/instructions/effective/rules.json` with the repo's render command, never by hand.
3. Check `rg -n "\bvision\b" docs/platform/packaging-distribution` leaves only words about the product vision or the
   history file names.

## Verify

`rg -l "packaging-distribution/vision\.md"` is empty outside `plans/`; the doc checks and `fgos coding test run --base
<branch point>` green.

## Rollback

Revert the phase commit.
