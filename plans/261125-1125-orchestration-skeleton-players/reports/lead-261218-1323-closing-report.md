# Closing report: orchestration skeleton, players (phase 15 integration)

Plan: `plans/261125-1125-orchestration-skeleton-players`. Branch `plan/osp-p14`, worktree
`/home/vantt/projects/forgent-worktrees/osp-p14`, rebased on `origin/main` at `1f5c1277a6` (v0.2.0-rc.43). The tests ran on the tree rebased on `d25fce56a3`; the
later main commits touch only plans, the changelog and `apps/fgos/tests/supervision_verbs.rs`, whose criterion-2 test
was rerun green on the final tree. Not pushed and not landed; the plan and its phases stay `status: draft` (owner rule while
coding), so step 5 of phase 15 ("close the phase rows and plan status") is left for the owner or the land.

## What the plan delivered

| Phase | Commit | Where |
|---|---|---|
| 8 records read port | `c84b3d8d3a` | main |
| 11 tool as a player | `e588345ab1` | main |
| 12 wave optional | `c7bb783b0e` | main |
| 13 takeover check, proposal intent | `16483a629e` | main |
| 14 lead runs inside cases | `2cff766ed6` (was `b8c43b7c84`, rebased) | `plan/osp-p14` |
| 15 integration | `c3cb204414` + the commit carrying this report | `plan/osp-p14` |
| 2 signal entry | moved out 2026-12-18 to row `p-jctgbaw444` | not in this plan |

Phase 15 changes: the supervision, workflow, runner and run-supervisor specs each grow the unit that already
carried the claim (`fgos doc locate` was asked; its index was still partial, so the four specs the phase names were
read and grown directly), the plan's "Decided here" rows are in each owning spec's decision history, the supervision
note "until the records read port lands" is dropped, and one changelog fragment
(`changelog.d/261218-1315-tool-job-player-and-lead-runs-in-cases.md`) covers tool jobs and the lead's run inside
cases. The records port, optional wave and takeover check were already in the rc.42 section of `CHANGELOG.md`
(their phases carried fragments), so the fragment does not repeat them.

Authority map: every row locates to an existing component with `fgos coding authority locate` (`supervision`,
`fgos-gateway`, `host-surface`, `executor-model`, `execution-core`, `coding-pack`, `resource-referee`, `workflow`,
`run-supervisor`, `session-host`); no `declare` was needed.

## Acceptance criteria evidence

| # | Mark | Evidence | Result |
|---|---|---|---|
| 1 | debt-ok | Moved to row `p-jctgbaw444` with phase 2 (its doneWhen carries the criterion). | named debt, not this plan's |
| 2 | core | `cargo test -p fgos --test supervision_verbs records` (2 passed); `cargo test --manifest-path apps/fgos-gateway/Cargo.toml scheduling_records` (1 passed). The gateway is excluded from the workspace, so the criterion's `-p fgos-gateway` form does not resolve from the root; the manifest form is the same test. | green |
| 3 | core | `cargo test -p fgos-execution-engine --test unit_run tool_job` (3 passed); `cargo test -p fgos-execution --test all golden_bind` (2 passed). | green |
| 4 | core | `cargo test -p fgos-coding --test all plan_check` (41 tests; 1 failed once with `Text file busy (os error 26)` on a fake host script and passed alone: a flake, not ours); `cargo test -p fgos-supervision --test portfolio` (48 passed). | green (one flake) |
| 5 | core | `cargo test -p fgos-workflow --test propose` (8 passed); `cargo test -p fgos --test all workflow_verbs` (26 passed). | green |
| 6 | core | `cargo test -p fgos-run-supervisor --test head_relay` (4 passed, the relay vectors included); also `--test head_request` (123 passed) and `cargo test -p fgos-session-host --test permissions` (25 passed). | green |
| 7 | core | See "Closing gate" below. | no new red against the branch point (two reds, neither ours) |

## Closing gate

`fgos release check --worktree` refuses outside a head session (it needs `FGOS_HEAD_REQUEST_SOCKET`), and this
integration ran in a plain session. Its recipe is `fgos coding test run --only node|rust` plus the authority
record, so the same proof was run by hand against the branch point: `fgos coding test run --base origin/main`.

