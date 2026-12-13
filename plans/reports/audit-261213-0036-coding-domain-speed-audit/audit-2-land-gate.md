# Audit 2: why landing and gating are slow (fgOS, 2026-12-13)

Scope: `fgos land` (branch and `--paths`), the merge slot, the gates inside and outside it, retries, the lead's closing
gate `fgos release check --worktree`. Read-only audit; nothing was landed, recorded or changed.

Data window for git numbers: `origin/main` first-parent history from 2026-11-28 00:00 to 2026-12-12 23:03 (15 days).
Scripts used: `/tmp/claude-1000/s/099780866589/scratchpad/gl.py` and `/tmp/claude-1000/s/099780866589/scratchpad/inv.py`.

## 0. Summary

A code land on this repo usually costs 8 to 35 minutes of wall time, and often much more, for three reasons:

1. **Every attempt is rebuilt from cold.** Each branch land builds 1 to 3 fresh candidate checkouts of a 14,876-file
   tree, runs the regeneration twice (cargo fmt, `npm run build:skills`, selectors, census, authority render), and
   compiles `cargo test` into a private, empty Cargo target per candidate (measured 1 min 43 s and 4 min 29 s of
   compile in two failed gates on 2026-12-12 and 2026-12-11).
2. **Almost every commit to main throws the gates away.** The gate-reuse rule is all-or-nothing
   (`packages/supervision/rust/src/land.rs:3151-3186`): if main moved by any path that any gate's `when` names, all
   gates rerun. `plans/*/plan.md`, `plans/*/phase-*.md`, `plans/backlog/**` and `docs/**` are `when` globs of the cheap
   gates, so a backlog row or plan status commit forces cargo test and the Node gate to run again. 1,594 of the 1,819
   main commits (88%) invalidate reuse; 1,205 of those carry no code at all.
3. **Main moves every few minutes.** Median gap between main commits is 231 s (p25 67 s). In the 10 minutes before a
   code land, 64% of code lands saw at least one invalidating commit; in 20 minutes, 79%. After 3 lost races the land
   gates **under** the merge slot (`land.rs:33`, `MAX_RETRIES = 3`; `land.rs:2508`), which stops every other writer for
   the whole gate.

The lead's closing gate (`release check --worktree`) adds a serial Node, then Rust, then authority run behind a
machine-wide unbounded queue (`core/config-standard/release.yaml:10` `parallelChecks: false`).

## 1. The exact sequence of a land

### 1.1 Branch land (`fgos land --branch`), per attempt

Entry: `run_land` (`apps/fgos/src/wiring/supervision.rs:4358`) -> `land()` (`packages/supervision/rust/src/land.rs:787`)
-> `land_branch` (`land.rs:2230`) -> loop of `branch_attempt` (`land.rs:2427`).

