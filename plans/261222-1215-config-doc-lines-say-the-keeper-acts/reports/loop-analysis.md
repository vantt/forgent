# Why the doc lines could not simply be changed, and the order that works

The commit hook (`.githooks/pre-commit`, `configCheckRefusal`) runs `fgos config check` of the ACTIVE release whenever `.fgos/config.yaml` is staged, and refuses on a `fail` finding that names the project file. The `config-doc-drift` finding compares each `@fgos:doc` line of the project file with the standard bundled in the host that runs the check. The repo test `test/config/committed-config-render.test.mjs` runs the same row against the standard of the working tree (through the native addon).

| order | hook (installed standard) | repo test (tree standard) |
|---|---|---|
| change standard and project copy together | `config-doc-drift` fail: the project line differs from the installed (old) wording | clean |
| change the standard only | not run (config file not staged) | `config-doc-drift` fail: the project line differs from the tree wording |
| change the standard and leave the two lines out of the project copy (this plan) | only `config-comment-missing-doc` warn (measured, both hosts) | clean (`rows: ['config-doc-drift']` reports no differing line) |

Measured on a worktree of origin/main with the new wording: installed host `{missing-doc: 2, other warnings}`, tree host the same, no `fail`. `fgos config refresh-docs` on the tree host re-adds both lines (changed: 2) with the new wording.

So there is no loop: after this change lands, the next active release carries the new wording and `fgos config refresh-docs` restores the two project lines in one commit that the hook then accepts (installed standard equals the project line). If that step is delayed, the cost is two warnings.
