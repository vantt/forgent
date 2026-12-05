# Phase 4 report: agent shell rule unit

Stateful record, not an evergreen contract.

- Wrote `core/instructions/agent-shell-commands.md` (kind `procedure`, scope `repo`, frontmatter shape of `scratch-artifacts`).
- Names bash 3.2 as the pinned floor; says unpinned CLIs (Codex, agy, omp plain path) may run another interpreter and keeps the fallback note, per the trap report's finding.
- Not run: `npm run build:skills` and its instruction test; the write scope excludes regenerated files, so the rebuild is left to the land's regenerate step.
