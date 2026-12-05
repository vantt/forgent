# Phase 2 report: tracked scripts name their shell

Status: DONE_WITH_CONCERNS

## Done
- Owner of repo-file rules: none existed (`test/githooks/`, `test/architecture.test.mjs` own other rules), so the new
  `test/repo/tracked-shell-scripts.test.mjs` was created. It passes (`node scripts/run-tests.mjs test/repo/tracked-shell-scripts.test.mjs`).
- Added `#!/usr/bin/env bash` to `scripts/fgos-shell-integration.sh` and `plugins/fgOS/skills/terminal/terminal-port.sh`.
  `plugins/fgOS/skills/terminal/*` is tracked directly (no generator source found by `git ls-files`).
- CI: one step in the single non-matrix ubuntu `test` job of `.github/workflows/ci.yml` runs `shellcheck --shell=<bash|sh>`
  on `git ls-files '*.sh'` minus docs/ and plans/, dialect from each shebang; no skip switch.

## Shellcheck findings fixed (findings supplied by the lead from shellcheck 0.10.0 on the host)
shellcheck is not installed in this sandbox, so the lead re-verifies on the host after this run.
CI call is now `shellcheck -x --shell=<dialect>` so sourced files are followed.

Fixed in place, behaviour unchanged:
- `packages/distribution/rust/src/launcher.sh`: `a= b=` assignments written as `a='' b=''` (SC1007).
- `scripts/git/e1-power-cut.sh`: `mark done` quoted as `mark "done"` (SC1010).
- `scripts/git/p-release-checks.sh`: `cd "$CHECKOUT" || exit 1` (SC2164).
- `scripts/ci-external-consumer.sh`: inner quotes in the failure message escaped as `\"rust\"` (SC2140; the message now shows the quotes).
- `plugins/fgOS/skills/terminal-close/close.sh`, `plugins/fgOS/skills/terminal/rename.sh`: `# shellcheck source=` directives (SC1091).

Inline `# shellcheck disable=` (each directly above the line, with its reason):
- SC2015 (A && B || C): `install.sh` (--version check), `scripts/ci-external-consumer.sh` (workflow status, fallback `|| true` must cover a failed cd),
  `scripts/event-store/power-loss.sh`, `scripts/git/e1-power-cut.sh` (two), `scripts/git/p-release-checks.sh`, `scripts/git/p-space.sh`:
  the C branch is `die`/`exit` and must run when either test fails.
- SC2086: `install.sh` (curl/wget calls, four sites): the `*_ARGS` variables hold several words and must split.
- SC2016: `packages/process/rust/tests/fixtures/heartbeat-grandchild.sh` (`$1` expands in the inner shell),
  `scripts/ci-external-consumer.sh` (three `node -e` sources are literal JavaScript), `scripts/git/e1-power-cut.sh` and
  `scripts/git/p-space.sh` (the sudo hint prints a literal `$PATH`).
- SC2317: `scripts/ci-external-consumer.sh` and `scripts/git/p-space.sh`: `cleanup` runs indirectly through the EXIT trap.
- SC2153: `scripts/event-store/power-loss.sh`: `SUDO_GID` is set by sudo, like `SUDO_UID`.

## Planted-failure proof
Per settled decision D3 the npm shebang test checks the shebang only. Its planted-failure proof is therefore a file with
no shebang or a zsh shebang (both fail; `#!/bin/sh` and `#!/usr/bin/env bash` pass). A planted `#!/bin/sh` file using `[[`
passes the shebang test and is caught by shellcheck (`--shell=sh`, SC3010) in CI. The shellcheck catch is not run locally.
