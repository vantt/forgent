# Phase 3 report: door ledger matches code and scans plugins

## Stale `allowed` entries fixed

None found. The stale rule in `checkDoors` (test/architecture.test.mjs) already covers `allowed` as well as `debt`
(an entry whose file is gone or holds no match fails with `[job] <path> no longer matches (stale)`), and the guard was
green on every door row before the change. Added one failing case to the existing test
`door check: a stale allowed path, stale glob and stale debt entry each fail`: an `allowed` file that exists but
holds no match of the door's patterns. No new test.

## Plugin scan (`plugins` added to `DOOR_ROOTS`)

Two matches, both in `plugins/fgOS/skills/terminal/rename.sh`; no other file under `plugins/` matched any door.
- Writer and session id door: `rename.sh` read `FGOS_SESSION_ID` directly. Fixed: it now takes the id only from
  `fgos_writer_id` (`fgos identity --json`, in terminal-port.sh). The row's `reason` text now says plugins are scanned
  (the old "not caught, recorded as debt" sentence is gone). No allowed or debt entry changed.
- Installation shim door: `rename.sh` built `$project_root/.fgos/installation/bin/fgos`. Fixed: it runs `fgos` from PATH
  from `<project-root>` (the launcher resolves the nearest activation record); if that does not answer in-process it
  falls back to `node bin/fgos.mjs` as before (the terminal-skill-attach test fixture is a fake bin/fgos.mjs).
- Debted: nothing. No row gained `debt`; `NAMED_DOOR_DEBT` untouched.

Door rows edited: `writer-and-session-id-environment.yaml` (reason text only). No row names a `src/util` path that
phase 4 must rewrite because of this phase.

## Verify

- `node scripts/run-tests.mjs test/architecture.test.mjs test/plugins/terminal-skill-attach.test.mjs`: 95 tests, 95 pass, 0 fail.
- `rg -n FGOS_SESSION_ID plugins/fgOS/skills/terminal/rename.sh`: no match. `bash -n rename.sh`: parses.

## Concern

`test/plugins/terminal-skill-attach.test.mjs` (not in this phase's write list) still has a test titled
"rename.sh without FGOS_SESSION_ID ..." and sets `FGOS_SESSION_ID: 'sess-skill'` in its env; both still hold because the
host resolves the id from that env.
