# Step 0 cleanup list (D4), 2026-11-30

Built mechanically from the "disposition" column of `scan-tier-0..9.md`: only items whose disposition is exactly close-with-evidence, drop, or merge-into (conditional ones, e.g. "close once…", "drop or…", are left out). Evidence column is copied from the scan; each scan was spot-checked by the shaper (see each report header). Applying it: backlog rows through the secretary, plans through the supervisor, branches through `fgos worktree remove --delivered-to` / the supervisor, discussions by their own shaper or the secretary. Nothing here deletes code.

## Close (already done on main) — 61

| tier | id | kind | disposition | evidence |
|---|---|---|---|---|
| 0 | p-hwhkre752r | row | close-with-evidence (the non-glibc remainder is p-o2wgf5g52o) | `mapped.rs:528-541` `posix_spawn_file_actions_addclosefrom_np`, commit `e925c2be35` (2026-11-14), which is before the row was filed (11-18). |
| 0 | p-taifrvti2x | row | close-with-evidence | `c3374bde72` (2026-11-25) deleted `src/runner/dispatch/write-scope.mjs` (−174 lines) and added 147 lines to `packages/write-scope/src/lib.rs |
| 0 | p-bxahsop7em | row | close-with-evidence | `src/state/domain-registry.mjs:66-68` uses `domainCatalog()` from `src/util/domain-dirs.mjs:40`. The only `readdirSync` on `domains` is `dom |
| 0 | plan 261016-1104-holder-lock-kernel-lock-foundation | plan (draft) | close-with-evidence (checking the non-tier-0 phases: unverified) | Phase 00/01 outputs exist: `packages/process/contracts/process-facts.judge.v1.json`, `packages/process/rust/src/{facts,control}.rs`, `tests/ |
| 0 | plan 261023-1649-yaml-config-slice-c-node-door-cutover | plan (running) | close-with-evidence (D-12 remainder: unverified) | `src/util/third-party/` (js-yaml) is gone; yaml-document spec line 8 says the Node door has been done since 10-23 |
| 0 | plan 261115-1501-rust-verb-migration-s4 | plan (draft) | close-with-evidence (whole-plan status: unverified) | `reports/phase-261115-1627-s4-p02-machine-services.md:7` created `spawn.rs` `run_bounded`, which exists on main |
| 0 | ds-rgiiiu46gz-state-runner-merge-boundary | discussion (open, 2026-08) | close the tier-0 part; the state/runner remainder belongs to a higher tier | Its D2 decision (move `session-identity.mjs` into `src/util/`) is done: `src/util/session-identity.mjs` exists |
| 1 | p-adv35azsca | row | close-with-evidence | already-done-on-main |
| 1 | p-mxhphe4kga | row | close-with-evidence | stale |
| 1 | p-hxpt42sf2w | row | close-with-evidence (tier 0 left it unmapped) | already-done-on-main |
| 1 | plan 261016-1306-fgctl-rust-callers-on-holder-lock | plan (draft) | close-with-evidence | already-done-on-main |
| 1 | ds-7pf7mrpy7f-main-checkout-lock-worktree-commit-scope | discussion (open) | close-with-evidence | stale |
| 1 | ds-vlkekfn4nv-herdr-web-dashboard | discussion (open) | close as superseded | stale (superseded) |
| 2 | p-svch6wlwn3 | row | close the topology part; real-work S for the rest | half-done |
| 2 | p-k6apgwaddh | row | close-with-evidence | already-done-on-main |
| 2 | p-d2dc4f2e | row | close the tier-2 part; re-map the rest to execution | half-done |
| 2 | plan 261018-0914-git-component-fgos-git | plan (running) | close-with-evidence | stale |
| 2 | plan 261106-1216-doctor-readiness-only | plan (running) | close the tier-2 part | stale for tier 2 |
| 3 | p-cz7myhbnxu | row | close-with-evidence | `0ca974fa3f` (11-15) deleted `sync`/`exportJsonl` from `node-addon/src/event_store.rs` and `src/event-store/native.mjs`. `38815ffc98` (11-15 |
| 3 | p-kmavlfevvu | row | close-with-evidence (the work lives in plan 261122-2110) | already-done-on-main (its Done-when only asks for a shaped discussion) |
| 3 | p-b4bf2p4iv7 | row | close-with-evidence | already-done-on-main |
| 3 | p-y3umlovk73 | row | close-with-evidence | already-done-on-main (the "ASC is ACE's only reader" clause is unverified) |
| 3 | p-25q7tz6jtt | row | close-with-evidence | already-done-on-main |
| 3 | 261016-1306 | plan (draft) | close the tier-3 part with evidence | already-done-on-main (tier-3 part) |
| 3 | ds-e26zcar63f | discussion (open) | close-with-evidence (settle it) | stale |
| 3 | ds-liu5g4k3gh | discussion (open) | close or settle; its work lives in the plan | half-done |
| 4 | p-vwaujnak4j | row | close-with-evidence | already-done-on-main |
| 4 | p-uqanurjt42 | row | close-with-evidence | already-done-on-main |
| 4 | p-j34i2oxhkr | row | close-with-evidence | already-done-on-main |
| 4 | p-lerdf5mjjp | row | close-with-evidence | already-done-on-main |
| 4 | p-nl4upzcvyh | row | close-with-evidence | already-done-on-main |
| 4 | 261023-0013 (V5) | plan (draft) | close-with-evidence | stale |
| 4 | 261024-2124 | plan (draft) | close-with-evidence | stale |
| 4 | 261030-0323 (V9) | plan (ready) | close-with-evidence | stale |
| 4 | 261109-1147 need-ack | plan (draft) | close-with-evidence | stale |
| 4 | 261023-1411 (V7) | plan (draft) | close-with-evidence plus re-scope the remainder | half-done (unverified) |
| 5 | p-hzzcgzhrv6 | row | close-with-evidence | already-done-on-main |
| 5 | p-kghvlvmj6s | row | close-with-evidence | already-done-on-main |
| 5 | p-mpyb43sqfw | row | close-with-evidence | already-done-on-main |
| 5 | p-vwkuthtqds | row | close-with-evidence | already-done-on-main |
| 5 | p-fsg6aolefe | row | close-with-evidence | already-done-on-main |
| 5 | p-ficygecgfb | row | close-with-evidence | already-done-on-main |
| 5 | p-v4bz62azhu | row | close-with-evidence | already-done-on-main |
| 6 | p-qkup63kpxm | row | close-with-evidence | already-done-on-main |
| 6 | 261101-2138 | plan (draft) | close-with-evidence (set status to done) | already-done-on-main |
| 6 | 261020-2014 | plan (running) | close-with-evidence | already-done-on-main |
| 7 | p-a6yyrbo4ix | row | close-with-evidence | already-done-on-main |
| 7 | p-b91d487a | row | close-with-evidence | already-done-on-main |
| 7 | p-4b7dd2ed | row | close-with-evidence | already-done-on-main |
| 7 | 261020-1757 | plan | close-with-evidence, or re-scope into p-xzc4voe4zh | stale (`running`, last touched 11-21) |
| 7 | ds-5gvfie2lge | discussion | close | already-done-on-main |
| 7 | ds-ah5r4zn2ab | discussion | close | already-done-on-main |
| 7 | ds-izwfo6f267 | discussion | close | already-done-on-main |
| 7 | ds-xjmfky7ich | discussion | close | already-done-on-main |
| 8 | p-6csvjy3oqv | row | close-with-evidence | already-done-on-main |
| 8 | p-xuazywhh56 | row | close-with-evidence | already-done-on-main |
| 8 | p-pcfbembv6e | row | close-with-evidence | already-done-on-main (superseded) |
| 8 | p-dkiyey4ttl | row | close-with-evidence | already-done-on-main |
| 9 | p-pvs4go2qei | row | close-with-evidence | already-done-on-main |
| 9 | p-26c4a4fd | row | close-with-evidence | already-done-on-main |
| 9 | 261115-1501-rust-verb-migration-s4 | plan (draft) | close-with-evidence (status fix) | already-done-on-main |

## Drop (stale or superseded) — 65

| tier | id | kind | disposition | evidence |
|---|---|---|---|---|
| 0 | s6/p19c-run | branch | drop | Its `packages/process` commit is patch-equivalent on main (`git cherry` −). Its `src/native` commit landed as `2e3b89d764`, and the run rout |
| 0 | s6/p19c-win | branch | drop | Both commits are patch-equivalent on main |
| 0 | s6/p20-3 | branch | drop | `9f695f272b` landed as `140995d66f`; `bea10e871c` is local WIP, and its deletion landed as `1fe17944c0` |
| 0 | s6/p20-3-rework | branch | drop | Landed as `140995d66f` and `1fe17944c0` |
| 0 | s6/p21-wip-s2 | branch | drop | The WIP `d798413442` (`purposeSeatOf` / `unservedToolAbilitiesOf`) is on main in a reworked form: `src/native/execution-door.mjs:11,629-652` |
| 1 | p-dgwzh6pm4s | row | drop (moot) | stale |
| 1 | p-bb89e653 | row | drop | stale |
| 1 | component-authority/p03 | branch | drop | stale |
| 1 | opc/scan-lows | branch | drop | stale |
| 1 | harden/ci-gc-control | branch | drop | stale |
| 1 | s6/p11b | branch | drop | stale |
| 1 | sv/fix-dead-writer-recover | branch | drop | stale |
| 1 | sv/p04 | branch | drop | stale |
| 1 | sv/p06 | branch | drop | stale |
| 1 | v7-invocation-names-fix | branch | drop | stale |
| 1 | work-data-model/p05h | branch | drop | stale |
| 1 | work/es-ab-head | branch | drop | stale |
| 2 | heads-stable-and-able/p06b | branch | drop | stale |
| 2 | landing-load-dirty-main/p02 | branch | drop | stale |
| 2 | landing-load-dirty-main/p04-r2 | branch | drop | stale |
| 2 | orchestration-skeleton/p16 | branch | drop | stale |
| 2 | sv/fix-land-dirty | branch | drop | stale |
| 2 | sv/fix-retained-chains | branch | drop | stale |
| 2 | sv/p07a | branch | drop | stale |
| 2 | sv/p07a2 | branch | drop | stale |
| 2 | sv/p14a | branch | drop | stale |
| 3 | ds-fxk42e32f4 | discussion (open) | drop (superseded by the Event Store; unverified) | stale |
| 3 | ds-3c3n4rgrmj | discussion (open) | drop (unverified) | stale |
| 3 | delete-dead-node-execution-closure/p04 (+p04r, p05r, p07r) | branch | drop | stale |
| 3 | fix/codex-hook-trust | branch | drop | stale |
| 3 | heads-stable-and-able/p02, p02b, p02c, p05, p06, p06b, p06f | branch | drop | stale |
| 3 | sv/p03, sv/p10 | branch | drop | stale |
| 3 | work/es-ab-head (+es-cutover, es-dedupe) | branch | drop | stale |
| 4 | mail/v9-accept-row | branch | drop | stale |
| 4 | sv/fix-lead-worktree | branch | drop | stale |
| 4 | sv/fix-ticket-detail | branch | drop | stale |
| 4 | sv/p06b | branch | drop | stale |
| 5 | p-e6425aa9 | row | drop (re-file the flag if wanted) | stale |
| 5 | 261023-1619 | plan (ready) | drop | stale |
| 5 | ds-kpu7xkt7lg, ds-u3dwazrkow, ds-ap6oxl3vem, ds-bkz476ljkx, ds-gdw3t3usm5, ds-jv4cpowymp, ds-6pjs5h4bnm, ds-dprl34qtmj, ds-fy3ewylkwu | discussion (open), 9 items | drop / park (owner) | stale |
| 5 | `delete-dead-node-execution-closure/p04`, `p07r` | branch | drop | stale |
| 5 | `execution-read-door/parity-runner` | branch | drop | stale |
| 5 | `stop-wake-never-fire/p06` | branch | drop | stale |
| 6 | p-88b4ae1e | row | drop | stale |
| 6 | delete-dead-node-execution-closure/p07 | branch | drop | stale |
| 6 | s6/p21-del2-wip | branch | drop | already-done-on-main |
| 7 | p-4c81ca74 | row | drop (superseded) | stale |
| 7 | p-af05e742 | row | drop (superseded) | stale |
| 7 | STR36 | row | drop | stale |
| 7 | 261113-0124 | plan | drop (set superseded) | stale |
| 7 | delete-dead-node-execution-closure/p07r | branch | drop branch | already-done-on-main |
| 7 | h2-step2-core-write-door/p01 | branch | drop branch | already-done-on-main |
| 7 | h2-step2-core-write-door/p04 | branch | drop branch | already-done-on-main |
| 7 | harden/t8-p05-source-doctrine | branch | drop branch | already-done-on-main |
| 7 | shape/work-data-model | branch | drop branch | already-done-on-main |
| 8 | p-755psfxpmh | row | drop | stale |
| 8 | 261117-1430-portfolio-driving-draft | plan (draft) | drop (withdraw) | stale |
| 8 | heads-stable-and-able/p07d | branch | drop | stale |
| 8 | work-data-model/p06b | branch | drop | stale |
| 8 | shape/secretary-supervisor-powers | branch | drop | stale |
| 8 | shape/supervisor-review-2 | branch | drop | stale |
| 9 | 261113-0124-docos-retrospective-claim-units | plan (draft) | drop | stale |
| 9 | ds-q7gqhcfobu-fgos-plugin-cli-resolution | discussion (open) | drop | stale |
| 9 | heads-stable-and-able/p06f | branch | drop branch | stale (landed) |
| 9 | work-data-model/p05e | branch | drop branch | stale (superseded) |

## Merge into another item — 20

| tier | id | kind | disposition | evidence |
|---|---|---|---|---|
| 0 | p-99951b9e | row | merge-into config row; close the yaml-document part | `docs/platform/yaml-document/spec.md:7-8` is signed and says the crate and Node door are done. Still open there: Windows load G4 at `:186`.  |
| 1 | p-xtgvunuvxy | row | merge-into plan 261127-1247 | open |
| 1 | plan 261124-1026-harden-next-round (phase 0: door-row owners) | plan (draft) | merge-into p-gikx34d7bh | half-done |
| 3 | ds-2la64d7syu | discussion (open) | merge into p-pwk2jfpvqv | open |
| 3 | any-agent-row-and-planner-claim/p01 | branch | merge into plan 261130-0940 | half-done |
| 4 | p-v5on3imj3d | row | merge-into p-hrdctochba | open |
| 4 | p-fb2xkcrnky | row | merge-into p-dlnzf4fqru | duplicate |
| 4 | p-nxr47yacrc | row | merge-into plan 261117-0831 | open |
| 4 | confined-heads-use-write-doors/p05 | branch | merge-into plan 261130-0840 | half-done |
| 5 | p-wrmq4pnasu | row | merge-into p-sozeraj6zq | duplicate |
| 6 | p-f367pplkhu | row | merge-into 261125-1125 | open |
| 6 | p-xz3rns7o52 | row | merge-into ds-3in4yb5thk | duplicate |
| 7 | p-ixrbglli5o | row | merge-into 261127-1003 | half-done |
| 7 | p-aqrzttaszj | row | merge-into p-xzc4voe4zh | duplicate |
| 7 | ds-33pv4loun5 | discussion | merge-into STR52 | open |
| 8 | p-dcntoale6b | row | merge-into p-gnx7adt4xt | open |
| 8 | p-rv6ulfgb2k | row | merge-into p-eldzmhlkl5 | open |
| 8 | any-agent-row-and-planner-claim/p02 | branch | merge-into p-w2ixr4lyqh | half-done |
| 9 | p-bssnrehp7e | row | merge-into p-7eb9e65b | open (unverified) |
| 9 | ds-heog63l6a7-rust-verb-s4-revalidate | discussion (paused) | merge-into 261115-1501 | duplicate |

