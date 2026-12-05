# Phase 7: Heads and workers start only while the machine has room

Capability: `code:implement`. Row: `p-kvqp2ih4mf`. Depends on phase 3 (`fgos-process`).

## Facts

How many heads and workers run at once is a fixed count (`supervisor.maxLeads`, soft; `workerSlots.ceiling`), never the
machine's measured memory or disk. Today on fg-server: 30 GB RAM with swap full, root disk 89% used, load about 7; out-of-
memory kills have taken heads and systemd (p-qetjbjkmwr). Lead admission runs in `admit_ready`
(`packages/supervision/rust/src/wake.rs`, with `lead_load`); worker seats start in
`packages/run-supervisor/rust/src/controller/launch.rs`. No meminfo or statvfs reader exists
(`packages/process/rust/src/platform/linux.rs`). q-tsonah3u7m (A) settled one release gate per machine only; it does
not decide this row.

## Files

`packages/process/rust/src/platform/linux.rs`, `packages/process/rust/src/facts.rs`,
`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`,
`packages/run-supervisor/rust/src/controller/launch.rs`, `packages/run-supervisor/rust/tests/controller_launch.rs`,
`core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`, `docs/platform/supervision/spec.md`.

## Steps

1. `fgos-process` reads available memory (`/proc/meminfo` `MemAvailable`) and free disk of a path (`statvfs`) as one
   fact; other platforms answer "unknown", which never holds anything.
2. Two keys in `core/config-standard/supervisor.yaml` with their schema: a free-memory floor and a free-disk floor,
   defaults below today's normal use (set from a reading on this machine, stated in the closing report).
3. `admit_ready` holds a lead admission, and `launch.rs` a worker start, while either floor is not met; the hold names
   the measured value and the floor. The counts stay as upper bounds.
4. The supervision spec states the rule; a new config key goes only through `core/config-standard` and
   `core/config-schema` (install gate).

## Verify

`cargo test -p fgos-process -p fgos-supervision --test wake -p fgos-run-supervisor --test controller_launch` passes;
`cargo test -p fgos-config` passes with the new keys.

## Rollback

Revert the phase commit.
