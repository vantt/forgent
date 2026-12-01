# Tier-2 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3). Spot-checked by the shaper: D2 (git node-addon Cargo.toml links tier 3-5 crates).

# Tier-2 scan (git, terminal-control, session-rotation), 2026-11-30

Tier 2 has 56 items in all. Most of them are open Git backlog rows. Only one row is already done on main (p-k6apgwaddh). Nine branches and two plans are stale because their work has already landed on main. No open discussion is about a tier-2 component. Six defects in the model and the specs are not recorded by any item, and the largest is that the Git node addon (tier 2) links crates from tiers 3 to 5. I changed no files.

I took each tier's paths from `packages/component-authority/model/components.yaml`, plus each component's `source:` entries:
- **git:** `src/git/`, `packages/git/{rust,node-addon,contracts}`
- **terminal-control:** `src/terminal-control/`, `packages/terminal-control/{rust,contracts}`
- **session-rotation:** `src/session-rotation/`; `rotate.mjs` is a tier-5 use-case exception

Ring values are inferred: git = driver, terminal-control = driver, session-rotation = launcher. Every item is core domain scope, and I found no `domain-leak`. Git, terminal-control and session-rotation all have hexagon layer `infra`.

## Items

| id | kind | component | stack/hexagon/ring/domain-scope | origin month (+how) | state | evidence (commit, file:line, test) | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-35qnlm4om2 | row | git | 2/infra/driver/core | 2026-11 (-S → 11-15) | open | `packages/git/rust/src/driver.rs:388` calls `require_floor()` before `resolve_topology` | – | – | real-work S |
| p-5pdhc3hexl | row | git | 2/infra/driver/core | 2026-11 (created 11-29) | open | `driver.rs:22` `static GIT: OnceLock`; the program is resolved process-wide in `build()` at `:297-305` | – | – | real-work S |
| p-svch6wlwn3 | row | git | 2/infra/driver/core | 2026-11 (-S → 11-15) | half-done | `topology_at` is disk-only (`driver.rs:375-380`), commit `fbb341331d` (11-15), test `invocation_root.rs:464` `a_root_read_never_creates_the_state_root…`. Still unverified: "no process spawned outside a repo" and "`gate-bypass show` creates nothing". The row's area text says a lazy driver is still open. | – | – | close the topology part; real-work S for the rest |
| p-t7lplkrfue | row | git | 2/infra/driver/core | 2026-11 (-S → 11-16) | open | Addon entries remain at `node-addon/src/git.rs:238,252`. Test callers remain: `test/git/worktree-recovery.test.mjs:11`, `commit-parent-death.test.mjs:75`, `direct/merge-gate.test.mjs:454` | – | – | real-work S |
| p-wwjdxn3mgx | row | git | 2/infra/driver/core | 2026-11 (created 11-29) | open | `land.rs:1228-1230` wrapper; its only caller is `tests/pending_op_liveness.rs:106` | – | – | real-work S |
| p-4ivt56ugjp | row | git | 2/infra/driver/core | 2026-11 (-S → 11-21) | open | `land.rs:~1215` still runs `reset -q --mixed <parent>` (no Refs CAS, no WAL) | – | – | real-work M |
| p-2xeig6lt7n | row | git | 2/infra/driver/core | 2026-11 (created 11-19) | half-done | Cleanup of a failed prepare via `remove_failed_candidate` (`land.rs:748-795`), commit `5d9e0b27ad`, 11-19 14:24. The row was filed at 14:29 (`5b2a0c7aaf`). There is no test that fails between the candidate commit and `wal.begin`; the only test, `tests/land.rs:1101`, fails after begin. | – | – | real-work S (owning test) |
| p-7aqs6rhb2k | row | git (scanner in unowned `scripts/`) | 2/infra/driver/core | 2026-11 (created 11-15) | stale | The census no longer has entries for `agent_hooks.rs`, so the symptom is gone. No seeded joined-path probe exists in `test/fixtures/git-one-door/`. Whether the resolver itself was fixed is unverified. | – | – | real-work S (seed test) or drop |
| p-vcoaluq6ix | row | git (unowned `scripts/`) | 2/infra/driver/core | 2026-11 (-S → 11-09) | open | `mutation-census.v1.json` still lists 73 `.agents/skills/**` files | – | – | real-work S |
| p-vjf66nirrr | row | git (unowned `.githooks`) | 2/infra/driver/core | 2026-11 (created 11-18) | open | `.githooks/pre-commit:467` still runs one `cat-file blob` per staged file in the census check (the doc gate at `:555` is batched) | – | – | real-work S |
| p-rjtloumx6o | row | git (unowned `scripts/`) | 2/infra/driver/core | 2026-11 (created 11-18) | open | `scripts/git-one-door-scan.mjs:2002` resolves a Rust `let`/`const` with one regex over the whole file | – | – | real-work S |
| p-ez232qhrbo | row | git | 2/infra/driver/core | 2026-11 (-S → 11-15) | open | `driver.rs:26` keeps one `git-floor-verdict.json` record. Its key (`:1557-1569`) includes `hostVersion` and the `probeCode` digest, so each build evicts the other. | – | p-w26qcthj37 | real-work S |
| p-kum6n4k3wf | row | git | 2/infra/driver/core | 2026-11 (created 11-19) | half-done | Temp fallback for an unwritable root landed in `5ee387d787` (11-29), `driver.rs:1617-1624`, test `a_floor_probed_in_temp_is_not_recorded…`. The key is still not reduced (`:1557-1569`). | – | – | real-work S |
| p-w26qcthj37 | row | git | 2/infra/driver/core | 2026-11 (created 11-17) | half-done | The same `5ee387d787` fallback applies. There is no proof that the census scan runs to the end in a seat sandbox. | – | – | real-work S (proof) |
| p-io2gcpqudb | row | git | 2/infra/driver/core | 2026-11 (-S → 11-15) | open | `open_at` (`driver.rs:358`) and `trusted_root_at` (`:367`) still call `Self::new`, which creates the root (`:272-277`). So does `incidents.rs:326`. | – | – | real-work M |
| p-wzpwaigt6j | row | git (+distribution) | 2/infra/driver/core | 2026-11 (-S → 11-15) | open | `packages/distribution/rust/src/lib.rs:213-214` uses `open_at` + `resolve_commit_ref`, which spawns Git | – | – | real-work S |
| p-yp3akvwsvx | row | git | 2/infra/driver/core | 2026-11 (-S → 11-15) | open | `invocation_root.rs:337` `scratch()` roots fixtures in bare `temp_dir()` with no guard | – | – | real-work S |
| p-xkkoaq6eoh | row | git (root door) | 2/infra/driver/core | 2026-11 (created 11-19) | open | Under `CallerTree`, `invocation_root.rs:186-194` still answers `found:false` with no refusal | – | – | real-work M |
| p-yx3a7mmhz6 | row | git | 2/infra/driver/core | 2026-11 (created 11-26) | half-done | Mitigation only, `5634eea947` (11-26): `WAL_SCAN_BOUND` raised to 1M (`wal.rs:17`), a warning at 100k (`:20`), doctor warning at `doctor/git.rs:379`. There is no archive door and no days-left figure. | – | questions/event-store writes on busy machines | real-work M + owner decision |
| p-djrgdijd2c | row | git | 2/infra/driver/core | 2026-10 (-S → 10-23) | open | No housekeeping compaction for Worktree/Refs chains (no `compact` call in `worktree.rs`/`refs.rs`) | – | – | real-work M |
| p-t5cqbsbdnd | row | git | 2/infra/driver/core | 2026-11 (created 11-18) | open | `worktree.rs:1164-1170` proves delivery only by ancestry, with no content-reachability check | – | – | real-work M |
| p-qyngb673pm | row | git (placement unverified: the fix may be a host verb only) | 2/infra/driver/core | 2026-11 (created 11-23) | open | The catch-up door exists (`land.rs:1230`, `session_write_publish.rs:346`, `e4ab2a223b`). No verb routes a plain sync through it, and there is no sync-vs-land test. | – | release-landing sessions | real-work M |
| p-ojh4dcf6f2 | row | git | 2/infra/driver/core | 2026-11 (-S → 11-09) | open | No skip-worktree field in `inspect.rs` | – | – | real-work S, or OPC close |
| p-imgwkzc7zs | row | git | 2/infra/driver/core | 2026-11 (created 11-26) | open | Code at `land.rs:588-597` `materialize_committed_state`; there is no skip-worktree test in `tests/land.rs` | – | – | real-work S |
| p-k6apgwaddh | row | git | 2/infra/driver/core | 2026-11 (created 11-19) | already-done-on-main | `d982cc4a2b` (11-19 16:42), `refs.rs:160-166` `resource-busy`, test `pending_op_liveness.rs:121` `a_live_writers_pending_operation_answers_busy_and_a_killed_one_recovery_required` | – | – | close-with-evidence |
| p-ip5m4sbzyd | row | git (+host doctor) | 2/infra/driver/core | 2026-11 (created 11-26) | half-done | The owner-confirm form landed in `70138a9733` (11-26), `apps/fgos/tests/git_recover_confirm_dead.rs`. Doctor still says only "WAL listing is incomplete" (`doctor/git.rs:351`). The fg-server1 clearance is unverifiable. | – | – | real-work S (doctor wording) |
| p-dgsxugpdgd | row | git | 2/infra/driver/core | 2026-11 (created 11-25) | half-done | Dead-writer recover landed in `27ca79a371`, 44 min before the row; tests at `tests/incidents.rs:475,583,659`. No test for a pending `remote-<pid>` operation (ids come from `publication.rs:1375`). | – | – | real-work S |
| p-5nma4otpmf | row | git | 2/infra/driver/core | 2026-11 (created 11-29) | open | `land.rs:372-376` refuses when a dirty path matches the footprint even if the branch does not write it | – | – | real-work S |
| p-7ww4jlg745 | row | git (+distribution for bullet 3) | 2/infra/driver/core | 2026-11 (created 11-23) | open | `git-timeout` at `driver.rs:171,1422` carries no per-step timing | – | – | real-work M |
| p-jjusaqtge3 | row | git (cause unverified) | 2/infra/driver/core | 2026-11 (-S → 11-17) | open | `git-spawn-failed` at `driver.rs:1401`; the `identity/rust/tests/mint.rs:138,231` tests have no `#[ignore]` | – | – | real-work S (diagnose) |
| p-psi2tkvfxm | row | git | 2/infra/driver/core | 2026-11 (created 11-29) | open | `incidents.rs:56-62` `JournalFacts` gives counts only, not per-chain causes | – | – | real-work S |
| p-d2dc4f2e | row | terminal-control (+run-supervisor, execution) | 2/infra/driver/core | 2026-10 (created 10-20) | half-done | Tier-2 part done: `77ce9108c3` (10-22) `core.rs:629-697` + test `core_failures.rs:569`; `065cc620aa` (10-21) test `supervise_terminal_fake_herdr.rs:187,299`. "Falls back like a provider limit" (execution) and the proven cause are unverified. | – | – | close the tier-2 part; re-map the rest to execution |
| p-auypprszfz | row | session-rotation (`rotate.mjs`, tier-5 exception) | 2(5)/use-case/launcher/core | 2026-11 (created 11-22) | half-done | Done-when 1 landed in `3224d9ed48` (11-23), `rotate.mjs:559-580`, test `rotate.test.mjs:787`. The shared pool (2) and the fixture showing the next worker avoids the account (3) are unverified. | – | – | real-work S |
| p-lkbkcthzmi | row | session-rotation (`rotate.mjs`) | 2(5)/use-case/launcher/core | 2026-11 (created 11-23) | half-done | Measure trace at `rotate.mjs:645` (`2c10a76a48`); threshold at `core/config-standard/sessionRotation.yaml:28-33` (secretary/supervisor soft 0.15). The token-cost measurement is not found. | owner decision | – | real-work S |
| p-kkkgpg6dzc | row | session-rotation (+session-host) | 2/infra/launcher/core | 2026-11 (created 11-18) | open | `src/session-rotation/rotate.mjs` (692 lines) and `handoff-store.mjs` (141 lines) are still Node, imported by `session-host/head-{request,stop,start}.mjs` | – | "plan 2 session-rotation" of settled ds-wham5txfkv (no plan dir), and the session-host Rust port | real-work L |
| plan 261018-0914-git-component-fgos-git | plan (running) | git | 2/infra/driver/core | 2026-10 (dir) | stale | plan.md header: "Phases 01–08 are done on main"; only owner-machine landing remains (unverifiable) | – | – | close-with-evidence |
| plan 261114-2051-rust-verb-migration-program | plan (running) | git (`src/git/main-checkout-delete-guard.mjs`) | 2/infra/driver/core | 2026-11 | half-done | S2-S4 landed (plan.md:78-80). S1 is not done: the Node verdict is still live (`src/git/main-checkout-delete-guard.mjs`, 505 lines; `bin/fgos.mjs:3483`), and no Rust handler was found | hexagon-violation (policy verdict sits in the infra Git dir; authority unsettled) | harden-next-round phase 1 decides its owner | real-work M |
| plan 261124-1026-harden-next-round (phase 1, T2–T3 session) | plan (draft) | session-rotation, git | 2/infra/–/core | 2026-11 | open | `phase-01-layer-t2-t3-session.md`; the plan dir has no reports | – | phases 2-6 | real-work L |
| plan 261106-1216-doctor-readiness-only | plan (running) | git, terminal-control (tier-2 phases) | 2/infra/driver/core | 2026-11 | stale for tier 2 | Phases 04, 06, 07 landed (plan.md:66-69, `85e081b59`). Only phase 09 (Work, tier 7) is open. | – | – | close the tier-2 part |
| harden/t2-p08-census-slices | branch | git | 2/infra/driver/core | 2026-10 | half-done | `git cherry` + for `c30a16440f` and `984847d5c2`; their subjects are not on main. Main still has `scoped_commit.rs:358,375` (legacy resource) and `publication.rs:849` (v1 receipt). Gated by the owner-machine census in plan 261023-0415 phase-08:45-48; that plan is `done`. | – | – | owner decision: land or drop |
| heads-stable-and-able/p06b | branch | session-rotation | 2(5)/–/–/core | 2026-11 | stale | Reworked on main as `23d6c85a02` (`resolveOrphan`, `rotate.mjs:372`) plus the doctor row `apps/fgos/src/wiring/doctor/session_host.rs:10` | – | – | drop |
| landing-load-dirty-main/p02 | branch | git | 2 | 2026-11 | stale | `9d77dc0193` = `228ef6e8d1`; the `d000a2dd06` content is on main at `land.rs:2062-2072` (`slot_lent`) | – | – | drop |
| landing-load-dirty-main/p04-r2 | branch | git | 2 | 2026-11 | stale | `0de696cc0d` = `814667dac6`; `1fa6dae9e5`'s line is on main at `land.rs:361` | – | – | drop |
| orchestration-skeleton/p16 | branch | session-rotation | 2 | 2026-11 | stale | Reworked as `e9138e2deb`; `HANDOFF_REASONS` includes `sleep` (`handoff-store.mjs:9`) | – | – | drop |
| sv/fix-dead-writer-recover | branch | git | 2 | 2026-11 | stale | Subject on main as `9d8e1c2412` | – | – | drop |
| sv/fix-land-dirty | branch | git | 2 | 2026-11 | stale | Subject on main as `2a4da5a87b` | – | – | drop |
| sv/fix-retained-chains | branch | git | 2 | 2026-11 | stale | Subject on main as `dac00201aa` | – | – | drop |
| sv/p07a | branch | git | 2 | 2026-11 | stale | Subject on main as `5f6992daa5` | – | – | drop |
| sv/p07a2 | branch | git | 2 | 2026-11 | stale | Subjects on main as `5b302e61cd` and `e66ae44881` | – | – | drop |
| sv/p14a | branch | git | 2 | 2026-11 | stale | Subject on main as `5a77a9a502` | – | – | drop |
| D1 | defect | git | 2/infra | – | open | The spec's Implementation line (`docs/platform/git/spec.md:8`) says the census test and V-GATE are "not complete" and that phase 08 proofs are still needed, and it says "implemented on Linux". In fact `test/git/one-door.test.mjs` exists (`10416a6b0b`, 10-20), §19 records phase 08 runs (`:1105`), the plan says 01–08 are done, and Windows custody landed in `41ae7d036c` (11-21). | – | – | real-work S (doc) |
| D2 | defect | git | 2/infra | – | open | `packages/git/node-addon/Cargo.toml` links fgos-event-store (3), session-host (3), agent-protocol (3), run-supervisor (4), execution (5), run-result (5) and checkout. Its `src/` has bindings for each (`event_store.rs`, `session_host.rs`, `execution.rs`, …). | upward-dependency, hexagon-violation | – | real-work M (move the addon to its own top-tier component) |
| D3 | defect | git, terminal-control | 2 | – | open | `packages/git/{rust,node-addon,contracts}` and `packages/terminal-control/{rust,contracts}` appear only in `source:` (`components.yaml:236-237,404`), never in `paths:` | – | path mapping | real-work S (model) |
| D4 | defect | terminal-control | 2 | – | open | `packages/host-runtime/` is in no component, yet `terminal-control/rust/Cargo.toml` depends on `fgos-host-runtime` | possible upward-dependency (tier unknown) | – | real-work S (model) |
| D5 | defect | session-rotation | 2 | – | open | `spec: docs/platform/runner/spec.md` (`components.yaml:678`), but the runner spec does not cover rotation; the real contract is `docs/platform/session-host/spec.md` §8 (`:172,231-232`). The Rust half (`packages/session-host/rust/src/rotation/*.rs`) is in no component's paths or source. | – | – | real-work S (model) |
| D6 | defect | git | 2 | – | open | Git's one-door gate (spec §12) lives in unowned paths: `scripts/git-one-door-scan.mjs`, `scripts/lib/git-spawn-match.mjs`, and the census check in `.githooks/pre-commit:455-475` | – | p-vcoa, p-rjtl, p-7aqs, p-vjf6 have no owner path | real-work S (model) |

