# Integration (phases 1 and 3; phase 2 pending)

Branch `plan/work-item-leftovers-impl`, from `origin/main` c9fcea9e4e (branch point). Written 2026-12-17. Phase 2 is
date-gated to on or after 2026-12-21; the closing gate below runs again on the integrated branch once it has.

## Closing gate

`fgos release check --worktree /home/vantt/projects/forgent-worktrees/wil-impl` (2026-12-17 01:2x) was refused:
`release run is answered only through a confined head's request socket (the supervisor or the secretary)`. The verb
is granted to a lead in a head session; this run was a plain session. The lead runs it on the plan branch after phase 2
(criterion 6); until then the evidence below stands in, and is not the gate.

## Tests against the branch point

| Check | Result |
|---|---|
| `cargo test -p fgos --test backlog_door` | 29 passed |
| `cargo test -p fgos-work-item` | 130 passed |
| `cargo test -p fgos-event-store` | 187 passed, 1 ignored (as on base); includes the new legacy-reader proof, which fails on the base |
| `cargo test -p fgos-holder-lock` | 76 + 1 + 60 passed |
| registry and hot-lock contract tests (`test/holder-lock/registry-contract.test.mjs`, `hot-lock-contract.test.mjs`) | 27 passed |
| `node scripts/git-one-door-scan.mjs --write-census` | 0 undeclared sites; the census changes only by the digests of the three changed event-store files |
| `node scripts/test-affected.mjs run --base origin/main` (00:48-01:02, machine load 15 to 127) | Rust: every selected crate green (fgos, fgos-event-store, fgos-human-gate, fgos-node-addon, fgos-questions, fgos-supervision, fgos-work-state). Node: 916 tests, 906 pass, 9 fail; second group 47, 46 pass, 1 fail |
| re-run of every red node file on the branch (01:2x, load falling from 100 to 10): `execution-outcome-exit-codes`, `doc-health`, `doctor-registry`, `dir-resolution`, `e2e-consumer-noncoding` | 47 tests, 47 pass |

The reds of the affected run, judged:

- `doc-health` live self-check: own; the spec cited `reports/query-breakdown.md` before the file existed. Fixed in
  the phase 1 commit; green on re-run.
- `doc-health` id registry (2), `doctor-registry` claims (2), `dir-resolution` tsk-2xj: `git-addon-unavailable:
  digest mismatch` or a `(deleted)` staged host, the known addon-digest race under a concurrent rebuild; green on
  re-run.
- `execution-outcome-exit-codes` (2): exit 2 for 4 under load; green on re-run, no workflow or exit-code code touched.
- `e2e-consumer-noncoding` business-discussion: 44 seats refused `posture-unavailable` during the loaded run; green
  on re-run.

No new red against the branch point. No trunk red was met that needs an owner row.
