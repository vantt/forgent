# Phase 9: Integration

Owner decision, 2026-12-24 21:03 (+07), option A of `q-biw7t6hjiq`: phase 9 gets a fourth case of at most 8 runs, 4 of
them writing. The writing cap rises from 29 to 33; the total stays 100 runs. Main deleted the generated census
(`546a36b868`), and the runner refuses to commit the deletion of a conflicted file, so the first writing run deletes
`packages/git/contracts/mutation-census.v1.json` on a clean branch cut from `2a6e509d25`, and the second merges main.
The other two are only for a real defect the closing gate finds. The full closing gate runs on the merged tree. The code
to land is on `free-agent-slots-per-machine/p09c`. Do not regenerate the census: where a text below says so, this
decision replaces it.

Owner decision, 2026-12-24 14:58 (+07), option A of `q-2ju26xpxok`: phase 9 gets a third case of at most 8 runs, 4 of
them writing. Each writing run brings the newest main in and regenerates the census, or fixes one real defect. The full
closing gate runs again after every merge. The plan's writing cap rises from 25 to 29; its total stays 100 runs. The
code to land is on `free-agent-slots-per-machine/p09`, at `2e616c0e69` when this was written.

Owner decision, 2026-12-24 07:20 (+07), option A of `q-audx6up7pq`, answered in the lead's session after the question
had defaulted: phase 9 gets a new case of at most 8 runs, 4 of them writing, to bring main in, regenerate the census and
fix what the closing gate finds. The plan's total stays 100 runs, 25 of them writing. The writes stay inside the plan
footprint, which includes `packages/git/contracts/mutation-census.v1.json`.

What is left: steps 1 and 2 of the first merge are done on `free-agent-slots-per-machine/p09` (`86b11b36f2`); bring the
newest main into that branch, then steps 3 to 6. State of the last gate: `reports/phase-09-integration.md`.

Prove the combined tree on the plan branch, then land once.

## Inputs

- `plan.md` (criteria, host steps, risks), the return notes of phases 1 to 8.
- `domains/coding/AGENTS.md` "Pre-land verification".

## Files this phase may write

`plans/261222-1321-free-agent-slots-per-machine/reports/phase-09-integration.md`

## Steps

1. Bring the plan branch together: merge phase 6's branch (it carries phases 1 to 7), then phase 8's branch, then the
   target, each through `fgos run --sync`; the runner commits. Resolve the merge with the target by the rulings below,
   run the project's regenerate command and keep what it changed.
2. Read the combined diff for what no single phase sees: every start door asks the pool once; no caller still reads
   `workerSlots.ceiling` as the machine's limit while a level is measured; no text still says a lead takes no lane
   (`rg -n "a lead and a nested dispatch take none|a head session and a nested dispatch" core docs/platform packages`).
3. Check that no path waits for a seat while it holds `lane-door`. Run `fgos coding verify --base <target>`, then the closing gate `fgos release check --worktree <path>`; the answer
   that counts is `noNewRed`.
4. Write the report: each criterion with its proof (test name and result), skipped tests, and red that was already on
   the branch point.
5. Land `fgos land free-agent-slots-per-machine/p09c` (the `/plan` branch holds none of the code).
6. In the closing report, name the live proof of criterion 10 as one follow-up owned by the supervisor, due 24 hours
   after activation, with its two checks (`fgos slots --json` shows a level change after activation; a hint to a machine
   publishing 0 was claimed by the other; a confined worker's test run
   appears in `<stateRoot>/capacity/runs.jsonl`). Ask that the release be activated on both machines close together (F6).
   List criteria 8 and 9 under `## Named debt` if unmet, each naming the source row `p-ylxxt3ehx3`, and add that row to
   `keepOpen` before `done`.

## Merge rulings (target at `95a47330cb`, five conflicted files)

Keep the behaviour of both sides everywhere; a file under `.fgos/` keeps the target's version.

- `apps/fgos/src/wiring/supervision.rs`, `start_hold`. One order for every record. (a) With no level measured,
  `resource_hold` answers first, as on both sides. (b) `no_room` is defined next, as on this branch. (c) Then the
  target's discovery branch (a capability record whose item is in `seamed`): out of rounds answers `None`; otherwise
  `no_room()` answers before the `supervisor.maxDiscoveries` place is claimed, because a discovery runs on a worker seat
  and a start without room must claim no place; otherwise `claim_discovery_slot`. (d) The lead, planner and last
  branches stay as on this branch. One test proves (c): with a level and no free worker seat, a discovery record is
  held `resource-held` and the next discovery with room still gets its place.
- The same file, the round cap: use the target's helper `at_round_cap(&players.rounds, record, need)`; drop the inline
  copy.
- `apps/fgos/src/wiring/doctor/mod.rs` and `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`:
  the merged `packages/distribution/contracts/doctor-registry.v1.json` is the inventory. State its real counts and keep
  the rows of both sides in both lists.
- `docs/platform/supervision/spec.md` history: keep the entries of both sides.
- `packages/host-runtime/contracts/command-manifest.json`, `presence`: keep `"effect": "write"` of `heartbeat`, keep
  `measure`, and give `measure` the effect the target's rule for the field asks for (it writes its sample and level).
- What merges without a conflict but may not compile: a new caller that lacks a field this plan added, or a changed
  signature.

## Verify

`fgos coding verify --base <target>` is green and `fgos release check --worktree <path>` answers `noNewRed`.

## Rollback

Before the land: nothing outside the branch changed. After it: the single revert described in `plan.md`.
