# Facts behind the plan contract check move (2026-12-17)

Read at `e555338d9a`. "Row" is backlog row `p-swtkbr2abm`.

## What exists

| Fact | Where |
|---|---|
| The check is 1034 lines of Node; its only automatic caller is the commit hook, `planContractRefusal` | `scripts/plan-contract-check.mjs`, `.githooks/pre-commit:776` |
| The hook's comment says the land door runs the same check. It has not since 2026-12-16 | `f8600de88f` removed `land.gates` |
| Doctrine asks the lead to run the script by hand before land; `verify.checks` does not list it | `domains/coding/AGENTS.md` step 3, `.fgos/config.yaml` |
| `ready` is written as an event through `backlog set`; that path checks the status word, not the plan | `apps/fgos/src/wiring/backlog_host.rs` `serve_call`, `backlog_door.rs` `set_artifact` |
| The fast lane writes `ready` through the same path | `wiring/supervision.rs` `run_fast_lane`, `DoorRecord::set_status` |
| The fast-lane rule exists twice: Node `checkFastLane`, Rust `fast_lane_not_small` (used by the widen door and the checkpoint) | `packages/supervision/rust/src/portfolio.rs:1026`, `wiring/backlog_checkpoint.rs:586` |
| Core may ask a pack at run time without linking it; one caller does | `pack_exec::capture`, `wiring/knowledge_views.rs:239` |
| The pack may not link `supervision`: T7 under T8 | `domains/coding/rust/Cargo.toml`, the component model |

So the rules that apply only to `ready` (unattended run, answered questions, `base`, a source row already done) are
checked by nobody at the moment they matter: the planner's file still says `draft` when the hook or the planner's own
run reads it.

## The row's open points

- `plan_lint` in `fgos-execution` is another check: capability lines and unit blocks, not the plan contract. Untouched.
- `is_plan_file` (land, head relay) only recognises a path. `backlog_checkpoint` carries the fast-lane judge, covered
  here. `discovered_work` does not call it.

## Measured

| What | Result |
|---|---|
| Node check in a planner head's cage, main checkout | 47 s of building, then fails `EROFS` on `.fgos/runtime/git-addon`: a planner cannot run the check the contract tells it to run |
| Node check in a fresh clone, first run | 168 s (builds the addon and the host), then `ok` |
| Node check, warm (the row) | 0.5 to 0.9 s |
| `fgos resource-check --portfolio --plan <dir>` | 0.29 s |

## Prior art: a config that names what the release lacks

The old land gate for this check was removed and restored twice because the active release did not yet support it
(`14287de27d`, `6d0f6b92cc`, then `0dd71aa83f`, `fe4e0bb22a`). The test selector moved in two steps for the same reason
(`plans/261215-1327-coding-pack-test-and-verify`, step B). Hence two plans here.

## Decisions taken while planning

| Choice | Rejected | Why |
|---|---|---|
| `--diff {base}` inside the verb | a `when` filter in `verify.checks` | `authority check --diff` already works this way; no new config feature |
| check at `backlog set ... ready` | check again when the wake door admits | one check where the fact is written; nothing runs twice |
| the pack manifest names the generated-files key | a neutral config section | no protected path, migration or release-order problem |
| drop the hook step (follow-up plan) | let the hook call the verb | `ready` and `verify.checks` cover it; the hook misses most ways a commit is made |
| two plans | one plan with a parked last phase | a parked plan holds a lead slot, and an open protected-config question would keep all of it from `ready` |

## Re-checked at `4c9488729f` (2026-12-17)

`git log e555338d9a..4c9488729f` adds only plan, backlog-checkpoint and release-prep commits; none touches the code
footprint. Every path, symbol and test name above was read again. What changed in the plan:

| Finding | Effect on the plan |
|---|---|
| `supervision_verbs` and `backlog_checkpoint` are their own test targets, not modules of `all` | criterion 5 named `--test all`, which runs no test; fixed |
| the ready and land cases go in the new `pack_release.rs`, so `--test all pack_route` would miss them | criteria 4 and 6 name `pack_release` |
| `widen_refusal` takes two read plans, not text, and reads `verify.regenerate.files` itself | phase 2 step 4 adds the text parameter and drops that read |
| `c6619a355a` (before the old base): `checkpoint_load` reads claim fields from the tip into `claim_tip` for a plan the store holds no claim on | phase 2 leaves it untouched and runs its test; the plan's Risks name the checkpoint's reverse-load of `status: ready` as a way around the new check, more reachable since this fix |
| `fgos backlog import` takes backlog rows only | not a way to `ready` for a plan |
| the hook's function is now at `.githooks/pre-commit:779` | none |
| `head_request.rs` is `packages/run-supervisor/rust/src/head_request.rs`; `packages/session-host/rust/src/release.rs` also reads the key | non-goal stated with full paths |
| the supervision spec's "Fast-lane limit" paragraph names `land.regenerate.files` | phase 4 corrects it |
| phase 2 tests against a stub pack and its footprint is disjoint from phase 1's | phases 1 and 2 run in parallel (wave 1); phase 3 waits for both |
