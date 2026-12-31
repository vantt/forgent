# Phase 1: Doctrine

Capability: `docs:write`. No code. Criterion 7.

## Files

- `domains/coding/AGENTS.md`, "Pre-land verification": after a green verify run `fgos land`; do not merge the target "to
  be fresh". Merge and repeat steps 2 and 3 only on `land-base-overlap` or a conflict (reword step 4). A red that names no
  failing test: fix it first; to learn whether trunk has it too, run that one check in a clean checkout by hand.
- `domains/coding/skills/fgos-coding-delivering/SKILL.md`, "Land point": "sync `origin/<target>` before a land point"
  stays for the verify about to start; add that a target that moved after a green verify is no reason to sync again.
- New `domains/coding/skills/fgos-coding-delivering/references/verify-setup.md`, for any project: the keys
  (`verify.checks`, `moments`, `tests.*`, `release.gate.*`), neutral defaults, when to change each, one example for a
  Cargo project and one for a project with shell checks only. It names only keys the active release knows; phase 8 adds
  the new ones.
- Regenerate the skill projections with the project's `verify.regenerate.run`.

## Verify

`fgos coding test run --base <plan branch>` green.
