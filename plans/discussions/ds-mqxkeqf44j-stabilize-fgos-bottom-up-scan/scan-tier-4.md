# Tier-4 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3). Spot-checked by the shaper: p-uqanurjt42 (db31566826 on main, merge-slot-busy handling in head_request.rs), D1 (agent-mailbox status designed at components.yaml:1430).

## Tier-4 scan results (read-only; nothing was changed and no `fgos` verb was run)

**Scope.** The three tier-4 components, each with its `paths` plus `source`:
- **run-supervisor:** `src/run-supervisor/` and `packages/run-supervisor/rust/`.
- **launch-gate:** `packages/run-supervisor/rust/src/gate/`, plus the whole crate through its `source`.
- **agent-mailbox:** `packages/mailbox/`.

I also scanned `packages/run-supervisor/contracts/`, which no component's paths or source cover (see G2), because `contracts.yaml` names run-supervisor as its provider.

Nothing below repeats an item from `scan-tier-0..3.md`. Tier 3 already reported plan 261130-0840, p-tep6reiuef, ds-liu5g4k3gh and the branches fix/codex-hook-trust, heads-stable-and-able/* and sv/p10. Tiers 0-2 already reported the branches s6/p19c-*, s6/p20-3* and sv/p06, and rows p-3ha3yzzsdl, p-fdw5nlu3ev and p-tvwy24txpj.

**Lens tags in the table** (`*` means the ring is inferred):
- run-supervisor: `4/infra/driver*/core`. It is also a router* for the head-request socket.
- launch-gate: `4/infra/launcher*/core`.
- agent-mailbox: `4/infra/router*/core`.

| id | kind | component | stack/hex/ring/domain | origin (+how) | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-2pbdhviq6w | row | run-supervisor (head-request tickets). The tier-5 file `src/session-host/head-request.mjs:533` judges the runner | 4/infra/driver*/core | 2026-11 (created 11-29) | open | The ticket `.fgos/runtime/head-tickets/lead-…/c-6700-1795943635363.json` still reads `running` with a full runner record. `viewOf` already has `runner-gone` (`c472c1c1d9`, test `head-request.test.mjs:443`), yet it did not fire. Why not is unverified (a pid-namespace view from the caller is suspected) | may really belong to tier 5 | leads waiting on tickets | real-work S |
| p-hrdctochba | row | run-supervisor (frame contract `head-request.v1.json:140-152`, provider run-supervisor). Code also changes in `apps/fgos/src/routing.rs` (uncovered) and in `head-request.mjs` (tier 5) | 4/infra/router*/core | 2026-11 (created 11-30) | open | `routing.rs:794-804` forwards only prompt, provider, capability, worktree and writes. The contract has no `override` or `sync` | – | owner-approved override runs (plan 261117-0833 phase 9) | real-work M |
| p-v5on3imj3d | row | run-supervisor (same frame) | 〃 | 2026-11 (created 11-24) | open | Same cause as p-hrdctochba (`routing.rs:794-804`). It also needs the owner to pick (a) or (b) | duplicate | owner pick | merge-into p-hrdctochba |
| p-dlnzf4fqru | row | run-supervisor (`controller/trust_store.rs`) | 4/infra/driver*/core | 2026-11 (created 11-09) | open | Only `seed_trust` takes the `agent-trust-store` lock (`trust_store.rs:698-747`). `seed_codex_trust :947`, `remove_codex_trust :996`, `seed_agy_trust :1360` and `remove_agy_trust :1418` take none. The caller is `execution/engine/src/steps/cleanup_trust.rs:11,37-38`. The Node paths the row cites no longer exist | – | – | real-work S |
| p-fb2xkcrnky | row | run-supervisor | 〃 | 2026-11 (-S → 11-04) | duplicate | The claude part is done (spec `:384`: claude is add-only under the lock). The codex and agy part is the same as p-dlnzf4fqru | – | – | merge-into p-dlnzf4fqru |
| p-l46j4fsbcd | row | run-supervisor | 〃 | 2026-11 (created 11-19) | open | Test `head_request.rs:767` is unchanged since `e28f71949c`. No flake fix found | – | lead lands (gate flake) | real-work S |
| p-sksopwqyto | row | run-supervisor / launch-gate (deadline) | 4/infra/driver*/core | 2026-11 (-S → 11-19) | open | `supervise.rs:599-600` says the hard ceiling "keeps the whole wait". `launch.rs:484-486`: `softAt` is null when `timeout_ms` is 0, while `hardCeiling` adds `lane_wait_ms`. The give-back only touches soft (`lanes.rs:126-136`) | – | – | real-work S |
| p-444wtbb46w | row | run-supervisor (`head_request.rs:2303-2340` `release_run`, where the runner is the supervisor itself) | 4/infra/router*/core | 2026-11 (created 11-28) | open | The cause is unverified. The ring scan placed it at tier 9 | release flow | release activations | real-work M |
| p-3jtwwzchjl | row | run-supervisor (the output limit is applied at `supervise.rs:441-452`, `gate.rs:336`) | 4/infra/driver*/core | 2026-11 (created 11-26) | open | The limit sums the capture file bytes, so per-token stream lines count. The row asks for the cause to be confirmed first | – | pi fallback seats | real-work M |
| p-uojivokdqy | row | run-supervisor (`controller/adopt_scan.rs:11-40`, a hand-written walk) plus run-result (5) | 4/infra/driver*/core | 2026-11 (created 11-25) | open | Door `list-run-directories.yaml:27` names this row in `retiredBy`. Its target owner is `fgos-execution` (tier 5) | **upward-dependency**: the Done-when as written would make tier 4 depend on tier 5 | closing the door row | real-work M (needs the walk owner moved down first) |
| p-vwaujnak4j | row | run-supervisor (session write route) | 4/infra/router*/core | 2026-11 (created 11-19) | already-done-on-main | `47f8754279` adds `write-base-stale` (`head_request.rs:949,1001,1013`) with tests `head_request.rs:2584` (a newer commit replaced the content) and `:2633` (no base). The CLI passes `--base` (`routing.rs:812`), which the caller supplies | – | – | close-with-evidence |
| p-uqanurjt42 | row | run-supervisor | 〃 | 2026-11 (created 11-19) | already-done-on-main | `db31566826` (11-30): `head_request.rs:1045-1054` restores or removes the file on `merge-slot-busy`. Tests `head_request.rs:3189` and `:3224` | row still `proposed` | – | close-with-evidence |
| p-j34i2oxhkr | row | run-supervisor (`shared_project_root`, `head_request.rs:2586`) | 〃 | 2026-11 (created 11-28) | already-done-on-main | `d4ebff456c` (11-29) and `db31566826`. Test `a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched` (`head_request.rs:1495`, linked-worktree case at `:1508`) | – | – | close-with-evidence |
| p-lerdf5mjjp | row | questions `refcheck.rs` (tier 3) plus run-supervisor | 3-4 | 2026-11 (created 11-27) | already-done-on-main | `db31566826`: `refcheck.rs` accepts `head-window-`. Test `head_request.rs:3214` | lowest tier is 3 (tier-3 scan missed it) | – | close-with-evidence |
| p-nl4upzcvyh | row | session-host `forwarder.rs` (3) plus questions (3) | 3-4 | 2026-11 (created 11-26) | already-done-on-main | `db31566826`: the forwarder answers `host-refused` with the host's text (test in `session-host/rust/tests/forwarder.rs`), and the window ref is fixed as for p-lerdf5mjjp | lowest tier is 3 (tier 3 deferred it to 4/8) | – | close-with-evidence |
| p-5igcekysul | row | agent-mailbox | 4/infra/router*/core | 2026-11 (created 11-17) | open | `adapters/claude_head.rs:42` `find_head` and `head.rs:164` `caller_is_head` are still the mailbox's own | possible duplicate of identity (1) | – | real-work M |
| p-gu5u2zrj35 | row | agent-mailbox (`adapters/version.rs:38-45`) | 〃 | 2026-11 (created 11-29) | open | Only claude, codex and agy are matched. Anything else returns `None` | – | typed wake for pi/omp heads | real-work S |
| p-gao5iqcu7j | row | agent-mailbox (`core/src/ack.rs`) | 〃 | 2026-11 (-S → 11-15) | open | `ack.rs:49` has `to_machine` but no `to_label` | – | – | real-work S |
| p-nxr47yacrc | row | agent-mailbox (`contracts/frame.v1.txt`) | 〃 | 2026-11 (-S → 11-19) | open | `[message]` (`frame.v1.txt:36-37`) has no role. `a76a29a225` deliberately kept the frame frozen | – | V7n re-measure | merge-into plan 261117-0831 |
| p-whvn2fgyep | row | agent-mailbox (unverified: the fix site is unknown) | 〃 | 2026-11 (created 11-19) | open | No measurement report found | – | – | real-work M |
| p-fuys25q5fm | row | agent-mailbox (hook drain through the socket) plus agent-confinement (5) | 4/infra/router*/core | 2026-11 (created 11-29) | open | Forwarded `mailbox send/inbox` rows exist (`head-permissions.v1.json:24,44`). I found no drain through the socket in `hook/resolve.rs` (it only detects the socket, `:73`) | – | gated on plan 261124-1853 | real-work M (= plan 261130-0840 phase 7) |
| 261130-0840 phases 5 and 7 | plan (running) | agent-mailbox, run-supervisor | 4 | 2026-11 | half-done | Phase 5 is `draft`, but branch p05 holds `4ad7cfb26b` (not on main). Phase 7 is gated | tier-4 part of a plan tier 3 reported | F6 (leads have no mailbox name) | real-work M |
| 261023-0013 (V5) | plan (draft) | agent-mailbox | 4 | 2026-10 | stale | `4cde1feeef` (10-23) serves the native hook and the verbs. The mailbox landed in `89a29e29e2` (10-25). Its phases still read `pending` | – | – | close-with-evidence |
| 261024-2124 | plan (draft) | agent-mailbox | 4 | 2026-10 | stale | `89a29e29e2` "land the agent mailbox". `origin/mailbox/v1-v3` is an ancestor of main | – | – | close-with-evidence |
| 261030-0323 (V9) | plan (ready) | agent-mailbox | 4 | 2026-10 | stale | Phase 1: `0e6c26d432`. Phase 2: `466effb36b`. Phase 3: `9d1c80e344`. Its text says "not started" | – | – | close-with-evidence |
| 261109-1147 need-ack | plan (draft) | agent-mailbox | 4 | 2026-11 | stale | `4afb59cef7`, `806fb36c6d`, `c66c2e477d`, `1ac52eca18`. `ack.rs` exists | – | – | close-with-evidence |
| 261027-1205 (V8) | plan (draft) | agent-mailbox | 4 | 2026-10 | stale | `9aa08e20b0`, `3fb935d002`, `e22b523f27`, `340c86f9a1`. The phase 5 live proof is unverified | – | – | close-with-evidence once phase 5 is checked |
| 261023-0049 (V6) | plan (draft) | agent-mailbox | 4 | 2026-10 | stale (unverified) | `reports/stage-a-results.jsonl` exists. All 7 phases read `pending` | measurement plan | – | drop or close (unverified) |
| 261023-1411 (V7) | plan (draft) | agent-mailbox | 4 | 2026-10 | half-done (unverified) | The pi/omp adapter is on main (`105169643b`, `adapters/mod.rs:74`). One phase is `in-progress` and 10 are `pending`. Phase 11 (wake) is superseded by V9 | – | – | close-with-evidence plus re-scope the remainder |
| 261117-0831 | plan (draft) | agent-mailbox | 4 | 2026-11 | open | The zombie fix is not on main (see Unmapped). The frame is still frozen (`a76a29a225`) | – | p-nxr47yacrc, p-s2x6ejt575, p-wwegrs5c6e | real-work M |
| confined-heads-use-write-doors/p05 | branch | agent-mailbox (`hook/shell.rs`) plus `apps/fgos` | 4 | 2026-11 (11-30) | half-done | `git cherry` shows `+4ad7cfb26b`. No subject match on main. `record_unwritable` is absent from main | – | 0840 phase 5 | merge-into plan 261130-0840 |
| mail/v9-accept-row | branch | agent-mailbox | 4 | 2026-10 | stale | Landed as `9d1c80e344` and `d9ef03fb55` (same subjects) | – | – | drop |
| sv/fix-lead-worktree | branch | run-supervisor path | 4 | 2026-11 | stale | Landed as `a0ea47319e` | – | – | drop |
| sv/fix-ticket-detail | branch | run-supervisor path | 4 | 2026-11 | stale | Landed as `1f481e8e29` | – | – | drop |
| sv/p06b | branch | run-supervisor | 4 | 2026-11 | stale | Landed as `52af20744f`. Its sibling `7c1635dc0b` landed as `e030632ca7` | – | – | drop |
| D1 | defect | agent-mailbox | 4 | unknown | open | The model says `status: designed` (`components.yaml:1430`). But the spec's Implementation line (`agent-mailbox/spec.md:9`) says "on main: V1…V5…", and the code has been on main since `89a29e29e2` | – | – | real-work S |
| D2 | defect | run-supervisor | 4 | unknown | open | The spec contradicts itself and the code: `:7` says "Node steps", and the step table `:219-221` says "Node payload" for settle, finalize and cleanup-trust. But `:66` and `packages/execution/engine/src/steps/{settle_attempt,finalize_home,cleanup_trust}.rs` show the steps run in Rust. The `:10` Source line says the remaining Node is "mailbox harness reach", but the real importers are `session-host/head-stop.mjs:14`, `session-rotation/rotate.mjs:29` and `runner/dispatch/confinement/{drivers/bwrap,resources}.mjs:21`. `:66` says `cancel-registry.mjs` waits on plan 261122-0118, which is `done`. `cancel-registry.mjs` duplicates `controller/cancel.rs` and `runtime-dir.mjs` duplicates `runtime_dir.rs`. Last reviewed 11-04 | – | – | real-work S (spec) plus M (retire the Node twins) |
| D3 | defect | launch-gate | 4 | unknown | open | `paths: …/src/gate/` covers only `unix.rs` and `windows.rs`. `gate.rs` (560 lines), `go_pipe.rs` and `go_channel.rs` sit outside it. Its `source` is the whole crate, the same as run-supervisor's, so ownership overlaps | – | – | real-work S |
| D4 | defect | run-supervisor | 4 | unknown | open | `packages/run-supervisor/contracts/` (25 files) is not in paths or source (`contracts.yaml:1364` "path prefix did not cover"). `docs/platform/{run-supervisor,agent-mailbox}/` are not in paths either | – | correct row mapping (the frame contract owns p-hrdctochba) | real-work S |
| D5 | defect | agent-mailbox | 4 | unknown | open | The spec Source line `:12` lists `adapters/codex_head.rs`, which does not exist. The spec itself says at `:171` that it was renamed to `payload_head.rs` at V7e | – | – | real-work S |
| D6 | defect | all tier 4 | 4 | unknown | open | `layers.yaml:21` `tierNames."4": Run Supervisor` leaves out agent-mailbox and launch-gate | – | – | real-work S |
| D7 | defect | run-supervisor | 4 | unknown | open | `owns` (`components.yaml:338-340`) lists attempt supervision, adopt and timeout. It does not list the head-request route, although `head_request.rs` (2930 lines, the crate's largest file) serves session write, release run/check, ticket verbs and widen. Policy is delegated to session-host's permissions (`head_request.rs:6-8`), so a hexagon violation is unverified | possible hexagon-violation (unverified) | – | real-work S (model) |

I found no TODO, FIXME, `todo!` or `unimplemented!` in any tier-4 path. I found no domain-specific code in tier-4 code (`domain-leak`). No lower tier imports tier-4 code except the git node-addon, which tier 2 already reported as D2.

## Unmapped
- **p-s2x6ejt575 and branch `mail/live-confined-zombie`:** `git cherry` shows `+27b40f563` and `+063ec3059`, and `scripts/lib/mailbox-live-confined.mjs` on main has no zombie skip in `processesOfRun`. The code is under `scripts/`, which no component owns. It is mailbox harness work and belongs with plan 261117-0831.
- **p-wwegrs5c6e** (flake): the file is `test/scripts/mailbox-live-confined.test.mjs`, which no component owns.
- **p-6rkfzc5n6i** and **p-irt4weqipe**: live and frozen-set re-measurements (`test/live/*`). Their Done-when changes no component code unless the result is unstable.
- **p-1837c4c7** (pi transcript): the capture could be the gate's (`gate.rs:238`, `supervise.rs:172`) or the agent CLI's own session log. I could not tell which.
- **p-fazk3xuzie:** the widen route already exists (`ce89513cc5`, contract `head-request.v1.json:215`, test `head-request.test.mjs:907`), yet the row was filed two days later. The cause may be an old binary (ring cause 2), unverified. The code sits in tier 5 or 9.
- **ds-64l3h22msc** (gateway cluster): its D6 makes the mailbox a bus subscriber. Tier 3 already listed it as unmapped.

## Model gaps
- **G1:** agent-mailbox is `designed` in the model, but its code is live (D1).
- **G2:** `packages/run-supervisor/contracts/` is uncovered (D4).
- **G3:** the launch-gate paths are partial and its source overlaps run-supervisor's (D3).
- **G4:** run-supervisor's `owns` leaves out the head-request door (D7).
- **G5:** the run-supervisor spec's Implementation, Source and step table are stale (D2).
- **G6:** the mailbox spec Source names a deleted file (D5).
- **G7:** `tierNames."4"` is incomplete (D6).
- **G8:** the `retiredBy` of `list-run-directories.yaml` would need an upward dependency (4 → 5) for `adopt_scan`.

## Method notes
- I narrowed the 438 proposed rows with keyword and crate-name greps (about 110 hits) and read about 45 by hand. The rest I placed by title only.
- Plans 261117-0833 and 261030-1029 cite tier-4 code only as references, so I left them out. ds-u3dwazrkow's "mailbox" means a dispatch transport idea (tier 5), not this component.
- I left these rows out because their code belongs to other tiers:
  - p-qqcf5lqqtn: the code is now `packages/distribution/rust/src/timer.rs` (tier 9). Its control-character and `%` refusal is already at `timer.rs:349-358` with test `:1602`.
  - p-g3btj3bpqc and p-eyzxyvsbhx: tier 9.
  - p-ate7pcs23w: the fix was in `src/runner` (`1cfe3bb8e5`).
  - p-4bz6upn27k: the release recipe is in session-host.
- Ambiguous ownership:
  - Head-request rows are split between run-supervisor (Rust route and contract), `head-request.mjs` (tier 5) and the uncovered `apps/fgos/src/routing.rs`. I mapped them to the frame contract owner, run-supervisor.
  - p-lerdf5mjjp and p-nl4upzcvyh belong to tier 3 by the lowest-tier rule. I report them here because tier 3 skipped them.

## Not reached
- The live proofs: V8 phase 5, the V6 stage results, and the live re-run for p-6rkfzc5n6i.
- Proposed rows that matched none of my keywords were not each read.

tier-4 scan: 41 items (21 rows/9 plans/0 discussions/4 branches/7 defects), 12 already done, 23 real work