| # | Step | Slot? | Code | Cost (evidence) |
|---|------|-------|------|-----------------|
| 1 | `sync_target`: fetch origin, fast-forward local main | no (takes the slot briefly only to settle a dead chain) | `land.rs:2435`, `sync_target` `land.rs:1621` | seconds |
| 2 | Resolve tips, footprint check, `merge_tree` conflict check | no | `land.rs:2440-2493` | seconds |
| 3 | `plan_outside_slot`: build gate candidate #1 (a new worktree checkout of 14,876 tracked files) | no | `land.rs:2604`, `gate_candidate` `packages/git/rust/src/land.rs:997` | not separately measured |
| 4 | Door files (backlog index, widens); if any, rebuild candidate #2 | no | `land.rs:2650-2690` | backlog-only branch lands took 234 s and 240 s total with only 15 s and 14 s of slot (Observe records 2026-12-11/12) |
| 5 | Regeneration if a landed path matches `land.regenerate.when` (src, apps, packages, bin, scripts, core, domains, ...): `cargo fmt --all && npm run build:skills && export-command-selectors && git-one-door-scan --write-census && fgos authority render`; if it changed files, rebuild candidate #3 and run it **again** to prove it stable | no | `land.rs:2700-2725`; command in `.fgos/config.yaml` `land.regenerate.run` | one regenerate log shows 15 s + 65 s of cargo compile (`.fgos/runtime/land/land-2524467-...-2.log`); runs 2x |
| 6 | Plan-marker check, `check_tests` | no | `land.rs:2735-2738` | ms |
| 7 | `run_gates` in config order, first red stops (`land.rs:2102`) | no (optimistic attempts 1-3); **yes** on attempt 4+ | | see 1.3 |
| 8 | `prepare`: take the target's merge slot (rank 20), re-read tip T' | slot taken | `land.rs:2537`, `prepare` `land.rs:~2330` | `slotWaitMs` |
| 9 | `drive`: if gates not reusable on T' -> release slot, count a lost race, back to step 1 | slot | `land.rs:2791-2810` | |
| 10 | Under slot: recompute door files; on mismatch `Regate`; if not reused, regenerate again (2x) | slot | `land.rs:2826-2945` | only on the slot-first path |
| 11 | Push pin ref, publish (fast-forward local main), release slot | slot | | `slotHeldMs` 10 s to 16 s on delivered lands (Observe, tickets) |
| 12 | Tail: remove worktree, delete branch, release candidate, journal scan, free retained chains and gate candidates | no | `land.rs:2238-2246`, `free_retained_candidates` `land.rs:~860` | one `--paths` tail 30 s; earlier hypothesis of 683 s (`plans/reports/analysis-261211-1052-land-tail-measures-and-friction-gap.md`) |

Retry policy (`land.rs:2249-2280`): up to 3 lost races gate outside the slot. From attempt 4 the land takes the slot
first and gates under it, holding it for regeneration plus all gates; target moves before that cost a re-read, up to 16
(`MAX_REREADS`, `land.rs:35`), then `land-retries-exhausted`.

### 1.2 Paths land (`fgos land --paths`), the 1,308 direct commits

`land_paths` (`land.rs:3831`) acquires the merge slot first (`land.rs:3845`) and holds it across sync, gates, commit
and push. Slot wait ceiling `BUSY_CEILING_MS` = 15 min (`packages/holder-lock/rust/src/lib.rs:18`, passed at
`apps/fgos/src/wiring/supervision.rs:5595`). Typical hold 5 s to 15 s; one 2026-12-12 paths land held the slot 231 s, of
which the plan-contract gate took 112 s (Observe `fgos.land.gate` record, 04:29 UTC).

### 1.3 What the gate runs (`.fgos/config.yaml` lines 323ff, `land.gates`)

All gates carry `when`, so a land runs only the gates its paths match. There is **no** full `npm test`, **no**
`cargo test --workspace`, **no** doctor in the land gate.

| Gate | Runs when the land touches | Measured cost |
|------|---------------------------|---------------|
| `node scripts/plan-contract-check.mjs {plans}` | `plans/*/plan.md`, `plans/*/phase-*.md` | seconds; 112 s once under load |
| `fgos authority check --diff {base}` | src, bin, packages, apps, domains | under 1 s (installed host, report 2026-12-11) |
| `node scripts/check-decision-citation-drift.mjs` | `plans/backlog/**`, `docs/**` | seconds |
| `cargo fmt --all --check` | `*.rs` | seconds |
| `node scripts/export-command-selectors.mjs --check` | src, apps, packages, bin, scripts | seconds |
| `node scripts/run-tests.mjs` + 7 fixed test files + `{tests}` | src, apps, packages, bin, scripts, test | 10 s dev compile + 34 s to 46 s tests (11 failure logs, `.fgos/runtime/land/`) |
| `cargo test {crates}` (changed crates) | `*.rs` | compile 1 min 43 s (2 crates) and 4 min 29 s (5 crates incl. `fgos`) cold, then tests 3 s to 7 s |

