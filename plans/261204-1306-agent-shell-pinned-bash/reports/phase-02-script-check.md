# Phase 2 report: tracked scripts name their shell

Status: DONE_WITH_CONCERNS

## Done
- Owner of repo-file rules: none existed (`test/githooks/`, `test/architecture.test.mjs` own other rules), so the new
  `test/repo/tracked-shell-scripts.test.mjs` was created. It passes (`node scripts/run-tests.mjs test/repo/tracked-shell-scripts.test.mjs`).
- Added `#!/usr/bin/env bash` to `scripts/fgos-shell-integration.sh` and `plugins/fgOS/skills/terminal/terminal-port.sh`.
  `plugins/fgOS/skills/terminal/*` is tracked directly (no generator source found by `git ls-files`).
- CI: one step in the single non-matrix ubuntu `test` job of `.github/workflows/ci.yml` runs `shellcheck --shell=<bash|sh>`
  on `git ls-files '*.sh'` minus docs/ and plans/, dialect from each shebang; no skip switch.

## Not done
- Local shellcheck run: not installed, and downloading the static binary was refused by the sandbox (network approval
  unavailable). Findings in the 25 scripts are therefore NOT yet fixed or even known. Needs a run where shellcheck exists.
- Planted-file proof: the shebang test accepts `#!/bin/sh` (sh is allowed), so a `#!/bin/sh` file using `[[` does NOT
  fail the shebang test; only shellcheck (`--shell=sh`, SC3010) is expected to fail it. This conflicts with the plan's
  "fails both" wording. Verified by regex check: `#!/bin/sh` and `#!/usr/bin/env bash` pass; `#!/usr/bin/env zsh`,
  `#!/usr/bin/fish` and a missing shebang fail. The shellcheck failure on the planted file is unverified.
