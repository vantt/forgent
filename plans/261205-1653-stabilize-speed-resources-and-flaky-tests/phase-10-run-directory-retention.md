# Phase 10: Settled run directories are pruned

Capability: `code:implement`. Row: `p-tslryr3buq`. Depends on phase 13 (`core/config-standard/cleanup.yaml` and its schema) and phase 7 (both regenerate the `packages/config/contracts/fixtures/` files). Owner answered q-x6bzwitzql A on 2026-12-05, reversing the 2026-11-18 choice.

## Facts

Plain `fgos run` directories under `.fgos/assignments` are never removed: 4637 directories, 17 GB on 2026-12-05, on a
disk 89% full, and `dispatch inspect --cwd .` slows as they grow. On 2026-11-18 the owner chose "no retention rule"
(plan `261108-0934` phase 20) at 529 directories and 1.4 GB. `sweep_attempts`
(`packages/run-supervisor/rust/src/controller/sweep.rs`) is the one door that cleans attempt directories; attempts
are listed by `fgos_run_supervisor::assignment_layout`, and a closed attempt has `closed.json`.

## Files

`packages/run-supervisor/rust/src/controller/sweep.rs`, `packages/run-supervisor/rust/tests/controller_sweep.rs`,
`core/config-standard/cleanup.yaml`, `core/config-schema/cleanup.schema.yaml`,
`packages/config/contracts/fixtures/repo-differences.v1.json`, `packages/config/contracts/fixtures/registry-defaults.v1.json`, `packages/execution/engine/src/unit_run/machine_reads.rs`,
`changelog.d/261206-0930-settled-run-directories-pruned.md`.

## Steps

1. A retention age key (default 14 days) in the `cleanup` standard and schema.
2. `sweep_attempts` removes a run directory only when it is closed, older than the age, and no tracked file under
   `plans/` names its run id; live, unclosed or cited runs are kept. Each removal is reported.
3. Tests in `controller_sweep.rs` for each kept and removed case.

## Verify

`cargo test -p fgos-run-supervisor --test controller_sweep` passes. The closing report records the count and size before
and after the first sweep.

## Rollback

Revert the phase commit. Removed directories cannot be restored; the rule removes only settled, uncited runs.
