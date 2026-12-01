# Phase 9: owner answer q-p7nb2ez35z (2026-11-30 02:24 UTC): A, one run with --override claude

The owner approved one phase 9 run pinned with `--override claude`, within the phase 9 write paths.

The lead tried that run from its seat (`fgos can-i run … --override claude` answers allow), ticket
`c-1886-1796005693137`, unit `unit-run-1796005693663-943b291c`. The request socket passed on only
`--provider`, `--capability`, `--worktree` and `--writes`, and dropped `--override claude` and `--sync main`, so the unit
bound to provider `thehive` (deepseek) again, the route that failed four times before. A lead cannot
pin. The override run has to come from the owner's shell, as the question said:

    fgos run "<phase 9 prompt>" --override claude --capability code:implement \
      --worktree /home/vantt/projects/forgent-worktrees/261117-0833-standardize-invocation-and-account-config-p09 \
      --writes packages/execution/rust/src,packages/execution/rust/tests,packages/execution/contracts/executor-model.v1.json,packages/execution/contracts/checks.v1.json,packages/execution/engine/src/assignment_runner,apps/fgos/src/wiring/unit_run_host,core/config-schema/runner.schema.yaml,docs/platform/runner/subcomponents/h-6979005beaf7/spec.md,test

Outcome of `c-1886-1796005693137` (02:28-02:38 UTC): failed, exit 11. Two herdr gemini attempts (`producer/1`, `producer/1-fb1`), then the fallback ended on
`credential refresh-ahead for thehive/thehive (pi): skipped (unexpected-shape)`. The worktree is clean. The lead runs nothing more on phase 9 until the owner's override run lands a commit on `standardize-invocation-and-account-config/p09-r2`.