## Unmapped

**Checked rows that land above tier 2:**
- **p-zvc3iilh5w** (area says terminal-control): the work is in agent-protocol (tier 3). `agent-protocol/rust/src/terminal/mod.rs:81` still maps to plain `terminal:delivery-unknown`. Open.
- **p-uys2d2jgrm**: Git already has a typed cause (`driver.rs:838`). The change is in the event-store `StoreError` and in `apps/fgos/src/wiring/events.rs:495`, which still matches on a substring. Open; tier 3.
- **p-32aibvgmma**: Git already exposes provenance. The repair gap is in host doctor `--fix` (`doctor/git.rs:630-650` repairs only `!mapped || obsolete`). Open; tier 9.
- **p-avjhx3gxas**: already done in supervision and config. `19b10a0dad` (11-19) adds the census to `land.regenerate`; tests are `packages/supervision/rust/tests/land.rs:329,357`. Close-with-evidence there.
- **p-guquezcx6b**: open in supervision (`packages/supervision/rust/src/land.rs:196`, defaulted `writer_is_dead`).
- Other rows whose work is outside tiers 0–2:
  - p-welrqxgcsc: runner (Git `resolveTrunk` already exists)
  - p-dcntoale6b, p-c34xgdfike, p-rv6ulfgb2k: supervision land door
  - p-gzi4phphm5: apps test
  - p-kghvlvmj6s, p-kqs6fjalvh: execution credentials