Cold compile cause: each candidate builds into its own empty target
`.fgos/runtime/land/cargo-target/candidates/<candidate>` (`candidate_cargo_target`, `land.rs:934`), chosen on
2026-12-09 after measuring only `fgos-supervision` (25 s cold vs 7 s warm,
`plans/261209-0854-land-and-disk-reliability/reports/target-isolation-measure.md`). For the `fgos` app crate the cold
cost is minutes, paid on every attempt, including every retry.

### 1.4 The closing gate: `fgos release check --worktree <path>`

`run_checks_in` (`packages/session-host/rust/src/release.rs:955`) makes a fresh check checkout of the worktree's HEAD
and runs the recipe checks (`.fgos/config.yaml` `release.checks`) one after another, because
`parallelChecks: false` (`core/config-standard/release.yaml:10`):

1. `node scripts/test-affected.mjs run --only node -- --test-concurrency=6` (behind the machine-wide `full-suite` kernel
   lock, unbounded wait, `scripts/lib/full-suite-queue.mjs`; builds the addon and `cargo build --release -p fgos -p fgctl
   -p fgos-node-addon` first),
2. `node scripts/test-affected.mjs run --only rust` (cargo test of affected crates, another dev build),
3. `fgos authority check --all --record`.

`plans/reports/review-261211-2125-release-run-duration.md` found the selector still picks 426 of 505 Node test files a
day after a release, a bug that widens any `apps/fgos-gateway` change to the whole workspace, and an import hotspot
(`scripts/git-one-door-scan.mjs`) that reaches 196 test files. The last whole-suite record is 461 s wall, 5,469 CPU-s.

## 2. Real timings from records

Sources: Observe records `.fgos/observe/records/*.jsonl` (`fgos.land.attempt`, written since 2026-12-11; 28 records on
this machine), head tickets `.fgos/runtime/head-tickets/*/*.json` (80 land tickets retained, mostly 2026-11-27 and
2026-12-09/10; older ones pruned), 37 failed-gate logs in `.fgos/runtime/land/`, the measured table in
`plans/discussions/ds-aj3jnoasai-merge-slot-hold-time/DISCUSSION.md` row 3, and git history.

### 2.1 Distributions

| Measure | Value | Source |
|---------|-------|--------|
| Branch land delivered, ticket time, 2026-12-01..07 | n=263, p50 301 s, p90 454 s | ds-aj3jnoasai row 3 |
| Branch land refused, same week | n=294, p50 175 s, p90 397 s (more refused than delivered: 53% refusal) | same |
| Paths land delivered, same week | n=340, p50 36 s, p90 126 s, max 463 s | same |
| Branch lands' total wall time in 6.5 days | about 36 h | same |
| Delivered branch lands since 2026-12-11 (Observe) | 19 s, 234 s, 240 s, 480 s (1 retry), 1,190 s, 2,099 s | Observe |
| Refused branch lands since 2026-12-11 | regenerate-failed 214 s, 364 s, 1,072 s; gate-failed 425 s, 668 s, 910 s; dirty-overlap after 2,132 s | Observe |
| One branch (`integrate-land-fixes-261211`) | 4 attempts, 1,072 + 2,132 + 910 + 2,099 s = 1 h 44 min of land time | Observe |
| Retained tickets 2026-11-27 | delivered code lands 6.4, 7.1, 14.5, 19.2, 24.4, 26.6, 32.6 min (retries 0, 0, 1, 2, 3, 3, 2); `land-retries-exhausted` after 26 and 41 min | head tickets |
| Slot held, delivered | 10 s to 16 s branch; paths 5 s to 38 s, one 231 s | Observe, tickets |
| Branch tip commit to land merge commit (upper bound, includes review) | all merges n=511 p50 6.9 min, p75 19.2, p90 56.9; code merges n=386 p50 8.4, p75 22.2, p90 60.8 | git |

### 2.2 Refusal reasons (retained tickets, 80; plus Observe 28)

