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

## Review fixes
- `rename.sh` and `close.sh`: added `# shellcheck source-path=SCRIPTDIR` above each `source=` directive so `shellcheck -x` resolves the sourced file relative to the script (SC1091 otherwise remained).
- CI: the shellcheck step now lives in its own job `shell-lint` (ubuntu-latest, no `needs`), not in `test`, so a lint failure no longer skips setup/install/download and no bogus failed `full-results` artifact is recorded.
- The step builds the file list into `files=$(git ls-files ...)` first (a git failure fails the step) and fails on an empty list.
- Dialect is picked by interpreter token: bash for `#!*/bash`, `#!*/bash *`, `#!*env bash*`, `#!*env -S bash*`; sh otherwise (same set as the node test).
- `test/repo/tracked-shell-scripts.test.mjs` refuses a shebang line ending in CR, naming the file; the interpreter regex ends in `[ \t]|$`, so a trailing `\r` is not accepted.
- `scripts/ci-external-consumer.sh`: the failure message text changed (host == "rust" now shows the quotes).

## Results
- `node --test test/repo/tracked-shell-scripts.test.mjs`: 1 test, pass.
- `cargo test -p fgos-process` (crate owning `heartbeat-grandchild.sh`): NOT RUN. The default target dir
  (`/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target`) is on a read-only filesystem here, and a retry with a
  different `CARGO_TARGET_DIR` was refused by the sandbox. The lead must run it.
- shellcheck: the lead ran 0.10.0 on the host and a reviewer ran 0.9.0 (the ubuntu-24.04 runner version); both clean after the source-path fix.

## Planted-failure proof
Per settled decision D3 the npm shebang test checks the shebang only. Its planted-failure proof is therefore a file with
no shebang or a zsh shebang (both fail; `#!/bin/sh` and `#!/usr/bin/env bash` pass). A planted `#!/bin/sh` file using `[[`
passes the shebang test and is caught by shellcheck (`--shell=sh`, SC3010, exit 1; verified by the lead on the host). The npm test's own planted-failure proof is a missing or zsh shebang.

## Follow-up
- The shellcheck SC1007 fix in the launcher's `launcher.sh` body (`a= b=` to `a='' b=''`) changed the launcher bytes, so `launcher::tests::the_bodies_are_the_bytes_the_earlier_module_wrote` failed against the pinned digest.
- Updated the `sh` digest in `packages/distribution/rust/tests/goldens/launcher-digests.json` to `9014030b32cb37ed6a012843f08b4766316c37f956a6781b20cb255e56258c35`, the value the test's own `digest()` computed. The `cmd` digest is unchanged and the test is unmodified. Only `launcher.rs` references the golden.
