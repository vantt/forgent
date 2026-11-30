# Tier-5 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3), read from main (worktree 62 commits behind). Spot-checked by the shaper: on main 0840 and 0833 are done, 1003/0719/0940 running, 261127-1247 draft; DF1 checked with git grep.

Tier-5 scan finished: 76 items, all 10 components covered. Nothing was changed, and no `fgos` command was run.

**This worktree is 62 commits behind `main`.** HEAD is `1fb5c3478c` and `main` is `e8774950a9`. I read all state from `main` with `git show main:` and `git grep main`. Since this branch was cut, `main` has closed p-w7ycay7zhm, p-xsanjnbe4x and p-fazk3xuzie, and plans 261117-0833 and 261130-0840 are `done`. It has also opened five new rows (p-zxtqzvrpy3, p-qdjkc4ltoe, p-ufgicxjfij, p-gd4clo7tkn, p-u45wrvmnre).

**Lens tags** (`*` = ring inferred):
- seat-binding: `5/infra/router*/core`
- execution-core: `5/infra/launcher*/core`
- dispatch-transport: `5/infra/dispatcher*/core`
- agent-confinement: `5/infra/driver*/core`
- executor-model and run-result: `5/infra/none*/core`
- The retired coordination components: `5/use-case/orchestrator*`
- The tier-5 exception files `head-start`, `head-stop` and `head-request` (component session-host): `5/use-case/launcher*/core`

"〃" means the same tag as the row above.