Tickets: delivered 41; `merge-slot-busy` 11 (old 30 s wait, now 15 min); `resource-recovery-required` 8; `exit-1` 4
(median 390 s each); `main-checkout-dirty-overlap` 3; `land-conflict-aborted` 2; `land-retries-exhausted` 2 (26 and 41
min); one each of `land-paths-empty`, `capacity-held`, `hook-refused` (174 s), `land-backlog-index-failed`,
`land-remote-outcome-unknown`, `land-target-ahead`, `foreign-staged-index`.

Observe since 2026-12-11: `land-regenerate-failed` 3 (the regeneration "not stable" fault fixed 2026-12-11 by running
cargo fmt first), `land-gate-failed` 3, `main-checkout-dirty-overlap` 3, `capacity-held` (low disk) 4, `land-paths-empty`
2.

Failed-gate logs by gate (37): run-tests 11, export-command-selectors/regenerate 11, cargo fmt 5, cargo test 4,
plan-contract-check 4. The cargo tests that failed did so on single tests after 1.7 to 4.5 min of compile.

### 2.3 Main traffic (15 days)

- 1,819 first-parent commits on main (121 per day); 511 land merges, 1,308 direct (paths-land) commits.
- By paths: 393 touch code (21.6%), 950 `plans/` only, 378 `plans/backlog` only, 25 discussions, 73 other docs.
- Per active hour: p50 5 commits, p90 14, max 26. Code lands per active hour: p50 2, p90 4, max 8.
- Gap between consecutive main commits: p10 28 s, p25 67 s, p50 231 s.

## 3. How often one land invalidates another

- **Invalidating commits.** A commit invalidates a passed gate set when it touches any gate `when`, any
  `land.regenerate.when` or any regenerated file (`reusable`, `land.rs:3151-3186`). 1,594 of 1,819 main commits (88%)
  do; 1,205 of them change no code (plans, backlog, docs) and yet force cargo test and the Node gate to run again,
  because the rule drops *all* passed gates when *any* gate's `when` matches.
- **Exposure of a code land.** With a gate time of 10 min, 64% of code lands (243/382) had at least one invalidating
  commit land in that window (mean 1.21, p90 3); with 20 min, 79% (mean 2.55, p90 6); with 5 min, 34%.
- **If only code-touching commits invalidated** (per-gate reuse), the 10-min exposure falls to 34% and the 20-min
  exposure to 53%, and even then only the matching gates would rerun.
- **Expected attempts.** With a lost-race chance p of 0.64 to 0.79 per attempt, the expected attempts are 2.8 to 4.8,
  so a code land often reaches the 4th attempt, which gates under the slot and blocks every other writer (paths lands,
  backlog writes, `--catch-up`, discussion claims) for the whole regeneration plus gates (minutes). The 2026-11-27
  tickets show exactly this (retries 2 to 3, two `land-retries-exhausted`).
- **Queue depth.** Code lands rarely overlap each other: of the time any code land window (last 30 min before its
  merge) is open, 77% has one, 16% two, 5% three, max 5. The contention is code lands against the stream of non-code
  commits, not code against code. There is no queue: each land polls, fetches and retries on its own.

## 4. Root causes and top 5 fixes

Root causes, in order of weight:

1. All-or-nothing gate reuse plus cheap-gate `when` globs on plan and backlog paths turns 1,205 non-code commits into
   full re-gates of code lands.
2. Cold per-candidate builds: private Cargo target per candidate, up to 3 candidate checkouts per attempt, double
   regeneration per attempt, repeated on every retry.
3. Very high non-code write rate to main (1,308 direct commits in 15 days, 87 per day) through the same slot and the
   same invalidation path; `core/instructions/writes-to-main.md` exists but the rate did not fall (still 5 per active
   hour p50).
4. Optimistic retry without a queue: after 3 lost races the land serialises everyone under the slot for the full gate.
5. The closing gate runs Node, Rust and authority one after another behind an unbounded machine-wide queue, with a
   test selector that picks most of the suite.

