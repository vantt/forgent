# Phase 3: fixtures that assumed Linux

## Inputs
[The baseline](reports/planner-261217-2011-macos-failure-baseline.md), section "fixture (phase 3)", and the test files.

## Files it may write
`test/helpers/tar-rename.mjs`, `test/git/inspect.test.mjs`, `test/install/install-ps1.test.mjs`,
`test/install/install-sh.test.mjs`, `test/scripts/fgos-shell-integration.test.mjs`,
`test/scripts/test-dep-recorder.test.mjs`.

## Steps
1. `tar-rename.mjs`: one function `tarRenameArgs(from, to)` that returns the arguments which store member `from` as
   `to`. GNU tar takes `--transform=s,^from$,to,`; bsdtar takes `-s` and `,^from$,to,`. Decide from `tar --version`,
   not from the platform, since Windows may have either. Both install tests use it and lose their own flag; `-P` stays.
2. `inspect.test.mjs`: macOS refuses a file name that is not UTF-8 (`EILSEQ`). Use the same name without the `0xff`
   byte on macOS and keep the newline, tab and glob characters. Linux and Windows names do not change. Say in a comment
   that a non-UTF-8 name cannot exist on APFS.
3. `fgos-shell-integration.test.mjs`, the "no activation answers" case: give the child a `HOME` in the test's own temp
   directory. The macOS runner prints `$HOME must be set to run brew` and then `not a git repository` without one.
4. `test-dep-recorder.test.mjs`: the file read outside the root becomes `/etc/hosts`, which exists on Linux and macOS;
   `/etc/hostname` does not exist on macOS. Change any assertion that names the old path.
5. Assert no less than before in any of these tests.

## Verify
`node scripts/run-tests.mjs` with the five test files passes on Linux, `grep -rn -e '--transform' test/install` finds
nothing, and `fgos coding test run --base <branch point>` passes. If `bsdtar` is installed, also run the two install
tests with a `tar` on PATH that points to it; if not, say so in the report. The macOS proof is criterion 7.

## Rollback
Revert the phase commit.