**Not placed:**
- **p-4bkfiw7d3j** (agent loses the tty foreground about 7 s after start): this could be run-supervisor or the agent. Terminal-control only supplies the pane facts. The cause is unknown.
- **p-kyen4k2k7z** (three kept-worktree lists): no single door is named.
- **p-ga5w77rudy** (host `.fgos` ancestor walk): this may be `invocation_root.rs:186-194`, but the row is ambiguous. The tier-0 scan also left it unmapped.
- **p-ze62ygxmgw** (88 unmerged branches): repo hygiene, no component.
- **Discussion ds-7pf7mrpy7f** (open, 2026-08, pre-commit main-checkout lock): it is about `.githooks` and holder-lock (tier 1), not tier 2. It looks stale, since the hook header at `:7-14` points to a resolved history CONTEXT, but that is unverified.

**Left out on purpose:**
- Rows already in tier 0: p-wo7rsefi7n, p-3ha3yzzsdl, p-rypvkc3kai, p-ijbjnmrr4v, p-gnx7adt4xt.
- Branches already in tier 0: s6/p19c-run, s6/p20-3, s6/p20-3-rework.
- Census-only branches (they touch only `mutation-census.v1.json`): opc/scan-lows, trial/shaper-workfree, sv/p15, and about 25 others.

