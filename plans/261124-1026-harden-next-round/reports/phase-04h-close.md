# Phase 4h: T9 layer close (host, surface, packaging, report)

Measured on branch `plan/harden-next-round-side` at `9322342ad6` (2026-12-15), against `74d843425c` (the 2026-12-14
column of `phase-00-recount.md` §1). Layer commits, in branch order: `dbc3ce06d4` (4b), `72b58d8f0b` (census regen
after the rebase onto the gate door), `52df1aebf9` (4c), `9d9d1f501b` (4d), `39e0dc3db9` (4e), `f3a022657e` (4f),
`8f4d0b52df` (4g), `c99adf9820` (a 4g test follow-up), `2a167d7ad7` (4a). Per-phase deltas are measured parent → commit,
so the table separates this layer from the T2–T3, T6 and T8 commits interleaved with it.

## 1. Before and after

| Measure | `74d843425c` | before 4b (`dbc3ce06d4^`) | `9322342ad6` | T9's own share | Phases |
|---|---|---|---|---|---|
| `git ls-files 'src/*.mjs' 'bin/*.mjs'` | 249 files, 62,071 lines | 227 files, 55,997 lines | 197 files, 44,086 lines | −26 files, −11,451 lines | 4b −1/−436, 4c −1/−941, 4d −5/−303, 4e −7/−1,495, 4g −12/−4,869, 4a 0/−3,407 (registry became a loader) |
| `"legacy-cli"` routes | 55 | 50 | 45 | −5 | 4b −4 (`compound`, `doc-sources`, `authoritative-match`, `doc-registry`), 4c −1 (`plan-lint` native) |
| door rows (`model/doors/*.yaml`) | 85 | 85 | 84 | −1 | 4a retired `verb-manifest-projection` |
| door rows whose `retiredBy` names S6b/S7 | 22 | 21 | 15 | −6 | 4f relabelled the rows already Rust-only or lasting (`classify-a-failed-event-store-child`, `release-source-payload-selection`, `shell-rc-fgos-lines`, `locate-and-read-a-project-config-file`, `capability-rows-hold-jobs-and-tool-abilities`, `no-node-from-native-packaging` moved to `#T7`) |
| doctor rows `bridge:S6b|S7` (`grep -c` lines) | 14 | 10 | 10 | 0 | none is T9's own (inventory T9 §3); the −4 is T6 (3d) |
| Rust→Node bridges | 4 | 2 | 2 | 0 | T9 owns none; `doctor/bridge.rs` goes in 5p, `run.rs`→`admission-peer.mjs` in 3i |
| Node verb-manifest authoring source | `command-registry.mjs` 3,504 lines + `export-command-selectors.mjs` 504 | same | `command-{manifest,routes}.json` hand-edited, invariants as Rust tests; the registry is a JSON loader for the legacy payload | — | 4a |

## 2. One-door rows of the layer (`phase-00-recount.md` §3, refreshed)

