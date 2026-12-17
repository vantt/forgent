# Phase 5r: program close (2026-12-17)

Measured on branch `plan/hnr-lp2` (land point 2: phases 5f-rest, 5l–5r on top of land point 1, which is on main at
`e69ffc92a5`). Land point 2 goes to main as one fast-forward push. Base of the program count: `74d843425c` (phase 0).

## 1. Program acceptance (6–10)

| # | Command | Output | Verdict |
|---|---|---|---|
| 6 | `grep -lE '^retiredBy:.*\b(S7\|S6b)\b' packages/component-authority/model/doors/*.yaml` | nothing | pass |
| 6 | `grep -cE 'bridge:S(6b\|7)' packages/distribution/contracts/doctor-registry.v1.json` | `0` (14 at base) | pass |
| 6 | S6b/S7 jobs in `NAMED_DOOR_DEBT` (`test/architecture.test.mjs`) | none | pass |
| 7 | `grep -c '"legacy-cli"' packages/host-runtime/contracts/command-routes.json` | `0` (55 at base) | pass |
| 8 | `git ls-files 'src/*.mjs' 'bin/*.mjs'` | nothing (249 files at base); `src/` and `bin/` hold no tracked file | pass |
| 9 | H1–H7, C5 | §2 below | pass |
| 10 | second grep (`261121-2110\|reports/`) | nothing | pass |
| 10 | first grep (owner prefix) | the nine `lasting:` rows only | pass, see note |
| 10 | `test/architecture.test.mjs` through the one-file test door | see §5 | pass |

Note on 10. The first grep predates the `lasting:` form that acceptance 6 itself asks for ("the row stays with a
`retiredBy` that names no step"), so it prints exactly the lasting rows and nothing else. Every non-lasting row names a
backlog id or an open plan. At close the eight rows that still named this plan (`#T7`) were repointed: five became
`lasting:` (their Node entries are gone), `kernel-lock-primitive` and `list-run-directories` name `p-eugmkzzdpa`,
`resolve-invocation-root` names `p-vj7naljiqw`. No row points at this plan once it closes.

## 2. HARDEN carry-over (acceptance 9)

| Item | Closed by | Source |
|---|---|---|
| H1 Workflow in Node | closed: Workflow is the `packages/workflow` crate; no Node Workflow file left | T6 3a–3k, land point 1 |
| H2 T9 211-module entry, PATH walkers | closed: `bin/fgos.mjs` deleted, the host is Rust-only | `84d165f7ae` (5p/5q) |
| H2 doctor 15 s vs 12 s | live-proof follow-up `p-ssablbty6c` | §4 |
| H2 H9b, Node `version` arm, did-you-mean copy, row catalog twice, H9d | already fixed | phase-00-recount §5 |
| H2 H9c admission gate | declined (owner, 2026-11-18) | phase-00-recount §5 |
| H2 first-run text in three places | declined: intended copies pinned by a test | `apps/fgos/src/main.rs` |
| H2 H11 canonical-JSON twin | declined: repo tooling stays a script; row `canonical-json-bytes` | 4f |
| H3 14 MUST fails | UX-01, RS-03 declined; CMD-08, DOC-02, INS-04 closed | phase-00-recount §5 |
| H3 `is_store_entry_name` | closed: one definition in `packages/distribution/rust/src/store.rs`, owned by `tests/store_entry_names.rs` | 4f |
| H3 `setup` pieces of D2 | already fixed | phase-00-recount §5 |
| H3 `doctor-bridge.mjs` | closed: deleted with the last bridged row; registry is Rust-only (126 rows) | 5p |
| H4 WORK ledger rows | closed: deleted with Work (decision 78) | 5m |
| H5 two reds | closed | phase-00-recount §1 |
| H6 session-host/rotation council | decision record | 1a |
| H7 S1 hook verdicts | closed: delete guard 1b, decision-question and `runner/hook.mjs` 5l | 1b, 5l |
| C5 stale T8 tier name | already fixed | phase-00-recount §1 |

## 3. One-door map, refreshed

81 door rows (85 at base). Every Node door listed in phase-00-recount §3 is gone: `src/` and `bin/` are empty, so
each job has only the Rust door named in its row. Rows deleted since base include `execution-s-node-seam` (the seam is
gone). The remaining non-Rust readers are repository tooling under `scripts/lib/` or shipped skill scripts, each held by
a `lasting:` row that says why. What is not yet one door:

- the node-addon crate (`packages/execution/node-addon`): no Node payload loads it any more; `p-eugmkzzdpa`;
- the mailbox record root beside the invocation-root door: `p-vj7naljiqw`;
- `parse-cli-arguments` and the legacy dispatch hook marker: `p-t5f7xzlpvc`, `p-vaf4iuuzlw`;
- the component `platform-foundations` owns no covered file since its Node helpers left: status `designed`,
  `p-iumxmviudu`.

## 4. Named debt

| Backlog | What | Criterion |
|---|---|---|
| `p-eugmkzzdpa` | delete the node-addon crate and its door rows | debt |
| `p-vj7naljiqw` | mailbox record root joins the invocation-root door | debt |
| `p-t5f7xzlpvc` | test planner reads its own call through the host argument parser | debt (acceptance 10 row) |
| `p-vaf4iuuzlw` | drop the legacy `dispatch-decide-hook.mjs` marker from the hook table | debt (acceptance 10 row) |
| `p-iumxmviudu` | decide the model shape of `platform-foundations` | debt |

Live-proof follow-ups, `[core][live-proof: fg-server2]`:

| Backlog | What |
|---|---|
| `p-b654jjrbmk` | acceptance 11: install the rc carrying land point 2 on fg-server2 with no Node on PATH; `fgos --version`, `fgos doctor`, `fgos backlog query ready` succeed |
| `p-ssablbty6c` | H2: re-measure `fgos doctor` wall time on the activated release against 12 s |

## 5. Suites (no new red against the branch point)

- `cargo test --workspace`: 6238 passed, 2 failed, 16 ignored. `model_checks::every_component_owns_something_or_points_to_a_plan_or_backlog_item`
  was new red from `f751cc10c4` and is fixed by `78cd54cd9c`; `test_supervisor_cancellation_path` is the known
  load flake (fails the same way on main under load).
- `npm test` at `78cd54cd9c`: 1596 tests, 1582 pass, 12 fail. Two were new red from `f751cc10c4` (tests that walked the
  deleted `src/`: `test/cli/command-registry.test.mjs`, `test/state/events-legacy-absence.test.mjs`), fixed at close.
  The other ten failed with EDQUOT on /tmp or timed out under load; rerun alone with the fixed files and
  `test/architecture.test.mjs` (132 tests): all pass after two door-check assertions that pinned the old `#T7`
  retiredBy text were moved to `^lasting:`.
- `test/architecture.test.mjs` through the one-file test door: 92 of 92 with the two fixed files.

## 6. Net Δ (base `74d843425c` → land point 2, outside `plans/`)

- 2,152 files changed, +128,745 / −257,501 lines; 618 commits.
- `.mjs`: +5,646 / −174,241. `.rs`: +93,109 / −38,975.
- `src/` + `bin/`: 249 tracked files → 0. Door rows 85 → 81. Doctor rows bridged to Node 14 → 0.