| id | kind | component | stack/hex/ring/domain | origin (+how) | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-2gucjbaqev | row | execution-core (`bind` walk) + `explain.rs` | 5/infra/launcher*/core | 2026-11 (created) | open | `explain.rs:84-113` judges pool usability on its own; no shared function with the live walk | – | fallback incidents (ring #10) | real-work M |
| p-n7k252st2o | row | execution-core (credentials) | 〃 | 2026-11 (created) | open | 0833 lists it as not in scope (`plan.md:94`); no fix commit found | – | code:implement fallback | real-work M |
| p-h4iivn52op | row | run-result / `settle_attempt.rs` | 〃 | 2026-11 (created) | open | No `402` handling in `packages/run-result/rust/src` or the engine source | – | fallback walk | real-work M |
| p-kxvb3kyj6s | row | execution-core | 〃 | 2026-11 (created) | open | Filed 11-30; no later engine commit about it | – | – | real-work M |
| p-vub24ygqlv | row | execution-core | 〃 | 2026-11 (created) | open | `assignment_runner/seat.rs:469-474` still defaults to 10_485_760 bytes; same at `confinement/request/launch.rs:1127` | – | agy units | real-work M |
| p-7vhbq46shs | row | execution-core (`transport_round`) | 〃 | 2026-11 (created) | open | `session_attempt.rs:272-274` still uses verbs to decide the socket, and `:286` writes `"verbs"` into the record | – | door-row allowance | real-work M |
| p-etfeqaaz3c | row | execution-core tests | 〃 | 2026-11 (created) | open | `tests/transport_round.rs:1821-1828` times the handover with `elapsed()` | – | gate flake | real-work S |
| p-menbgsmgoc | row | execution-core | 〃 | 2026-11 (created) | open | Claim instructions rendered twice: `assignment/brief.rs:351` and `builder.rs:887` | – | – | real-work S |
| p-ktnutm4m2f | row | executor-model | 5/infra/none*/core | 2026-11 (row text cites plan 261115) | open | `executor-model.v1.json:188` still carries `knownDefect`; `executor_model.rs:236` | – | – | real-work S |
| p-fjjefjpk22 | row | executor-model | 〃 | 2026-11 (-S → 11-17) | open (unverified) | `bind.rs:240` passes `None` as the command; `executor_config.rs:297` passes `Some(command)` | – | – | real-work S |
| p-zxtqzvrpy3 | row | executor-model (`executor_config.rs`) | 〃 | 2026-11 (created) | open | New named debt D3 of 0833 (`e8774950a9`) | – | – | real-work S |
| p-l342hyqutt | row | execution-core | 5/infra/launcher*/core | 2026-11 (created) | half-done | `9e9bff5d59` refuses an unregistered `-cli` pin, but at resolve time. No load-time refusal of `prefer` entries found | – | – | real-work S |
| p-lqjyc7umub | row | execution-core (`decide`) | 〃 | 2026-11 (-S → 11-17) | half-done (unverified) | `decide.rs:139-140` says the hook blocks on any `config-*` refusal; no owner decision found | – | – | real-work S |
| p-h2bwtllngz | row | execution-core (`checks.rs`) | 〃 | 2026-11 (-S → 11-12) | open | No `acceptEdits` check in `execution/rust/src` or `doctor/` | – | – | real-work S |
| p-oimxdmixfn | row | executor-model / checks | 5/infra/none*/core | 2026-11 (created) | open | No check of model ids against what the transport serves | – | – | real-work M |
| p-d3vxsgz6to | row | execution-core (`accounts/credential_probe.rs`) + uncovered `apps/.../probes.rs` | 5/infra/launcher*/core | 2026-11 (created) | open (unverified) | No fix commit found | – | – | real-work S |
| p-ufgicxjfij | row | execution-core (probe leg) | 〃 | 2026-11 (created) | open | New named debt D2 of 0833 | – | agy quarantine | real-work M |
| p-hzzcgzhrv6 | row | execution-core (credentials) | 〃 | 2026-11 (created) | already-done-on-main | `0a0ac5fb79`; test `credentials.rs:947` | – | – | close-with-evidence |
| p-kghvlvmj6s | row | 〃 | 〃 | 2026-11 (created) | already-done-on-main | `9aef6474b0`; `renew.rs:613-617`; test `credentials.rs:947`. The two-concurrent-seats test is unverified | – | – | close-with-evidence |
| p-mpyb43sqfw | row | 〃 | 〃 | 2026-11 (created) | already-done-on-main | `922fac3951`; `renew.rs:376` (`seat-longer-than-token-lifetime`); test `credentials.rs:1584` | – | – | close-with-evidence |
| p-vwkuthtqds | row | 〃 | 〃 | 2026-11 (row date 11-21) | already-done-on-main | `36cfb0b93b`/`fc1e497e3a`; `credentials/mod.rs:191` (`login-expires-before-seat-timeout`); test `:1584`. Whether the reason reaches the JSON result is unverified | – | – | close-with-evidence |
| p-kqs6fjalvh | row | 〃 | 〃 | 2026-11 | half-done | `89e75d68aa`; `probes.rs:556-561` shows `renewalOwner`; tests `credentials.rs:1272,1396`. The "seat end never leaves an expired token" test is unverified | – | – | real-work S |
| p-zyxiffe2kh | row | 〃 (`credentials/store.rs`) | 〃 | 2026-11 (created) | open (unverified) | `store.rs:281` reads the inventory; no test for a renamed provider | – | – | real-work S |
| p-i2nsdjgwuz | row | execution-core (lease) | 〃 | 2026-11 (-S → 11-06) | open | Needs a measurement and an owner answer | – | – | real-work S |
| p-5i2avek4we | row | execution-core (credentials) | 〃 | 2026-11 (created) | open | No commit found | – | heads logged out | real-work M |
| p-3ffeqh36dh | row | execution-core (`steps/settle_attempt.rs`) | 〃 | 2026-11 (created) | open (unverified) | `:283` now counts the outbox claim as reported (`505ee3eccb`), but the required regression case is missing | – | – | real-work S |
| p-7hixnplas2 | row | execution-core (`execution/rust/src/run_result/`) | 〃 | 2026-11 (created) | open | No repair or rewrite rule for a malformed claim | ownership: run-result owns parsing (G6) | – | real-work S |
| p-xtwobjzl2i | row | execution-core (verify checkpoint) | 〃 | 2026-10 (created) | open | No tested-tree digest anywhere in engine or execution source | – | workflow receipts (tier 6) | real-work M |
| p-1837c4c7 | row | execution-core (`confinement/request/finalize.rs`) | 〃 | 2026-10 (created) | half-done | `finalize.rs:156-174` keeps the session in `protected/session` (`07ffeee349`). "Every transport", pi, and the pane-close test are unverified | – | – | real-work S |
| p-4bkfiw7d3j | row | execution-core (`engine/src/transport`) | 〃 | 2026-10 (created) | open | Cause unknown | – | – | real-work M |
| p-c3a41d07 | row | execution-core (`confinement/cleanup/marker.rs`) | 〃 | 2026-10 (-S → 10-10) | open | `marker.rs` stores no pane or session | – | – | real-work S |
| p-mxscp3uijh | row | seat-binding | 5/infra/router*/core | 2026-11 (-S → 11-17) | open | `seat-binding/rust/Cargo.toml:8` declares `fgos-host-runtime`; no use in `src/` | – | – | real-work S |
| p-v2x355vbgr | row | seat-binding / `decide` | 〃 | 2026-11 (created) | open | 0833 not in scope (`plan.md:92`) | – | – | real-work S |
| p-sozeraj6zq | row | seat-binding (config) | 〃 | 2026-11 (created) | open | 0833 not in scope (`plan.md:93`) | – | – | real-work S |
| p-wrmq4pnasu | row | seat-binding | 〃 | 2026-11 (created) | duplicate | Same fix as p-sozeraj6zq (the row says "Related") | – | – | merge-into p-sozeraj6zq |
| p-gwjjyeb32l | row | seat-binding | 〃 | 2026-11 (text: handoff 20261118) | open | Confirmation task only | – | ledger H19/H20 | real-work S |
| p-fsg6aolefe | row | agent-confinement | 5/infra/driver*/core | 2026-11 (created) | already-done-on-main | The requested plan exists: `776c44c397` adds `plans/261124-1853-confinement-to-rust/plan.md`, which lists this row in `source:` | – | – | close-with-evidence |
| p-oqs75qwyco | row | agent-confinement (`engine/.../bwrap.rs`) | 〃 | 2026-11 (created) | open | `bwrap.rs:858-877` and `bwrap.mjs:596-604`: a peers grant keeps the host pid space | – | 1853 phase 4 | real-work M |
| p-x4qeqdvfl5 | row | agent-confinement | 〃 | 2026-11 (created) | open | `--unshare-net` appears only in the probe (`cleanup/probes/basic.rs:284`), not in the launch | – | – | real-work L |
| p-or42hivv6m | row | agent-confinement | 〃 | 2026-11 (created) | half-done | Cargo: `cd6c63c9ec`, test `confinement_policy.rs:783`. Node is unverified | – | claude units | real-work S |
| p-dkkodseo63 | row | agent-confinement | 〃 | 2026-11 (created) | open | Row says it stays open; 1853 phase 3 not started | – | solo Node verify | real-work M |
| p-vukyn5cg3p | row | agent-confinement | 〃 | 2026-11 (created) | open | Needs an owner decision and a spec line | – | – | real-work S |
| p-qdjkc4ltoe | row | agent-confinement | 〃 | 2026-11 (created) | open | 0840 criterion 9 debt; gated on 1853 | – | – | real-work S |
| p-ficygecgfb | row | session-host (`head-start`, t5 exception) | 5/use-case/launcher*/core | 2026-11 (created) | already-done-on-main | `b2459635c5`; `head-start.mjs:321`; test `head-request.test.mjs:303` | – | – | close-with-evidence |
| p-v4bz62azhu | row | 〃 | 〃 | 2026-11 (created) | already-done-on-main | `c22706e83e`; `head-start.mjs:392-410`; test `head-start.test.mjs:274` | – | – | close-with-evidence |
| p-rruuyqwz3o | row | 〃 | 〃 | 2026-11 (created) | half-done | 0840 criterion 4 landed (`4039773593`); test `apps/fgos/tests/mailbox_routes.rs:4218`. `session type` into a lead is unverified | – | – | real-work S |
| p-nyhaakrsvz | row | session-host (`head-stop`, t5) | 〃 | 2026-11 (created) | open (unverified) | `head-stop.mjs:189` still ends `stop-not-ended` | – | – | real-work M |
| p-v5qrb4kymb | row | session-host (`head-start`, t5) | 〃 | 2026-11 (created) | open | Only the separate `--settings` form is tested (`head-start.test.mjs:302`) | – | – | real-work S |
| p-2wb2lfgky3 | row | 〃 | 〃 | unknown | open | No preflight in `head-start.mjs` | – | – | real-work M |
| p-e6425aa9 | row | dispatch-transport | 5/infra/dispatcher*/core | 2026-09 (created) | stale | The named Node symbols are gone. `force_new_attempt` exists only in Rust (`admission.rs:99,323`); no CLI flag found | – | – | drop (re-file the flag if wanted) |
| p-ol7sca34qj | row | dispatch-transport | 〃 | 2026-10 (-S → 10-25) | open | `provider-credential-probe.mjs:32-34` walks PATH by hand | – | – | real-work S |
| 261129-0719 | plan (running) | session-host t5 + execution-core | 5/use-case/launcher*/core | 2026-11 | half-done (in flight) | Phases 1-7 done, 8 ready, 9 draft | – | p-u45wrvmnre | real-work S |
| 261124-1853 | plan (draft) | agent-confinement | 5/infra/driver*/core | 2026-11 | open | Its blocker 261122-2108 is `done`; nothing landed except one report | – | p-oqs75qwyco, p-dkkodseo63, p-qdjkc4ltoe | real-work L |
| 261020-2132 | plan (draft) | seat-binding | 5/infra/router*/core | 2026-10 | stale | Crate exists and the client speaks protocol 2 (`client.mjs:1`); spec `:10` says the code landed 10-21; plan phases 01-12 never marked | – | – | close-with-evidence after a per-phase check |
| 261019-0019 | plan (draft) | execution-core / confinement | 5/infra | 2026-10 | stale (unverified) | `credentialStore` already used (`core/config-standard/runner.yaml`, 14 hits) | – | – | close after a per-phase check |
| 261019-2312 | plan (draft) | seat-binding / execution-core | 5/infra | 2026-10 | stale (unverified) | `tierFallback` in `bind.rs` and `seat-binding/.../policy.rs` | – | – | close after a per-phase check |
| 261114-2051-capability-reads-one-door | plan (draft) | execution-core / dispatch readers | 5/infra (lowest tier is maybe 0) | 2026-11 | open | Phases 02-08 pending | – | – | real-work M |
| 260930-0335 | plan (draft) | run-result | 5/infra/none*/core | 2026-09 | stale | Both phases pending since September | – | – | drop or re-baseline |
| 261023-1619 | plan (ready) | collaboration-patterns (retired) | 5/domain | 2026-10 | stale | Component `status: retired` | – | – | drop |
| ds-kpu7xkt7lg, ds-u3dwazrkow, ds-ap6oxl3vem, ds-bkz476ljkx, ds-gdw3t3usm5, ds-jv4cpowymp, ds-6pjs5h4bnm, ds-dprl34qtmj, ds-fy3ewylkwu | discussion (open), 9 items | dispatch-transport / seat-binding | 5/infra/dispatcher* | 2026-08/09 (`created:`); ds-fy3ewylkwu 2026-11 | stale | All cite the deleted `src/runner/dispatch.mjs`; untouched since the 11-21 migration | – | – | drop / park (owner) |
| ds-wham5txfkv | discussion (paused) | all tier-5 Node files | 5 | 2026-11 | open | Node-to-Rust inventory | – | 1853, p-po4nkcyzfq | real-work (owner) |
| `delete-dead-node-execution-closure/p05` | branch | dispatch-transport / runner tests | 5 | 2026-11 | half-done | `+5d35f5c2fa` (live-source guard): `main`'s `runner-schema-vocabulary.test.mjs` has no live-source guard. Plan is `done` | – | – | real-work S (cherry-pick or drop) |
| `delete-dead-node-execution-closure/p04`, `p07r` | branch | execution-core | 5 | 2026-11 | stale | p04's test retire is on `main` (`d2cfec797c`); p07r's dead refs are already gone on `main` (no `executor-model-vectors` hits) | – | – | drop |
| `execution-read-door/parity-runner` | branch | seat-binding | 5 | 2026-11 | stale | Protocol 2 is on `main` (`client.mjs:1`); its subject says the parity runner is "never landed" by design | – | – | drop |
| `stop-wake-never-fire/p06` | branch | 0719 | 5 | 2026-11 | stale | Phase closed without code (`967d6f6067`); the debt is p-u45wrvmnre | – | – | drop |
| `stop-wake-never-fire/p08` | branch | 0719 | 5 | 2026-11 | half-done (in flight) | Phase 8 is `ready` | – | 0719 close | real-work S |
| DF1 | defect | execution-core | 5/infra/launcher*/core | unknown | open | `assignment/builder.rs:204` defaults the domain to `"coding"`; `assignment_runner/execute.rs:1086` defaults the capability to `"code:implement"` | **domain-leak** | – | real-work S |
| DF2 | defect | executor-model spec | 5 | unknown | open | `executor-model.md:8` says the Node under `src/runner/dispatch` and `src/runner/execution` is retired, yet the model lists both as live paths and the files are imported (`bind.mjs` 11 importers, `client.mjs` 30) | – | – | real-work S (spec) |
| DF3 | defect | model coverage | 5 | – | open | Uncovered: `packages/execution/checkout/` (crate `fgos-checkout`, a dependency of the engine), `packages/execution/contracts/`, `packages/seat-binding/contracts/` | – | – | real-work S (model) |

**Unmapped**
- Not tier 5 (lowest changed tier is elsewhere):
  - p-ucnc6j52qk: the refusal is in `head-plan.mjs:255`, which is tier 3 (session-host). The tier-3 scan sent it to tier 5 by mistake.
  - p-nqftk5hypy: the land-gate runner.
  - p-ate7pcs23w: the fix is in tier 4/7 (`1cfe3bb8e5`, trust store).
  - p-u45wrvmnre: supervision.
  - p-24daj7rjgg, p-tr2u3bdlce, p-pcfbembv6e: plan admission.
- No code to change: p-gd4clo7tkn (machine operations), p-36af7086 (research trial), p-2a39f940 (MVP2, legacy).
- No tier-5 owner: p-24dxhwq7zr (council cost, across components); p-bazzipipk5 and p-kit7zjkw55 (`scripts/project-agents.mjs`, uncovered).
- p-po4nkcyzfq: no `*-twin.mjs` files exist on `main`.
- Discussions ds-vozea4umzz, ds-q4gomqcvka, ds-4mhdun3ays (fan-out): they cite `src/runner/loop.mjs`, which is tier 7.

**Model gaps**
- **G1:** agent-confinement's `paths` cover only `docs/`. Its code is in `packages/execution/engine/src/confinement/` (execution-core) and `src/runner/dispatch/confinement/` (dispatch-transport). Its spec says "Carriage only…not certified" (`:14`), yet the status is `live`.
- **G2:** `src/runner/` belongs to `runner` (tier 7) as a path prefix, so it also covers the tier-5 `src/runner/execution/` and `src/runner/dispatch/`. That is double ownership.
- **G3:** `docs/platform/agent-coordination/spec.md:8` says execution is owned by CollaborationPattern, but collaboration-patterns is `retired`. Meanwhile `packages/execution/rust/src/patterns` and `loops` exist inside execution-core. Whether they are those patterns is unverified.
- **G4:** agent-coordination-engine is retired, yet `CoordinationSession` is live code in `execution/engine/src/planning/reconciliation.rs` and `apps/fgos/src/wiring/dispatch_subs/recover.rs`.
- **G5:** The seat-binding spec (`:10`, `:29`) says implemented, but plan 261020-2132 is still `draft`.
- **G6:** run-result owns "Worker result parsing", but the claim parsing is in `fgos-execution` (`execution/rust/src/run_result/claim.rs:223`).
- **G7:** `execution/rust/src/seat_resolver` sits in execution-core, whose `mustNotOwn` includes seat ranking. Whether it ranks is unverified.
- **G8:** The runner spec says "Carriage only" (`:16`) while execution-core and dispatch-transport are `live`.
- **Dependencies:** tier-5 crates depend only on tiers 0-5, so there is no upward dependency. `fgos-checkout` is in no component (DF3).

**Method notes**
- The worktree being 62 commits behind `main` was the biggest trap. Reading statuses from the worktree would have misreported about 10 rows.
- About half the rows name no path. I placed them by symbol: `family_of`, `refresh_ahead`, `max_output_bytes`, `unshare-pid`, `promptSuggestionEnabled`.
- Placement is ambiguous between execution-core, executor-model and run-result: they share the `packages/execution/rust` crate, and run-result logic sits inside it.
- For rows created on 2026-11-21, the `-S` fallback used a backticked phrase from the "Why" section, which is somewhat arbitrary.

**Not reached**
- No per-phase check of plans 261020-2132, 261019-0019 and 261019-2312, so "stale" there is unverified.
- No deep read of discussions beyond their metadata and paths.
- No exhaustive check of the remaining "Done when" sub-clauses: rows marked unverified need a test run.
- Rows that name no symbol and fell outside my keyword filters may be missing.

tier-5 scan: 76 items (50 rows / 8 plans / 10 discussions / 5 branches / 3 defects), 7 already done, 49 real work