# Work type at intake, docs

## Inputs
`core/skills/fgos-clarifying/SKILL.md`, `docs/platform/workflow/spec.md`, `changelog.d/README.md`.

## Footprint
`core/skills/fgos-clarifying/**`, the generated skill copies, `docs/platform/workflow/spec.md`, the changelog fragment.

## Steps
1. In the intake skill, judge bug or feature from the submitted text and put `workType: bug` in the `backlog add` input. When unsure, omit it.
2. Note that the field reaches a running intake only after a release that carries it is activated.
3. Regenerate the skill copies; update the workflow spec; add the changelog fragment.

## Verify
`fgos coding test run --base <branch point>` is green.

## Rollback
Revert the phase commit.
