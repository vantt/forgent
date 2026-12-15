# Closing report: the regenerateChain doc line matches its standard

Status: done, closed at land on the supervisor's order of 2026-12-15 17:58. CI had not confirmed the test at close.

## What landed

Commit dbd379398b, on main, replaces one `@fgos:doc` line of `.fgos/config.yaml`, above
`runner.confinement.regenerateChain`. No value and no `@fgos:why` line changed. The diff equals `config-doc-line.patch`
beside this file. The supervisor landed it with `land --paths` from the main checkout, because the phase worktree does
not carry the config file. The phase branch holds no commit, and no unit or review ran on the change.

## Evidence per criterion

1. Render test passes in CI on main: not observed. CI run 49522900674 on 7367e91af1, which contains the fix, was still
   pending at close. The test cannot run in the lead's checkout (`git-addon-not-shipped`). What the lead checked: the
   diff is that one doc line, and its new text is the text of `core/config-standard/runner.yaml`.
2. Land gate: green, as reported by the supervisor for its own land; the lead did not see that ticket. The test file was
   not named in a lead's `fgos land --test`.

`fgos config check`: the supervisor reports `ok: true` on the new host. In the lead's session the same verb answers
`ok: false` (exit 65) with two failures, `config-global-permissions` (expected 700, found 755) and
`config-machine-files` (token-missing). Both concern machine files, not the project config, and may come from the lead's
sandbox. Neither run reports a doc line finding on `.fgos/config.yaml`.

## Follow-up

- Read `test/config/committed-config-render.test.mjs` in CI run 49522900674, or in the next main run if that one is
  replaced. If it is still red, the row's problem is not solved and needs reopening. Owner: supervisor.
- The worktree `forgent-worktrees/261215-1738-fast-p-ul4fzg7m7f-p01` (branch `fast-p-ul4fzg7m7f/p01`, tip 37e310066e,
  already on main, clean) is superseded and can be removed by the supervisor.
- Question q-gvjfrlff5j is no longer needed; its asker, the supervisor, cancels it.
