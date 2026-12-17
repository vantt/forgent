# Phase 8: Scheduling records read port and command port

Decision: OS-D20 ports 2 and 3 (portfolio read of scheduling records through CLI `--json` and gateway REST; the
command port uses existing verbs). Wave 1; phase 2 follows it on the same files.

## Inputs

- `packages/supervision/rust/src/sources.rs` (`collect_records`, `Collected`), `keeper.rs` (`Record`, `Decision`,
  `History`), and `docs/platform/supervision/spec.md` (Keeper, Scheduling records, Sources).
- `apps/fgos/src/wiring/supervision.rs`: `SUPERVISOR_SUBCOMMANDS`, the verb parser, `answer`, `KeeperHistory`, the
  source registration that `collect_records` is called with (~line 4495).
- `packages/host-runtime/contracts/command-manifest.json` (`supervisor` entry), `command-routes.json`
  (`supervisor` → `supervisor.read`).
- `apps/fgos-gateway/src/gateway.rs`: `get_ready` and `get_graph` (a REST route that runs one host verb with
  `run_verb_blocking`), and the MCP `execute` allowlist in `mcp.rs` (read only).
- `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/host-runtime/contracts/command-manifest.json`, `packages/host-runtime/contracts/command-routes.json`,
`apps/fgos-gateway/src/gateway.rs`, `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`.

## Steps

1. `fgos supervisor records [--json] [--item <id>]`: the records of every registered source, collected by the same
   `collect_records` call the keeper uses, each with the keeper's latest decision on it (action, reason code, time)
   from the keeper history, and each failed source as `source-unavailable`. Read-only: no event, no start. Add
   `records` to `SUPERVISOR_SUBCOMMANDS`, the manifest and the route table.
2. Gateway `GET /v1/scheduling-records`: runs `supervisor records --json` through `run_verb_blocking`, like
   `get_ready`; no second reader. Add it to the gateway API contract.
3. Command port: no new verbs. The gateway API contract names the existing routes an outside UI uses to act:
   `POST /v1/questions/{id}/answer` and, after phase 2, the signal route.

## Verify

`cargo test -p fgos --test supervision_verbs records`, `cargo test -p fgos-gateway scheduling_records`, plus
`fgos coding test run --base <branch point>`. Pass: the CLI JSON lists records from at least two sources with their
latest decisions, and a failing source shows `source-unavailable`; the gateway route returns the verb's document;
`fgos supervisor records --help` is served by the host.

## Rollback

Revert the phase commit; the verb and route are read-only additions.
