# Phase 3: Live rows in the confined secretary

Parked: rows ran; core criteria 2-4 unmet (npm smoke EROFS in the cage, probe gaps, reverse mail not sent): close as named debt or wait for p-sqoycz664j; lifts: q-wq56vloqrf

Capability: `code:test` (live, in a head session; the lead starts none).

## Inputs

- `reports/activation.md` (phase 1).
- `test/live/head-grant-probe.live.mjs` (run as it is).
- `plans/261124-1853-confinement-to-rust/reports/cage-diagnosis.md`, before table rows 3 and 4.
- `packages/session-host/contracts/head-permissions.v1.json` (secretary row: inherits supervisor, allows
  `questions answer`, `writes` limited to plans).

## Footprint

`plans/261208-1813-confinement-live-after-rc/reports/probe-secretary.json`,
`plans/261208-1813-confinement-live-after-rc/reports/live-rows-secretary.md`.

## Steps

All inside the confined secretary head started by `fgos session start secretary --name live-after-rc` (started by the
supervisor), executor secretary.

1. `df -h .`; stop and record when free space is under 60 GB. Confirm `CARGO_TARGET_DIR` ends in
   `targets/head-secretary`.
2. `fgos can-i <argv>` for each row, recorded.
3. `node test/live/head-grant-probe.live.mjs > reports/probe-secretary.json`; no `failed` row allowed.
4. The same cargo and npm smoke commands as phase 2, with exit codes.
5. `fgos friction record` ("live check after rc"); `fgos mailbox send` to the supervisor head ("live check, ignore");
   `fgos questions ask` one throwaway question (text "live check, ignore"), then `fgos questions answer <q-id>` on it,
   then `fgos questions cancel <q-id>`; all three must succeed.
6. Write `reports/live-rows-secretary.md` as in phase 2, and land the two files (portfolio files only) with
   `fgos land --paths`.

## Verify

`reports/probe-secretary.json` has no `failed` row and steps 4-5 exit 0. Pass: both hold, each with its transcript in
the report.

## Rollback

Delete the two report files; the throwaway question is already cancelled.
