# Validation of plan 261220-0011-head-grants-and-confinement-gaps

Run by the planner head p-hfcsr32zyt in the same session that wrote the plan, at the owner's request ("ok chạy đi",
2026-12-20), against main `b9d05f5c`. The planner head is itself confined, so several rows were proven from inside a
cage.

## Verdict

READY WITH CONSTRAINTS, after the corrections below were written into the plan. The plan stays `draft` as the bound
row asks. Two things keep it from `ready` even once every owner question is answered:

1. The plan check cannot read any question state from inside a confined head (row p-kit5nmwfch, opened by another
   planner 2026-12-19; this session's duplicate p-tnzd2tweod is merged into it). `--as ready` fails on every
   Beyond-the-rule row until that lands, or the check is run unconfined.
2. Phases 07 to 10 wait on q-u4vrdmzgfv, q-ywuqxeqprt, q-bxmxnspogs, q-sykfwliuxq, q-yn3yvgjer4.

## Reality gate

| dimension | result | evidence |
|---|---|---|
| mode fit | PASS | eleven small phases, each one row or two; no staged release needed (plan.md, Split) |
| repo fit | FAIL, corrected | four claims in the first draft were wrong against the repo (findings 1 to 4 below) |
| assumptions | FAIL, corrected | p-24hbfnvlnd was claimed fixed; it is not on the active release (finding 1) |
| smaller path | PASS after correction | phase 08 drops `backlog add` (already works); phase 04 drops the EROFS fix (already works) |
| proof surface | FAIL, corrected | phase 10 verify `npm test -- test/skills` is refused by the runner (directories are not test files) |
| impact analysis | weak | GitNexus not queried in this pass; blast radius traced with `rg` and `git show --stat` only |
| authority map | PASS after correction | phase 07 survivor corrected from `publication.rs` to `remote.rs` `push_refs` |
| unattended run | FAIL, corrected | host-step argvs could not be resolved with `fgos can-i` (finding 1); `coding test run` has no row for the lead |

## Findings and disposition

1. **`can-i` outside a head is broken on the active release.** Accepted; phase 01 now fixes it.
   Evidence: `env -u FGOS_CONFINED -u FGOS_HEAD_REQUEST_SOCKET FGOS_HEAD_PERSONA=supervisor fgos can-i release run`
   answers `admission refused: caller admission denied: operation 'can-i.decide' not found in catalog` (release
   activated 2026-12-18). `packages/host-runtime/rust/src/catalog.rs` has `slots.read` but no `can-i.decide`.
   Second gap: `fgos can-i release check --worktree /x` is refused `unknown flag "--worktree" for "fgos can-i"`
   (the route accepts only `--dir`, `--json`), even after `--`. The first draft's "already fixed" came from a call
   made inside the head, which goes through the head's socket and answers for the head's own persona.
2. **Phase 07's push primitive was misnamed.** Accepted. The `--force-with-lease` in
   `packages/git/rust/src/publication.rs` (around line 1862) belongs to the mailbox mirror. The shared remote
   primitive is `push_refs` in `packages/git/rust/src/remote.rs`, whose lease today serves only deletes (around line
   591). A force-with-lease update extends that, and a new verb brings the wiring set of the commit that added
   `can-i` (`8c51967e4f`: `command-routes.json`, `command-manifest.json`, `apps/fgos/src/routing.rs`, a wiring module,
   the permission table and its tests). Footprint widened.
3. **Phase 08's `backlog add` half already works.** Accepted; dropped from the phase.
   `apps/fgos/tests/backlog_add.rs` line 724: "an agent that holds no head role still opens a row, as `agent`";
   rows such as p-t6poctxken carry `createdBy: agent:claude-aiwa@fg-server`. What remains is the answer guard in
   `packages/questions/rust/src/usecase.rs` (`answer-not-owner` when `caller.is_agent`).
4. **Phase 04's EROFS failure no longer reproduces.** Accepted; the phase is cut down to "no test ran exits non-zero".
   `npm test -- test/scripts/check-decision-citation-drift.test.mjs` run inside this confined planner head: 26 pass,
   exit 0. `scripts/lib/git-addon-stage.mjs` now reuses a fresh staged addon and names the cause when restaging is
   impossible (commit `ad62ba4457`).
5. **Phase 03 footprint lacked the envelope reader.** Accepted. The stranded-head mark needs the head's recorded
   `hostBin` (`packages/run-supervisor/contracts/head-request.v1.json` line 361), read in
   `packages/run-supervisor/rust/src/envelope.rs`; `slots.read` is served from `apps/fgos/src/wiring/supervision.rs`.
6. **Phase 10 verify was not runnable.** Accepted; replaced by the affected-test command.
7. **The lead has no row for `fgos coding test run`.** Deferred, not this plan's to widen. The lead runs it inside its
   phase units (`fgos run` with `--writes`), where it is a plain command, not a head verb; the host-steps table now
   says so.
8. **The plan-check question reader** (`domains/coding/rust/src/host.rs`, around line 61, reads `data.question`;
   inside a head the answer is `{"question":...}`). Deferred to p-kit5nmwfch, which another planner already owns.

## Feasibility matrix (medium or higher risks)

| assumption | risk | proof required | evidence found | result |
|---|---|---|---|---|
| A stranded head can be told apart from a current one | medium | the head's release is recorded somewhere readable | `hostBin` in the envelope (`head-request.v1.json` line 361) | PASS |
| Phase 04's change cannot break every head's test runner | medium | the in-cage smoke passes today | 26/26 inside the planner cage | PASS |
| A force-with-lease update fits the remote transfer chain | medium | the chain already sends a lease | `remote.rs` lease for delete, around line 591 | PASS, extension only |
| Lead cleanup grant is bounded | medium | the verb refuses undelivered work | `domains/coding/workflows/cleanup.yaml` line 2 | PASS |
| `can-i` agrees with the table for flagged argv | high | `can-i` takes the argv's own flags | refused today (finding 1) | FAIL, now phase 01's work |

## Defects recorded

Not recorded: `fgos metrics record` from the planner head is refused `verb-not-granted` (the planner persona has no
row for it; friction recorded, a gap of this plan's own kind). The defects, for a later recorder, as
`fgos.plan.defect.found` on subject `plans/261220-0011-head-grants-and-confinement-gaps`:
`assumption-unproven` (finding 1), `authority-map-row-wrong` (2), `scope-already-done` (3, 4),
`footprint-trace-incomplete` (2, 5), `verify-not-runnable` (6).