| Door row (job) | Kept door | Node door removed | State at `9322342ad6` |
|---|---|---|---|
| verb-manifest-projection | `command-{manifest,routes}.json` | `command-registry.mjs` projection, `scripts/export-command-selectors.mjs` | retired (row deleted, 4a) |
| render-cli-help-from-the-manifest | `apps/fgos/src/help.rs` over the manifest JSON | the generator entry | generator gone (4a); one Node entry left, the legacy payload's loader; `retiredBy` "S7: the legacy payload's loader retires with the payload" — the phase-0 "keep, no `retiredBy`" verdict lands when the loader goes (5p) |
| decide-the-lane-of-an-invocation | `routing.rs` over `command-routes.json` | `export-command-selectors.mjs` | generator gone (4a); the row retires with the legacy lane (5q), as phase 0 corrected |
| writer-and-session-id-environment | Rust host | `command-registry.mjs` entry | no Node entry left; `retiredBy` S7 until the Node readers of the payload go (5o) |
| agent-hook-table | `agent_hooks.rs` | mailbox script entries | closed (4g): lasting, no step name, no Node entry |
| process-control-signal, process-facts-proc | `packages/process` | mailbox script debt | script debt cleared (4g); the remaining Node entries are T7's (5o), `retiredBy` names `#T7` (4f) |
| canonical-json-bytes | `packages/canonical-json` | — | lasting; the one Node exception goes with its module (5o); H11 declined (§3) |
| no-node-from-native-packaging, node-rows-bridge | distribution manifest without Node; `doctor.rs` | `legacy_exec.rs` lane, `bridge.rs`, `doctor-bridge.mjs` | moved to T7 (4f relabel), as phase 0 §4 decided: they need the payload gone (5p, 5q) |
| global-fgos-path-cache | `bin_cache.rs` | `src/setup/bin-discovery.mjs` | the file stays: its one importer left is `scripts/herdr-cockpit-notify.mjs` (5a's footprint; `src/evolve/iron-law.mjs` no longer imports it); it goes with that caller or in 5p. `retiredBy` S7 |
| doctor-readiness-registry | `doctor.rs` + registry JSON | `registrations.mjs`, `checks.mjs` | `checks.mjs` deleted and the dead `checkAgentClaimsResolve` body removed (4d); the rest of `registrations.mjs` holds T6/T7 bodies (3g, 5i, 5n), so the row stays S7 until 5p |
| release-source-payload-selection, shell-rc-fgos-lines, locate-and-read-a-project-config-file, classify-a-failed-event-store-child | the Rust crate of each | — (already Rust-only) | closed (4f): lasting, no step name |
| retired-node-s5-hook-script | `agent_hooks.rs` legacy marker | — | relabelled (4f): goes at the next hook-table marker prune, no step name |

No row of the layer carries severity high or above; the medium rows (`doctor-readiness-registry`,
`no-node-from-native-packaging`, `process-control-signal`) each name an owning phase of T7 above. No High finding of
the layer is left unreproduced or unowned (acceptance 2).

## 3. HARDEN carry-over assigned to T9 (`phase-00-recount.md` §5)

| Item | Verdict | Source |
|---|---|---|
| H2 entry loads 211 modules; Node +2,136; PATH walkers | dies with Node (5p): `bin/fgos.mjs`, `src/runner/paths.mjs` and `src/setup/bin-discovery.mjs` are T7's | inventory T9 §5; §2 above |
| H2 doctor 15 s vs 12 s | live-proof, re-measured by fg-server2 on the activated release after the land (§5); the bridged rows that spawn Node (10 lines) go in 3g, 5i, 5n, 5p | `bridge.rs` |
| H2 H9b echo fixture, Node `version` arm, did-you-mean copy, row catalog twice, H9d RouterPolicy | closed (already fixed at phase 0) | inventory T9 §5 |
| H2 H9c tautological admission gate | declined (Rust-only; owner deferred 2026-11-18; Q-F default (a) stands) | `p-ltwb2h3k6s` |
| H2 first-run text in three places | declined (intended copies pinned by a test; Q-F (a)) | `apps/fgos/src/main.rs` first-run comment |
| H2 H11 canonical-JSON producer twin | declined (repo tooling stays a script; Q-F (a)) | `scripts/lib/release-artifact.mjs`, row `canonical-json-bytes` |
| H3 `is_store_entry_name` | closed (4f): one rule, `packages/distribution/rust/src/store.rs` `is_store_entry_name`, used by `uninstall.rs` | `f3a022657e`, `packages/distribution/rust/tests/store_entry_names.rs` |
| H3 MUST fails UX-01, RS-03 | declined (Q-F (a)); CMD-08, DOC-02, INS-04 closed; the feature ideas stay in the owner-ideas list | inventory T9 §5 H3 |
| H3 `setup` pieces of D2 | closed (already fixed) | inventory T9 §5 H3 |
| H3 `doctor-bridge.mjs` with the last bridged row | T7 (5p) | §2 above |

## 4. Net Δ per language (layer commits, `git show --numstat`)

| Kind | Added | Deleted | Net |
|---|---|---|---|
| Node (`*.mjs`, `*.js` outside tests) | 109 | 17,014 | −16,905 |
| Tests (`test/**`, `*/tests/**`) | 551 | 16,157 | −15,606 |
| Rust (`*.rs` outside `tests/`) | 1,653 | 152 | +1,501 |
| Other (contracts, specs, model, generated files, changelog) | 2,478 | 18,522 | −16,044 |

Node + Rust + tests: −31,010 (acceptance 3 holds with no increase to pay for). The Rust increase is the `plan-lint` port
(4c, `packages/execution/rust/src/plan_lint.rs` and its wiring), the store-entry-name rule (4f) and the manifest
invariants moved from the generator into Rust tests (4a). The "other" deletions are mostly the stale
`docs/doc-registry.{md,json}` (4b) and the frozen mailbox fixtures (4g).

## 5. Owner ideas and live-proof items

Owner ideas met in this layer (RUL104: recorded, not done): none new. The H3 feature ideas (CMD-07, UX-14, CFG-01/03,
UPD-01/PRN-04, INS-15, ONB-09/TST-04) stay in the owner-ideas list of
`plans/reports/closing-261112-1817-harden-packaging-distribution.md`.

`[core][live-proof: fg-server2]` items of this layer (acceptance 5): `fgos doctor` and the smoke run green on the
activated release after the land; doctor wall time at or below 12 s (H2); p50/p95 cold and warm of `plan-lint` (now
native) and of `--help`/`--help --json` (manifest data) before and after, same machine and load class.

## Verification

This phase writes only this report. Per the owner's phase rule for this branch (2026-12-15: affected tests per phase,
the whole-suite gate is the plan's final gate before its one land), no test is affected; the counts above are
reproducible with `git ls-tree`/`git show` at the named commits (command in the phase commit message).
