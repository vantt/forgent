# Lead report: the land judges only what it writes (status at 2026-12-02 03:50 +07)

## Outcome

Phases 1 and 2 are landed and done. Phase 3's code and the first config patch are landed, but criterion 4's real
rule-unit land is not yet proven: it needs a second config patch and a recovery the supervisor holds. Phase 4's
docs passed the full gate once. They are now on a clean branch (p04c) waiting for a clean gate rerun and a land,
blocked because this head's request socket stopped answering at about 03:44.

## Commits

| Phase | Landed | Note |
|---|---|---|
| 1 | 9813649a03 | branch land dirty scope is its own diff; `plan-contract-marker-removed` |
| 2 | 8da2060a63 | `--plan` warns on a legacy plan as `--all` does |
| 3 | bffa6c83a7 | `matches_including_store`; regenerated tracked `.fgos/` files reach the landed commit |
| 3 host step | 1a782c9274, landed as dd03d4b2b7 | `land.regenerate.files` + `rules.json`, `when` + rule-unit globs (supervisor) |
| 3 widen | 48185963c0 | footprint + `core/instructions/writes-to-main.md` (criterion 4) |
| 3 plan | e113b0cc8a | second patch `reports/land-regenerate-agents.yaml` and its host steps |
| 4 | not landed | branch `261201-1240-land-judges-only-what-it-writes/p04c` at 57a65b93ca |

## Criterion 4: the first real rule-unit land

Branch `261201-1240-land-judges-only-what-it-writes/p03b` (285ed4bc0b) changes one line of
`core/instructions/writes-to-main.md`. Its line said a dirty tracked file in the main checkout refuses other heads'
lands, which phase 1 made untrue. Land ticket c-3967-1796153444583 failed `land-recovery-required` (attempt
`land-119193-1796153448259007623-1`, `land-cleanup-deferred: worktree-dirty-preserved`).

Cause, read from the kept candidate: the regeneration did recompile `rules.json`, and the door held its bytes for
the commit and restored the committed copy. But `npm run build:skills` also re-renders the managed block of the
tracked `AGENTS.md` from the same rule units. `AGENTS.md` is not in `land.regenerate.files`, so the candidate
stayed dirty. Fix: `reports/land-regenerate-agents.yaml` adds `AGENTS.md` to `land.regenerate.files`. This is
within the owner's answer q-monb6owkm5 = A (the land regenerates what the rules compile writes), so it was
decided, not asked.