Top 5 fixes (all improve existing mechanisms; RUL104 compliant except where marked):

| # | Fix | Where | Expected gain |
|---|-----|-------|---------------|
| 1 | **Per-gate reuse.** In `reusable`, rerun only the gates whose `when` matches the moved paths, keep the rest passed; a move that hits only plan or backlog paths reruns plan-contract and citation-drift (seconds), not cargo test or run-tests. | `land.rs:3151-3186` | Removes the re-gate cost for 1,205/1,594 (76%) of invalidating commits; a lost race costs seconds instead of 5 to 20 min; slot-first under-slot gating becomes rare. Largest single gain: plausibly halves median code-land time and removes most `land-retries-exhausted`. |
| 2 | **Warm, content-keyed builds.** Replace the empty private target with a per-candidate copy-on-write clone of a warm base target (or sccache keyed by content), and cache the regeneration output keyed by the tree hash of its inputs instead of running it twice per attempt. | `candidate_cargo_target` `land.rs:934`; `regenerate` `land.rs:3261`, `land.rs:2700-2725` | 1.5 to 4.5 min of compile and 1 to 2 min of regeneration saved per attempt, multiplied by the 2.8 to 4.8 expected attempts. |
| 3 | **Fewer non-code commits on main.** Batch portfolio writes (backlog rows, plan status, supervisor/secretary/lead notes) into one paths land per checkpoint, or keep backlog facts only in the event store (the work-item door already renders them). | `writes-to-main.md` enforcement; secretary/supervisor/lead skills | Main commit rate down by up to 70% (1,308 of 1,819 are direct non-merge commits); fewer invalidations even without fix 1; fewer slot waits for paths lands. |
| 4 | **Gate-result cache keyed by tree hash, and no slot-first full gate.** Record "gate G green on tree X" (or on the subtree of G's `when` inputs); a retry or a second land with the same input tree skips the gate. With fix 1 this makes the slot-first fallback hold the slot only for re-merge and push. Also move a paths land's gates before the slot, or make plan-contract-check fast (112 s seen inside a 231 s slot hold). | `land.rs:2508`, `drive` `land.rs:2791`; `land_paths` `land.rs:3845` | Slot hold stays at about 10 to 15 s in all cases; no writer waits minutes behind another land. (A new cache is a new mechanism: owner choice.) |
| 5 | **Closing gate in parallel and narrower.** Set `parallelChecks: true` for this project (Rust lane next to Node lane), fix the `apps/fgos-gateway` widening bug and the `git-one-door-scan` import hotspot, rerun a single red file once before failing. | `core/config-standard/release.yaml:10`, `.fgos/config.yaml` `release`, `scripts/test-affected.mjs` | Critical path becomes max(Node, Rust) instead of the sum; the 2026-12-11 review estimates 25 to 40 min saved per release run; fewer full reruns on flakes. (Parallel lanes and rerun-once add behaviour: owner choice, already asked in that review.) |

Smaller items worth noting: build 1 candidate per attempt instead of up to 3 (rebuild after door files and after
regeneration, `land.rs:2689`, `land.rs:2716`); the fixed overhead of a backlog-only branch land is about 220 s outside the
slot (234 s total vs 15 s slot), which the tail steps now measured in `tailSteps` should explain once more records exist.

## Unresolved

- No per-step timing exists for the outside-slot part of a branch land (candidate checkout, door files, regeneration);
  Observe records only total duration, slot hold, retries and passed gates, and only since 2026-12-11 on this machine.
  Lands from other machines leave no records here.
- Head tickets older than about two weeks are pruned; the 2026-12-01..07 distribution comes from the discussion's
  measurement, not re-measured here.
- The merge-commit lag (tip to land) includes review time, so it is an upper bound on land time, not a gate time.
- The cost of building a candidate worktree (14,876 files, 5.7 GB working tree including ignored output in the main
  checkout) was not measured directly.
