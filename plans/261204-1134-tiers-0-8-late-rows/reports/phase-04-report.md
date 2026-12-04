# Phase 4 report: inline `--settings=<json>` case

Changed: `test/session-host/head-start.test.mjs`. Added one case beside the two-argument case, named
"a head launch merges statusLine and promptSuggestionEnabled=false into an inline --settings=<json> argument".
It launches a claude binding whose args are `['--settings={"enabledMcpjsonServers":["test"]}']` and asserts the same
merged object as the two-argument case (existing key kept, `statusLine` command `fgos hook session-rotation --event status-line`,
`promptSuggestionEnabled: false`), and that the arg stays a single `--settings=` element.

No defect found in `mergeClaudeLaunchSettings` (`src/session-host/head-start.mjs` ~408-417); it was not modified.

## Verify

`node --test test/session-host/head-start.test.mjs` -> pass 48, fail 1.
The new case passes (and the two neighbouring settings cases pass).

The one failure is unrelated to this phase:
`a shaper worktree on a project with no worktrees directory is created through the worktree door...` fails with
`request-socket-unavailable: FGOS_HEAD_REQUEST_SOCKET is not set` (the worktree door needs a head request socket, absent in
this unit session). I did not confirm it fails on the base commit, but the cause is the missing socket env, outside the
settings code. Criterion 5's own condition (a `--settings=<json>` case exists and passes) is met; the file as a whole is not
fully green here because of that case.
