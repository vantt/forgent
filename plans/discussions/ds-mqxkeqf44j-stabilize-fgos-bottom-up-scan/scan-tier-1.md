# Tier-1 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3). Spot-checked by the shaper: D-T1-3 (identity Cargo.toml pulls fgos-git), status of q-o2r2zblera read from the question store.

I changed no files. Tier 1 has 57 open or half-done items. 16 of them are already on main, including 10 branches that already landed. 35 need real work.

On the backlog side, 31 proposed rows belong to tier 1:
- **component-authority:** 14
- **holder-lock:** 7
- **identity:** 5
- **config:** 4
- **convention:** 1
- **secrets and herdr-transport:** 0

Tier 1 also has 6 plans, 3 discussions, 11 unmerged branches and 6 defects that no item records. No TODO, FIXME, `todo!` or `unimplemented!` markers exist in tier-1 paths. The only grep hit, `herdr-fgos-common/rust/src/fgos.rs:24`, names a board column called TODO; it is not a marker.

I left out items the tier-0 report already placed: p-xqkchdr6iy, p-edapguuh6j, p-99951b9e, p-rypvkc3kai, p-yaq4izm2x5 and p-3kjg52xfaa, plans 261023-1649 and 261125-2137, and branches s6/p19c-* and s6/p20-3*.

Short forms in the tables:
- **Lens column:** tier/hexagon/ring/domain-scope, for example `1/kernel/none*/core`. `*` means the ring is inferred, because the model has no ring field.
- **Paths:** CA = `packages/component-authority`, HL = `packages/holder-lock/rust/src`, ID = `packages/identity/rust`, CFG = `packages/config/rust`.

## Items