Still needed from the supervisor (events 59a71f1507a4dd06, 91cbe726087dad66): `fgos git recover` for that attempt,
the two host steps for the second patch, and landing or restoring the main checkout's dirty `AGENTS.md` and
`CLAUDE.md` (a GitNexus re-index, not this plan's). Once `AGENTS.md` is regenerated, that dirt will rightly refuse
every rule-unit land. After that the lead re-lands p03b and records the landed `rules.json` digest here.

## Criterion 5: the full gate

- c-11221-1796154163955 on p04b at 01e1893d2f: `npm test` green; `cargo test --workspace` red on
  `a_ticket_verb_answers_at_once_while_its_detached_runner_outlives_the_route_child`, the known flake
  p-l46j4fsbcd. It passed alone 3 of 3 times on the same tree.
- c-17486-1796155606033 on p04b at 01e1893d2f: green (both checks).
- p04b could not land: `land-outside-footprint` on `.fgos/config.yaml` (c-19963-1796157089358). The `--sync`
  merge 2288e41f11 kept the worktree's stale skip-worktree `config.yaml` and so reverted the trunk's
  `land.regenerate` patch; the door caught it. Filed as backlog row p-z5swnbvzm2 (P1, runner). The row's
  `fgos backlog add` answered `verb-timeout` and left `plans/backlog.md` modified in the main checkout; it was
  handed to the supervisor.
- p04c (from trunk tip e113b0cc8a, the same three docs files byte for byte, 57a65b93ca): gate
  c-21943-1796157266434 lost 139 tests to cancellation ("event loop already resolved") when this head's run
  supervisor went down at about 03:44. That is environmental; it needs a clean rerun.
- Rerun c-2033-1796158343432 on p04c at 57a65b93ca (started 03:52) died the same way at 04:03. Cause proven from
  `journalctl --user`: the kernel OOM killer hit this head's own scope `fgos-run-cmd_1796158234361_1d8ab675`
  (12G memory peak). The same thing happened before, at 03:45 (`cmd_1796153247578`) and 01:41 (`cmd_1796146128185`).
  The head scope runs with `OOMPolicy=stop` (`packages/run-supervisor/rust/src/controller/scope.rs:649`), so one
  OOM-killed test process stops the whole scope, request socket included
  (`/run/user/1000/fgos/9a067787194053e4.sock` refused). The full gate cannot run from inside a head scope while the
  box is loaded. That code is outside this plan's footprint. The park event could not be raised, because
  `fgos supervisor raise` needs the same dead socket. Its text: run the gate outside a head scope (or restart this
  lead's socket and run it when the box is quiet); plus the open items of events 59a71f1507a4dd06 and
  91cbe726087dad66 below. A leftover gate worktree `release-check-chk-c-2033-1796158343432` may remain in the
  sibling worktrees directory.

- After the supervisor raised head scopes to 16G (a074138ac2), rerun c-1977-1796159872441 on p04c at 57a65b93ca
  completed: `cargo test --workspace` green, `npm test` red on two tests. `test/runner/loop.test.mjs:2394`
  ("APPROVED verdict but failing goal-check", 6.9 s against its usual 1-3 s; it passed in the 20 full gates before,
  including c-17486 on the same runner code) and `test/scripts/test-select-mutate.test.mjs:364` (`cargo build -p
  fgos` exit 101 under load; passed alone on the same tree). Both are load flakes, not this branch (docs only).
  A local rerun of the loop test from inside the head is not evidence: bwrap cannot nest there, so it halts on
  `required confinement refused` instead.
- Rerun c-24938-1796161528873 on p04c at 57a65b93ca: green (both checks). p04c landed (c-26059-1796163010926,
  main b2654884e4): the two spec files and the changelog fragment. Criterion 5 still needs p03b on the trunk; the
  p03b land runs the land gates, and the plan closes after it.
- Phase 3 parked on the supervisor, event 52ac104fa1d7ef3c (the three steps above; replaces the events that the
  dead socket could not raise).

## Findings and dispositions

- Phase 4 docs review: the spec and changelog said "once the config patch is applied" after it was applied, and the
  changelog named internals. Accepted and fixed in 57a65b93ca; rechecked by doc-health (0 findings) and the gate.
- A unit started on an already-dirty worktree settles `verdict-inconclusive` (`no-evidence`, no
  `workspace-git-diff`) and commits nothing, even after a real edit. Worked around with a clean worktree. Deferred:
  runner behaviour outside this plan's footprint.

## Cleanup for the supervisor at close

Superseded worktrees: `261201-1240-land-judges-only-what-it-writes-p04` and `-p04b` (replaced by p04c; p04b's
branch carries the config revert and must never land). Keep p03b and p04c until they land.

## Close (2026-12-02)

- Criterion 4: the supervisor ran `fgos git recover` (05:20), the owner approved adding `AGENTS.md` to
  `land.regenerate.files` (main 4689095544) and the main checkout's `AGENTS.md`/`CLAUDE.md` edits were saved and
  restored. Branch p03b, which changes only the rule unit `core/instructions/writes-to-main.md`, then landed through
  `fgos land --branch` (c-28894-1796164785458, main 4eb0a41235). The land commit carries the regenerated
  `.fgos/instructions/effective/rules.json` (sha256 6b5a5658a11a1bde07f55e266b2b9ba33db7441e9348aa741fcc1cfb00200877)
  and the regenerated `AGENTS.md` block; both hold the new rule line. Nothing was landed by hand.
- Criterion 5: `fgos release check` on the integrated tree at 4eb0a41235 (worktree p04d,
  c-29620-1796165045831): `npm test` and `cargo test --workspace` green.
- `node scripts/plan-contract-check.mjs --all`: 12 errors in 4 other plans, the same 12 the base commit's checker
  (e69603f1d7) reports; no new failing plan.
- Cleanup for the supervisor: worktrees p04 and p04b are superseded by p04c (landed), p04d holds no commits beyond
  main. Debt: none on a criterion; backlog row p-z5swnbvzm2 (stale skip-worktree config.yaml on `--sync`) and the
  dirty-worktree unit finding above stay open outside this plan.
