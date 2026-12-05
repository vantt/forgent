# Phase 4 report: agent shell rule unit

Stateful record, not an evergreen contract.

- Wrote `core/instructions/agent-shell-commands.md` (kind `procedure`, scope `repo`, frontmatter shape of `scratch-artifacts`).
- Names bash 3.2 as the pinned floor; says unpinned CLIs (Codex, agy, omp plain path) may run another interpreter and keeps the fallback note, per the trap report's finding.
- Not run: `npm run build:skills` and its instruction test; the write scope excludes regenerated files, so the rebuild is left to the land's regenerate step.
- Review fixes: bash 3.2 reworded as the floor to write for (fgOS pins only the Claude Code shell tool to the host bash); dropped the false "safe in any shell" claim (quoting is safe under bash and zsh, one item per line is portable); trap-check wording softened to "a trap check covers these CLIs".