| id | kind | component | lens | origin month (+how) | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-adv35azsca | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | already-done-on-main | Discussion `ds-zfqskcns7j` DISCUSSION.md:4 says `status: settled` and `source: p-adv35azsca`, and has a planner hand-off. Commit `29ee3d2330`. Plan 261127-1247 was made from it. | – | – | close-with-evidence |
| p-dgwzh6pm4s | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | stale | It asks for a lost overlap report for phase 12. That plan, `plans/261121-2110-component-authority-doors/plan.md`, is now `status: done`. | – | – | drop (moot) |
| p-mxhphe4kga | row | component-authority (test) | 1/kernel/none*/core | 2026-11 (created) | stale | `041fde87e6` (2026-11-23) deleted `test/component-authority/render.test.mjs`. The Rust tests that replaced it remove their temp dirs (`CA/rust/src/render.rs:882-888`, `:1036`…). If a test panics, the dir is not removed (unverified). | – | – | close-with-evidence |
| p-gikx34d7bh | row | component-authority (door model) | 1/kernel/none*/core | 2026-11 (created) | half-done | `59d5c1f951` fixed 12 rows. Four `retiredBy` lines still start with prose instead of an owner: `doors/agent-hook-table.yaml`, `derive-executor-facts.yaml`, `node-callers-reach-execution-only-…yaml`, `process-facts-proc.yaml`. Also, `global-fgos-directory.yaml` names p-n22bigucgp in a debt reason but `S7` in its `retiredBy`. | – | NAMED_DOOR_DEBT hygiene | real-work S (merge plan 261124-1026 phase 0 "door-row owners" into it) |
| p-5qpb7pas5b | row | component-authority (door model) | 1/kernel/none*/core | 2026-11 (created) | open | `doors/event-store-maintain-policy.yaml:6,9` (`sync_due`) and `doors/packaging-doctor-judgments.yaml:6,8` (`version_row`, `curl_row`, `launcher_row`) still use the generic names | – | – | real-work S |
| p-43k6sgxn66 | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | `CA/rust/src/declare.rs:329-354` `require_answered` accepts owner question ids only, not discussion D-IDs | – | – | real-work S |
| p-glsrogszi7 | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | `CA/rust/src/model.rs:15` hard-codes `MODEL_DIR`. A second copy sits at `src/report/decision-index.mjs:26`. | – | p-2lb5zjj7wq | real-work S |
| p-2lb5zjj7wq | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | No starting template, no default layerings and no third-language reader exist. Same root cause as p-glsrogszi7. | – | – | real-work L (after p-glsr and plan 261127-1247) |
| p-gyn72duyeg | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | The CA spec defines `parent` (:79) and `exceptions` (:83) but has no rule for when to use a subcomponent and when a path exception. `declare.rs` enforces no such rule. | – | – | real-work M |
| p-jue66ckosx | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | `CA/rust/tests/model_checks.rs` has no check that a door or consumer has a real code edge. Plan 261127-1247 covers only part of it (contract `port`, plan.md:195). | – | – | real-work M |
| p-umgnowaomw | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | `declare.rs:582` checks only that `status` is a valid value, not whether it matches the code. Contradictions remain today: D-T1-1, and D2 from tier 0. | – | – | real-work M |
| p-peokivdmox | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | `CA/rust/src/locate.rs:144` matches by name and words only. The CA spec :145 says hybrid search comes "once documentation H2 search lands". | – | – | real-work M |
| p-kconyfduxm | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | `fgos authority` has only locate/model/declare/render (`src/cli/command-registry.mjs:545`). Step B is listed as a non-goal in the `ds-zfqskcns7j` hand-off. | – | – | real-work L, waits on plan 261127-1247 |
| p-xtgvunuvxy | row | component-authority | 1/kernel/none*/core | 2026-11 (created) | open | `components.yaml` has no `summary` field (grep finds 0). Plan 261127-1247 phases 3 and 8 cover this work (plan.md:199). | – | – | merge-into plan 261127-1247 |
| p-hxpt42sf2w | row | holder-lock | 1/infra/none*/core | 2026-10 (created 10-25) | already-done-on-main | `e5633bda5b` (2026-10-25) "count a process as a workspace writer only by where it works": `HL/route.rs:646-673,708-731`. Tests: `a_cwd_in_the_workspace_counts_only_for_a_process_that_could_be_fgos` (route.rs:967, which asserts that "a prompt or positional path is text") and `predecessor_scan_refuses_unavailable_incomplete_and_names_live_writer` (`distribution/rust/src/git_gate.rs:295`). Caveat: typed `--dir`/`-C` values in argv still count. | – | – | close-with-evidence (tier 0 left it unmapped) |
| p-2uvsezinns | row | holder-lock | 1/infra/none*/core | 2026-11 (-S `bf061ff358` 11-21) | open | On Windows, `HL/route.rs:614-627` `within()` canonicalizes the path on every call. It is called inside loops at `:672` and `:723`, so the work is not done once per process. | – | – | real-work S |
| p-hcwmgb6gkg | row | holder-lock | 1/infra/none*/core | 2026-11 (created) | open | `HL/port.rs:1230-1233` still refuses `BorrowStdio::Files` on Unix. The reason for the refusal is gone: `process/rust/src/mapped.rs:36` has `MappedStdio::File`. | – | – | real-work S |
| p-gh4e2vqm64 | row | holder-lock | 1/infra/none*/core | 2026-11 (created) | open (ready) | `spawnWithLocks` is defined at `src/holder-lock/index.mjs:602`. Its only caller is a test (`test/holder-lock/facade-multiprocess.test.mjs:18,128`). The Rust references are comments only. | – | – | real-work S (delete) |
| p-n22bigucgp | row | holder-lock + config | 1/infra/none*/core | 2026-11 (-S `1b2e408de4` 11-14) | open | `HL/state_root.rs:50-55` reads `HOME` first. `CFG/src/machine.rs:97` reads `USERPROFILE` on Windows. "The lowest crate both depend on" could be `fgos-process`, which is tier 0 (unverified). | might be tier 0 | retiring the `global-fgos-directory` door debt | real-work S |
| p-vp347fcigr | row | holder-lock | 1/infra/none*/core | 2026-11 (-S `d9cb45baf9` 11-21) | open | The 5 tests still assume Unix, e.g. EISDIR in `HL/status.rs:1442-1458`; the file is unchanged since `d982cc4a2b` (11-19). `holder-lock-cross-platform.yml:58` runs the whole crate on Windows (green or red: unverified). `release-assets-check.yml:216` still runs only `tombstone quiesce`. | – | Windows lock-status | real-work M |
| p-bb89e653 | row | holder-lock (by meaning) | 1/infra/none*/core | 2026-07 (-S `ab63d8023b` 07-28) | stale | `resolveHoldTopology` has never been in this repo's code. `git log -S` finds it only in backlog docs and `docs/distillery/sources/beegog.md` (the bee project). | – | – | drop |
| p-fimvrao5qk | row | identity (+config) | 1/infra/none*/core | 2026-10 (created 10-25) | open | Identity has no confinement fact from the OS. Config decides the confinement class from an environment variable that the agent can remove: `CFG/src/session.rs:15-21`, `src/config/facade.mjs:12,34`. | misplaced decision (config) | trust in the confinement class | real-work M |
| p-rckt2abpqe | row | identity | 1/infra/none*/core | 2026-11 (created) | open | `ID/src/provider.rs:393-414` `refresh()` calls `shared::write_cache` while reading; a failed write is only printed | – | read-only confined heads | real-work S |
| p-2bs36vzzlc | row | identity (test) | 1/infra/none*/core | 2026-11 (-S `48b100ce9c` 11-21) | open | `ID/tests/directory.rs:1820-1822`: 300 ms sleep, then `read_dir().next()` | – | – | real-work S |
| p-dygylbfj5r | row | identity | 1/infra/none*/core | 2026-11 (-S `7aeb16b781` 11-16) | open | No test file in `ID/tests/` has a cfg gate, and no workflow runs `-p fgos-identity --no-default-features`. Whether it fails today: unverified (would need a build). | – | – | real-work S |
| p-jjusaqtge3 | row | identity (tests; the cause may be in git, tier 2) | 1/infra/none*/core | 2026-11 (-S `ff60b43f55` 11-17) | open (unverified) | `ID/tests/mint.rs` has no `#[ignore]` for macOS. The macOS job runs `fgos-identity` (`holder-lock-cross-platform.yml:58`); current result unverified. | maybe git-owned | – | real-work S |
| p-koivzbpenm | row | config | 1/kernel/none*/core | 2026-11 (-S `09d9cad578` 11-15) | open (unverified) | 15 test files carry `#![cfg(unix)]`. The gates date from before the row, and the row still saw E0433. No workflow runs an msvc `check --tests`. | – | – | real-work S |
| p-xtawpgzvjy | row | config | 1/kernel/none*/core | 2026-11 (-S `0b529fcf70` 11-12) | open | `CFG/src/schema.rs:35` and `distribution/rust/src/suggest.rs:6` each have their own `distance`. A 4th copy the row does not name: `observe/rust/src/friction.rs:548`. | – | – | real-work S |
| p-ffz65fjo6u | row | config (G4 part; umbrella row spanning tiers) | 1/kernel/none*/core | 2026-11 (title 11-13) | open | `config-platform-unsupported` at `CFG/src/provider.rs:46`, `machine.rs:196`, `files.rs:106`. `lib.rs:27-54` makes doctor/migrate/repair/write Unix-only. | spans tiers | Windows runtime | real-work L |
| p-lndtbwbjjl | row | config (only fault (b) of 5 is config's) | 1/kernel/none*/core | 2026-11 (created 11-15) | open (unverified) | Merge rules sit in `CFG/src/snapshot.rs:325-330`. Whether `executors.<id>.invocations` still replaces instead of merging: unverified. | spans tiers | – | real-work M; split (b) out |
| p-5myxgsdesh | row | convention | 1/domain/none*/core | 2026-11 (-S `625c076d32` 11-21) | half-done | The directory part is fixed: the rule points at `plans/discussions/` and golden case "discussion path" passes (`convention.golden.v1.json:51-54`, `ab72440d55`). Still open: a slug without an id gets "invalid-slug: slug is empty after normalization" (`operations.rs:90,207`), which does not name the flag. | – | – | real-work S |
| plan 261127-1247-component-authority-layerings | plan (draft) | component-authority | 1/kernel/none*/core | 2026-11 | open / half-done | Not on main: `layers.yaml` has no `layerings`. Phase 1 (spec) sits only on branch `component-authority-layerings/p01`. Phases 2-9 wait on owner question `q-o2r2zblera` (plan.md:217-219; the question's status is not in the repo, unverified). | – | p-kconyfduxm, p-xtgvunuvxy, D-T1-3, D-T1-4, tier-0 p-3kjg52xfaa | real-work L |
| plan 261016-1104-holder-lock-kernel-lock-foundation | plan (draft) | holder-lock | 1/infra/none*/core | 2026-10 | already-done-on-main | The crate, fences, Windows driver (`1afc7973f0`), `src/holder-lock/lock-scope.mjs` and `apps/fgos/src/wiring/doctor/holder_lock.rs` exist. The holder-lock spec :8 says "Implemented". Each cutover phase (06-10) is unverified. | – | – | close-with-evidence |
| plan 261016-1306-fgctl-rust-callers-on-holder-lock | plan (draft) | holder-lock (registry rows) | 1/infra/none*/core | 2026-10 | already-done-on-main | `distribution/rust/src/store.rs:25-26` (install.lock through holder-lock), `observe/rust/src/store_lock.rs`, `apps/fgctl/src/main.rs` | – | – | close-with-evidence |
| plan 261021-1656-convention-second-wave | plan (draft) | convention | 1/domain/none*/core | 2026-10 | open (untouched since `b2763b5e48`, 10-21) | None of its families landed: `.githooks/pre-commit:39` still hard-codes `ROOT_FILE_ALLOWLIST`, and `convention.rules.v1.json` has no root-allowlist or skill-target kinds | – | – | owner decision: re-confirm, then real-work L |
| plan 261124-1026-harden-next-round (phase 0: door-row owners) | plan (draft) | component-authority (door model) | 1/kernel/none*/core | 2026-11 | half-done | Same 4 prose `retiredBy` lines as p-gikx34d7bh | – | – | merge-into p-gikx34d7bh |
| plan 261114-2051-rust-verb-migration-program (phase 06: config global dir) | plan (running) | config | 1/kernel/none*/core | 2026-11 | tier-1 part already done | `reports/phase-261114-2255-f0-p06-maintain-globaldir.md`; door `global-fgos-directory.yaml` allows `CFG/src/machine.rs`. The S-steps remain open in higher tiers. | – | – | none for tier 1 |
| ds-7pf7mrpy7f-main-checkout-lock-worktree-commit-scope | discussion (open) | holder-lock (main checkout mutex) | 1/infra/none*/core | 2026-08 | stale | Implemented by `981edd86ed` (2026-08-05): the `hookRunsAtHome` guard at `.githooks/pre-commit:7-16`. A `docs/history/main-checkout-lock-worktree-commit-scope/CONTEXT.md` exists. | – | – | close-with-evidence |
| ds-vlkekfn4nv-herdr-web-dashboard | discussion (open) | herdr-transport (dashboard plugin) | 1/infra/driver*/core | 2026-08 | stale (superseded) | `ds-64l3h22msc` DISCUSSION.md:87 (D12) folds the retired `herdr-web-dashboard` into `fgos-gateway` | – | – | close as superseded |
| ds-64l3h22msc-gateway-cluster | discussion (open) | holder-lock (lock-registry row only) | 1/infra/none*/core | 2026-11 | open | D12 moves the gateway lock under `~/.fgos` (machine scope). `holder-lock/contracts/lock-registry.v1.json:19-23` still says `gateway` is `scope: repo`. | – | – | owner decision → real-work S on the registry |
| component-authority-layerings/p01 | branch | component-authority | 1/kernel/none*/core | 2026-11 | half-done | `123eaf5f07` (spec states the four layerings) is `+` in `git cherry`, and no subject match exists on main | – | plan 261127-1247 phase 1 | land with plan phase 1 |
| component-authority/p03 | branch | component-authority | 1/kernel/none*/core | 2026-11 | stale | Main already has the equivalent of `cf55672b1f`: no `files` def, and component `reason` at `CA/contracts/model.v1.json:113` | – | – | drop |
| opc/scan-lows | branch | holder-lock spec (and docs) | 1/infra/none*/core | 2026-10 | stale | Pre-merge branch of plan 260925-documentation-authority-unification (`status: done`); 1321 commits not on main. Its tier-1 commits are merges of main plus `e6b7efeece`, a spec-header edit that today's spec :7-8 supersedes. | – | – | drop |
| harden/ci-gc-control | branch | holder-lock | 1/infra/none*/core | 2026-11 | stale | Landed as `7af3981940` | – | – | drop |
| s6/p11b | branch | holder-lock | 1/infra/none*/core | 2026-11 | stale | Every commit is `-` (patch-equivalent on main) | – | – | drop |
| sv/fix-dead-writer-recover | branch | holder-lock (path touched) | 1/infra/none*/core | 2026-11 | stale | Landed as `9d8e1c2412` | – | – | drop |
| sv/p04 | branch | config | 1/kernel/none*/core | 2026-11 | stale | Landed as `a750637d32` | – | – | drop |
| sv/p06 | branch | config (path touched) | 1/kernel/none*/core | 2026-11 | stale | `0651f06809` is `-` | – | – | drop |
| v7-invocation-names-fix | branch | config | 1/kernel/none*/core | 2026-11 | stale | `35bec4bb2f` landed as `7d744361cd`; the other commits are `-` | – | – | drop |
| work-data-model/p05h | branch | convention | 1/domain/none*/core | 2026-11 | stale | Landed as `a1022572a8` | – | – | drop |
| work/es-ab-head | branch | identity | 1/infra/none*/core | 2026-10 | stale | `9c376bffc2` is a merge fix-up (removes a duplicate `candidates` field in `mint.rs`); `ID/src/refusal.rs:49-55` on main is correct | – | – | drop |
| D-T1-1 | defect | secrets | 1/infra/none*/core | 2026-10 | open | The secrets spec :7-9,15-17 says "Draft proposal. Not signed… Implementation: Not started". The crate exists since `242b99b00d` (2026-10-19), 650 lines, and is a dependency in `packages/execution/engine/Cargo.toml`. `components.yaml` secrets row says `status: live`. Owner questions open in spec §15 (:305); no backlog row. | – | – | real-work S (sign or re-status) |
| D-T1-2 | defect | herdr-transport | 1/infra/driver*/core | – | open | 1. The row has `paths: []`. Its only crate, `herdr-fgos-common`, does no transport work: it reads dashboard data by shelling out to `fgos triage/list/merge list` (`fgos.rs:403-456`; trait at `ports.rs`). Its users are `herdr-dashboard/` and `apps/fgos-gateway`. 2. The real pane transport is `packages/execution/engine/src/transport/` (tier 5). 3. The row's spec is the retired `herdr-web-dashboard` spec ("Implementation: Carriage only… not certified", :16). 4. `fgos.rs:80-95` `doing_tier` hard-codes the coding workflow's stages from `domains/coding/workflows/feature.yaml`. 5. `herdr-dashboard/` is in no component's `paths`. | hexagon-violation, upward-dependency, domain-leak | ds-64l3h22msc row merges | real-work M (re-model) |
| D-T1-3 | defect | identity, config | 1/infra,kernel/none*/core | 2026-10 | open | Two tier-1 crates depend on `fgos-git` (tier 2). Identity does so by default: its default `provider` feature includes `directory`, which includes `dep:fgos-git` (ID `Cargo.toml`; used at `src/project.rs:13`, `src/mint.rs:121`). Config does so with feature `host-provider` (`CFG/src/provider.rs:16`). Nothing catches this: the tier test reads only `.mjs` under `src/` and `bin/` (`test/architecture.test.mjs:224,339`). Plan 261127-1247 plans a Rust/Cargo edge reader (plan.md:192), but no item names these edges. | upward-dependency | – | real-work M |
| D-T1-4 | defect | component-authority (model) | 1/kernel/none*/core | – | open | Files no component's `paths` covers: `packages/{config,convention,holder-lock,identity}/contracts/`, `packages/config/upgrade-record.md`, `core/config-schema/` and `core/config-standard/` (bundled by `CFG/src/bundle.rs:17`), `packages/host-runtime/` (which holder-lock and convention depend on), `herdr-dashboard/` | – | path mapping for tiers 2-9 | real-work S (host-runtime is in plan 261127 but waits on `q-o2r2zblera`) |
| D-T1-5 | defect | identity | 1/infra/none*/core | 2026-10 | open | The identity spec :8 and :167 say "the two-machine proof on real machines pending". No proposed row records it. | – | – | real-work S |
| D-T1-6 | defect | config | 1/kernel/none*/core | 2026-10 | open | Open item 3 of the config spec :8 says `config-format-legacy-json` should turn from a warning into a failure (it is still a warning at `CFG/src/doctor.rs:314`). p-99951b9e covers only converting the files, not this switch. | – | – | real-work S |

## Unmapped

These rows look related to tier 1 but I did not place them, or placed them in another tier:
- **Herdr pane rows (p-c3a41d07, p-4bkfiw7d3j, p-d2dc4f2e, p-fgnwt6jtns):** by the model's description they belong to herdr-transport, but the code they would change is in `packages/execution/engine/src/transport` (tier 5) or session-host, not in `herdr-fgos-common` (see D-T1-2).
- **p-5igcekysul:** mailbox work (tier 4). Identity would change only if a new door is needed, which the row itself says is not measured yet.
- **p-l342hyqutt:** checking a pin against declared invocations at load could live in config (`validate.rs`) or in runner/executor-model. The owner is unclear.
- **p-y4jpw2klyi:** a test helper that takes an `event-seal` lock. No component owns `test/`.
- **p-io2gcpqudb, p-svch6wlwn3, p-xkkoaq6eoh:** state-root creation is a holder-lock concept, but the changes they ask for are in `fgos-git` (tier 2).
- **p-nykfevjxqf:** event-store work that consumes secrets declarations.
- **p-auqwzzpp4x:** the gate-bypass reader is in `src/state` and work-state, not config.
- **p-8da4b370:** the row says "Runner policy, not part of the Config component".
- **p-eiwz6yypdg:** host performance; includes `lock-status` at 349 ms.
- **p-c6au2dlxpt:** its `area` is component-authority, but the work is in runner (tier 7).
- **Governance or meta rows:** p-52uy2agwoq, p-2qle2tjflb, p-srf5nqbodo, p-ibsx7yqgzw.
- **Door-ledger bookkeeping only:** p-6ectcp6jyg, p-7vhbq46shs, p-uojivokdqy. Each would also edit a door YAML in the component-authority model. I did not let that pull them into tier 1.
- **Open discussions that are not tier 1:** `ds-hbzdweblpr` (gate-bypass), `ds-q7gqhcfobu` (cites the deleted `src/config/global-config.mjs`), `ds-ffiaqun4iv`.

## Model gaps

- **herdr-transport:** the row describes code that lives in tier 5, and its source crate is a work-dashboard reader. Its spec belongs to a retired component (D-T1-2).
- **secrets:** `status: live` contradicts a spec that says "Not started" and is unsigned (D-T1-1).
- **Component-authority spec §4 vs. its test:** the spec (:175-178) promises that "every source file maps to exactly one component" and that import direction is checked. It also says "Implementation: Implemented" (:23). The test only covers `src/` and `bin/` `.mjs` files, so Rust and Cargo edges and `packages/*/contracts` go unchecked (D-T1-3, D-T1-4).
- **Unowned paths:** `packages/host-runtime`, `core/config-*`, `herdr-dashboard/`, and the tier-1 `contracts/` directories (D-T1-4).
- **Confinement class:** config decides it from an environment variable the agent can remove (`session.rs:15-21`). p-fimvrao5qk wants an OS fact owned by identity; neither row's `owns`/`mustNotOwn` covers it.
- **Door `global-fgos-directory.yaml`:** its debt reason names p-n22bigucgp, but its `retiredBy` names S7.

## Method notes

- **Door rows sit inside component-authority.** Doors live in `packages/component-authority/model/doors/`, so the "lowest changed tier" rule would pull every door-debt row into tier 1. I kept those rows with the code they actually change.
- **Origin dates.** `-S` on `docs/backlog.md` returned 2026-11-21 for four rows. Those dates come from real commits that added the rows (`48b100ce9c`, `bf061ff358`, `625c076d32`, `d9cb45baf9`), not from the move `a1022572a8`, so the dates hold.
- **No builds.** Read-only mode meant I could not run cargo or cross-target builds. p-dygylbfj5r, p-koivzbpenm, p-vp347fcigr and p-jjusaqtge3 stay unverified.
- **Question store.** The owner-question store is not in the repo, so the status of `q-o2r2zblera` (the blocker of plan 261127-1247) is unverified.
- **Tooling.** ugrep refused long alternation regexes with context (complexity limit), and zsh rejects a few unquoted `--include=*.rs` patterns; I wrapped those commands in `bash -c`.
- **Plans.** 3 of the 6 tier-1 plans have no `footprint`. Two plans that are still `draft` (holder-lock 4.2 and 4.4a) are already delivered.

tier-1 scan: 57 items (31 rows / 6 plans / 3 discussions / 11 branches / 6 defects), 16 already done, 35 real work