| Gate | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | green |
| Plan contract | `fgos coding plan check plans/261125-1125-orchestration-skeleton-players` | ok |
| Authority | `fgos coding authority check --diff origin/main` | ok, 0 violations |
| Git one-door census | `node scripts/git-one-door-scan.mjs --root . --write-census` | 0 undeclared sites; census committed (it also refreshes the hash of `apps/fgos/tests/supervision_verbs.rs`, which a main commit changed without regenerating the census) |
| Decision citations | `node scripts/check-decision-citation-drift.mjs` | 15 findings, none in this plan's files (trunk red, below) |
| Skill surfaces | `npm run build:skills` twice | no drift |
| Node, affected | `fgos coding test run --base origin/main` (108 files now, 24 heavy deferred to the full run) | 924 pass, 1 fail, 1 not run (of 926); the failing file failed again on its rerun: trunk red |
| Rust, reached crates | `cargo test --no-fail-fast` over the 22 crates the selector named | 166 of 167 test binaries green; 1 test red under load, passes alone |

The selector's own Rust step stopped at the first red binary, so the reached crates were rerun by hand with
`--no-fail-fast`.

## Deviations

- **Files outside the plan footprint (phase 14):** `apps/fgos/src/routing.rs` (client frames for the new relay
  verbs and flags), `packages/run-supervisor/rust/tests/head_request.rs` (the contract verb list),
  `packages/session-host/rust/tests/permissions.rs` (the permission table test) and
  `packages/git/contracts/mutation-census.v1.json` (regenerated). Each was needed for the frames to reach the socket
  or for the owning proof; none adds a mechanism.
- **Four run flags beyond the phase's `case`, `activity`, `route` (phase 14):** `reason`, `rigor`, `pattern` and
  `input`, so the `fgos run` lines a proposal prints pass the relay as written.
- **`--verify` is never forwarded by the relay (phase 14):** its shell command would run outside the head's cage, so
  a lead's run carrying it is refused `bad-args`. A slice's verify therefore does not run inside a lead's case run.
- **Phase 15 specs:** the head relay verb table lives in `docs/platform/session-host/spec.md` §8.9, outside the
  footprint; the lead's workflow verbs are stated in the run-supervisor spec's decision history instead, and the
  session-host table row is a follow-up below.
- **Plan status not closed:** phases 14 and 15 and the plan stay `draft` (owner rule), so `fgos backlog set` was not
  called.

## Named follow-ups (each needs a backlog row; the secretary opens it)

1. **A lead verifying its slices itself (owner decision needed).** With `--verify` refused, a lead's case run has no
   per-slice verify. Options: let the relay forward a verify that names a declared check id (no free shell), or keep
   verify with `fgos-cook` and the land gate. Owner: secretary to frame the question.
2. **Approval and inheritance across parallel phase worktrees are untested.** The skill opens one case per phase
   worktree and asks the frame once per plan (`--inherit`); no test proves that a second phase worktree's case
   inherits the first's approval, nor that the relay's own-worktree rule admits every `<plan dir>-p<NN>` of one wave.
   Owner: run-supervisor / workflow.
3. **Session-host §8.9 verb table lists no lead workflow rows.** Add `workflow propose|status|start|gate` for the
   lead (facts already in the run-supervisor spec, 2026-12-18 entry). Owner: session-host.
4. **The periodic review brief still reads keeper decisions from the event stream**
   (`core/watcher/briefs/periodic-review.md`); it could read `fgos supervisor records --json` once the review Unit is
   proven able to call it. Owner: supervision.

## Live-proof items

None of the criteria carries `[live-proof]`. Not proven on an activated release: a real confined lead opening a case
through the relay and gating it (the relay vectors prove the frames; a live run needs a release carrying phase 14).

## Trunk red seen (not ours)

- `test/scripts/check-decision-citation-drift.test.mjs` "CLI run against the real repo root, with the checked-in
  baseline, exits 0": red on `origin/main`. Its findings are in two backlog row files landed on main
  (`p-jctgbaw444-...md`, lines 15 and 23, D-local ids of the discussion; `p-mi3rofswm7-...md`, an ADR id with no
  gloss); this branch does not touch them. The fix is to inline the ids in those rows; the secretary owns backlog
  rows, so it is named here for her and not edited on this branch.
- `fgos` unit test `wiring::mailbox_body::tests::a_body_is_read_from_the_senders_mirror_and_a_missing_ref_or_blob_is_expired`:
  failed twice inside the 22-crate run under high machine load (`git-driver-io: No such file or directory`) and
  passes alone and in the whole `cargo test -p fgos --bin fgos` run (752 passed). The file is untouched by this
  plan; classified as a load flake, not ours.
- `plan_check::the_host_port_runs_resource_check_reads_a_reject_from_a_non_zero_exit_and_refuses_an_answer_with_no_verdict`
  (fgos-coding): `Text file busy (os error 26)` once in a parallel run, green alone; a known ETXTBSY race of a test
  that writes then runs a script, not ours.
