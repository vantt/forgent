# Phase 4: read verbs do not resolve the payload

Parked: reviewed and committed on its branch (see reports/lead-261214-0039-wave-1-review-dispositions.md), but the land door refuses git-output-limit at prepare; lifts: supervisor

## Inputs

- `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md` F3: `backlog query ready` runs at
  190 ms warm, against 36 ms for `friction rank`. In one call it makes 927 `openat` calls under `libexec/legacy-node`.
- Code:
  - `apps/fgos/src/wiring/backlog_host.rs:128-140` (`ProjectRegistry`: the project's own
    `domains/<domain>/compiled.json`, else the shipped release's) and `:333-370` (`with_door`, which calls
    `payload_root()` eagerly for `shipped`);
  - `apps/fgos/src/legacy_exec.rs:88-92` (`resolve_payload`, `OnceLock` per process; read only here).
- Owning test file: `apps/fgos/tests/backlog_door.rs`.

## Footprint

`apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/tests/backlog_door.rs`.

## Steps

1. **Resolve `shipped` lazily.** Make `ProjectRegistry::shipped` resolve on first use (a `OnceCell` holding the result
   of `payload_root()`). The release is verified only when `domain()` finds no project registry for the asked domain.
   The lookup order stays the same: the project's own first, then the shipped one.
2. **Check every reader of `ProjectRegistry`** (`rg -n "ProjectRegistry|\.shipped" apps/fgos/src`), so that no path
   relied on the eager resolution as a side effect, such as an early refusal. If one did, keep that refusal on its own
   path and name it in the commit.
3. **Test** in `apps/fgos/tests/backlog_door.rs`: "a read-only backlog query in a project with its own domain registry
   answers without verifying the release payload". Point `FGOS_ACTIVE_RELEASE_PATH` at a release with one tampered
   file: the query must still answer. Add a second case: "a project without its own registry still reads the shipped
   one".

## Verify

```bash
cargo test -p fgos --test backlog_door
cargo test -p fgos --test backlog_door_schema
```

Pass: green.

## Rollback

`git revert` the phase commit.