## Model gaps

- **D2:** the Git node addon is a cross-tier bundle owned by a tier-2 component.
- **D3, D4, D6:** code and scripts that `paths` do not cover.
- **D5:** session-rotation's spec pointer is wrong, and its Rust code has no owner.
- **Session-host status:** session-host (tier 3, `components.yaml:448`) says `status: designed`, but `packages/session-host/rust` exists and is linked by the addon. This is a tier-3 gap I noticed on the way.
- **Exception reasons:** `src/runner/{paths,stray-writes,worktree,repo-locks}.mjs` are tier-2 per-file exceptions inside runner. Like rotate.mjs, they carry only the boilerplate reason "carried over from the manifest". I did not scan them.
- **No TODO/FIXME markers:** none in tier-2 paths. The only hit was a `mkdtemp` `XXXXXX` template at `worktree.rs:1927`.
- **Terminal-control spec checks out:** `src/terminal-control/client.mjs`, `session-host/pane_io.rs`, `apps/fgos/src/wiring/unit_run_host/terminal.rs` and `terminal_tabs.rs` all go through the terminal-control core or driver. I found nothing that contradicts the spec.

## Method notes

- **Placement by changed code works, but takes a code read per row.** About 130 proposed rows matched Git, terminal or rotation keywords; about 35 really change tier-2 code. The `area` field was wrong in about a third of the matches. For example, p-zvc3iilh5w says terminal-control but its code is in agent-protocol, and p-xkkoaq6eoh says one-door but its code is in the Git root door.
- **Many rows describe a gap left right after a fix landed.** p-2xeig (filed 5 min after `5d9e0b27ad`) and p-dgsx (filed 44 min after `27ca79a371`) both fit this. Commit timestamps were needed to tell "done" from "remaining gap".
- **Branch scanning:** of the 39 branches that touch tier-2 paths, about 28 touch only the generated census. Filtering that file out first cut the work a lot. `git cherry` alone flagged 11 branches; subject and content search on main cleared 9 of them.
- **Plan status is unreliable here too.** Two "running" plans have finished their tier-2 parts. Plan 261023-0415 is `done` but left an unmerged branch, by design.
- **Unverifiable claims:** machine-state claims (fg-server1 recover, owner-machine landing) cannot be checked from the repo. I marked them unverified.

## Not reached

- Done-check depth was lighter for p-jjusaqtge3 (cause), p-qyngb673pm (placement) and p-7ww4jlg745 (bullet 3).
- I did not grep `doors/*.yaml` debt rows for tier-2 components.
- I did not deep-check the draft plans 261023-0013 and 261024-2124. They only consume `fgos_git::main_checkout_root`, which exists on main.

tier-2 scan: 56 items (35 rows/4 plans/0 discussions/11 branches/6 defects), 1 already done, 43 real work