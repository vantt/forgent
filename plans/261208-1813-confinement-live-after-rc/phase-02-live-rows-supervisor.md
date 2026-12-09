# Phase 2: Live rows in the confined supervisor

Parked: rows ran; core criteria 2-4 unmet (npm smoke EROFS in the cage, probe gaps, reverse mail not sent): close as named debt or wait for p-sqoycz664j; lifts: q-wq56vloqrf

Capability: `code:test` (live, in a head session; the lead starts none).

## Inputs

- `reports/activation.md` (phase 1).
- `test/live/head-grant-probe.live.mjs` (run as it is; plan 261124-0004 owns it).
- `plans/261124-1853-confinement-to-rust/reports/cage-diagnosis.md`, before table rows 3 and 4 (the two smoke
  commands).
- `packages/session-host/contracts/head-permissions.v1.json` (supervisor row).

## Footprint

`plans/261208-1813-confinement-live-after-rc/reports/probe-supervisor.json`,
`plans/261208-1813-confinement-live-after-rc/reports/live-rows-supervisor.md`.

## Steps

All inside the confined supervisor head started by `fgos session start supervisor --name live-after-rc`, executor
supervisor.

1. `df -h .` of the worktrees volume; stop and record when free space is under 60 GB. Print `echo "$CARGO_TARGET_DIR"`
   and confirm it ends in `targets/head-supervisor`.
2. For each row below, run `fgos can-i <argv>` first and record the answer.
3. `node test/live/head-grant-probe.live.mjs > reports/probe-supervisor.json`; no `failed` row allowed.
4. `cargo test -p fgos-execution-engine --test confinement_request --locked`, then
   `npm test -- test/scripts/check-decision-citation-drift.test.mjs`. Record exit codes and the writable directory;
   `fgos worktree targets` lists `head-supervisor`.
5. `fgos friction record` with a one-line "live check after rc" note; then `fgos mailbox send` to the secretary head
   (`fgos mailbox list` names it) with the body "live check, ignore"; then `fgos questions answer <q-id> ...` once to
   record that the head table refuses it (expected `deny`).
6. Write `reports/live-rows-supervisor.md`: one table row per item with command, `can-i` answer, exit code, evidence
   line; land the two files with `fgos land --paths`.

## Verify

`reports/probe-supervisor.json` has no `failed` row, rows 3-5 above exit 0 (except the expected refusal), and the
report lists all of them. Pass: those hold. A failure is recorded with its no-cage comparison, not retried into
green.

## Rollback

Delete the two report files; the friction event and mail stay in their stores as live-check records.
