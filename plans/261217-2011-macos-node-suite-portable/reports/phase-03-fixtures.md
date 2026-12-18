# Phase 3 report: fixtures that assumed Linux

## Changes made
- `test/helpers/tar-rename.mjs`: added `tarRenameArgs(from, to)` which probes `tar --version` via `spawnSync` and returns `['--transform=s,^<from>$,<to>,']` for GNU tar or `['-s', ',^<from>$,<to>,']` for bsdtar/libarchive.
- `test/install/install-ps1.test.mjs`: replaced `--transform=s,^stray$,../stray,` with `...tarRenameArgs('stray', '../stray')` while keeping `-P`.
- `test/install/install-sh.test.mjs`: replaced `{ transform }` / `--transform=...` in `writeFixtureTar` and `makeMirror` with `{ rename }` calling `tarRenameArgs(...rename)` while keeping `-P`.
- `test/git/inspect.test.mjs`: excluded the non-UTF-8 `0xff` byte from `name` on `process.platform === 'darwin'` (keeping newline, tab, and glob characters, and leaving Linux and Windows names unchanged), with a comment explaining that APFS refuses non-UTF-8 names with `EILSEQ`.
- `test/scripts/fgos-shell-integration.test.mjs`: gave the child in `fgos prints a clear error when no activation answers and no PATH install exists` a `HOME` inside a dedicated temp directory (`tempHome`) cleaned up in `finally`.
- `test/scripts/test-dep-recorder.test.mjs`: changed the out-of-root read in `x.test.mjs` from `/etc/hostname` to `/etc/hosts` (present on both Linux and macOS); the existing `deps.every((d) => !d.startsWith('/') && !d.startsWith('..'))` assertion still verifies nothing outside the root is recorded.

## Verification results
- `node scripts/run-tests.mjs test/git/inspect.test.mjs test/install/install-ps1.test.mjs test/install/install-sh.test.mjs test/scripts/fgos-shell-integration.test.mjs test/scripts/test-dep-recorder.test.mjs`: **PASS** (exit 0).
  - Direct `node --test` on the 4 non-addon files: 44/44 passed (`install.ps1 e2e installer suite` skipped on Linux because `pwsh` is not installed, matching baseline behavior).
  - `test/git/inspect.test.mjs` passed under `node scripts/run-tests.mjs`.
- `grep -rn -e '--transform' test/install`: **PASS** (0 matches).
- `bsdtar` availability: **not installed** on this Linux host (`bsdtar: command not found`; `/usr/bin/tar` is `tar (GNU tar) 1.35`). Therefore the install tests could not be executed against a real `bsdtar` binary on this host. A `node` probe with a temporary `tar` stub printing `bsdtar 3.5.3 - libarchive 3.5.3 zlib/1.2.12` verified that `tarRenameArgs('stray', '../stray')` returns `['-s', ',^stray$,../stray,']` and `tarRenameArgs('stray', '/tmp/stray')` returns `['-s', ',^stray$,/tmp/stray,']`. Live macOS proof remains acceptance criterion 7.
- `fgos coding test run --base 9035753703f0709dcc1d4d7a9c3b806873a5c0f5`: selected 20 of 183 tests (19 run now, `test/scripts/run-tests.test.mjs` deferred to the full run) and exited 1:
  - Running each of the 19 selected files individually with `node scripts/run-tests.mjs`: **18 passed**, including all 5 Phase 3 files (`inspect.test.mjs`, `install-ps1.test.mjs`, `install-sh.test.mjs`, `fgos-shell-integration.test.mjs`, `test-dep-recorder.test.mjs`), `architecture.test.mjs`, `doc-health.test.mjs`, `test-shards.test.mjs`, `yaml.test.mjs`, and others.
  - **1 pre-existing unrelated failure**: `test/config/verify-regenerate-formats-rust.test.mjs` (selected only because it was not in the dependency map) failed at module load with `TypeError: Cannot destructure property 'regenerate' of 'config.verify' as it is undefined.`.
  - `fgos coding test run` also logged `coding test: run metrics not written: /home/vantt/projects/forgent/.fgos/runtime/test-affected-runs.jsonl: Read-only file system (os error 30)` due to the read-only mount on the main checkout inside this confinement sandbox.
