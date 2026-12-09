# Planner report: land door correctness and disk reliability

Plan: `plans/261209-0854-land-and-disk-reliability/` (`status: draft`, `blockedBy: []`, 5 phases, 3 waves).
Nothing landed, committed or set `ready`. Draft check: `node scripts/plan-contract-check.mjs --plan ...` prints `ok`
(the script has no `--ready` flag, so the ready shape was not run). `fgos resource-check --plan` and `--portfolio` run
clean for this plan: critical path 5 -> 2 -> 1, wave 3.

## Rows kept (verified against main code, 2026-12-09)

| Row | Phase | Finding |
|---|---|---|
| p-emk3d4batf | 1 (wave 1) | Confirmed. `Land::regenerate` in `packages/supervision/rust/src/land.rs` pushes a `LandFile` for every compared file (literal and glob branches) and returns all of them when one differs. Fix: push only when `now != committed`. |
| p-pxkuwxapom | 2 (wave 2, after 1: same file) | Confirmed. `run_logged` exports one `LAND_CARGO_TARGET` for all candidates; an existing test pins the sharing and gets rewritten. Phase measures first (private target vs shared vs refresh-sources-under-lock), then picks by a written rule (private target if cold cost over warm is at most 5 min and it fits the budget, else the lock option), in one function so the paused compile-once row (p-vyzy7isj3z) is not closed. |
| p-ljaclc576t | 3 (wave 1) | Half fixed by group 1 (reap now keeps head targets and trims them). Remaining: the resolver creates head dirs with no `CACHEDIR.TAG` (cargo does not write it into an existing dir), `trim_to_budget` silently returns within-budget for a marker-less dir, and a closed head's dir is never removed. Fix: marker at creation, reap removes idle unused head dirs older than existing `cleanup.ttlDays` (no new key). |
| p-y36wy2jlhv | 4 (wave 1) | Half confirmed. `sweep_check_checkouts` (`apps/fgos/src/wiring/supervision.rs:2141`) drops `ReapReport.errors` into the bare `reap-failed`. Whether a settled clean checkout is removed is unproven; phase reproduces first and fixes where the cause is. |

## Rows dropped, with evidence

- p-sejldapfcy: already fixed. `.fgos/config.yaml` `land.gates` has `cargo test {crates}` (commit 908849d6b7, owner decision q-4xaqvkcthy) with a test in `packages/supervision/rust/tests/land.rs`. Phase 5 closes the row.
- p-zq4qwimpfz: fixed by `land.regenerate` (`... --write-census && fgos authority render && cargo fmt --all`, files cover census and Rust globs, `cargo fmt --all --check` kept as backstop). What kept it alive was the wal-record-too-large refusal (row 1), so phase 1's proof covers it. No pre-push check added (RUL104). Phase 5 closes the row.

## Overlaps and how resolved

No `blockedBy`: contract says a shared file is never a reason to wait, and the land merges trunk. Avoided entirely: `docs/platform/git/spec.md`, `inspect.rs`, `source_payload.rs`, `build-rust-distribution.mjs`, `release-tree.test.mjs`, `.fgos/config.yaml`, `wal.rs`, `incidents.rs`, `packages/git/rust/src/land.rs`.
Advisory overlaps (different functions, met at land): `packages/supervision/rust/src/land.rs` + tests (draft plan 261208-1813 phase 3, `--paths` land; running 261208-1033, whose land phase is done); `supervision.rs`, `supervision_verbs.rs`, `head_request.rs` (umbrella, 261208-1033); `confinement/**` (261208-1033 phase 3, parked; this plan touches only `head_cargo_target_resource`); `supervision.md` and `run-supervisor` specs (one writer, phase 5, last wave). Note: 261208-1813 now lists `packages/supervision/rust/src/land.rs` in its footprint, which the task brief did not mention.

## Open questions / concerns

- No owner questions. Judgment calls the owner may want to veto: head reap reuses `cleanup.ttlDays` (7 days) as the "closed" signal rather than asking Identity which roles are live; phase 2's 5-minute threshold is the planner's number.
- Phase 3 may need a shared `CACHEDIR.TAG` constant across the execution engine and distribution crates; the phase tells the implementer to check layering and fall back to a test-pinned copy if no common lower crate exists.
- Host-step rows were not checked with `fgos can-i` (it fails on this machine: "operation can-i.decide not found in catalog"); the plan says the land machine validates them before `ready`.
- Idea recorded for the owner, not planned: seed a candidate target from the warm shared target.
