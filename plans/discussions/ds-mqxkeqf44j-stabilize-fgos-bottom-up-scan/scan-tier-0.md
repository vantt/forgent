# Tier-0 scan (pilot), 2026-11-30

Read-only Explore subagent run by the shaper as discussion scouting (`fgos run` refused: verb-not-granted for shaper). Spot-checked by the shaper: D3 (`packages/process/rust/` absent from every `paths`), p-hwhkre752r (`mapped.rs:541`, `e925c2be35` 2026-11-14), p-taifrvti2x (`c3374bde72` deletes `src/runner/dispatch/write-scope.mjs`). Other rows unchecked.


All 26 tier-0 backlog rows are still `proposed`. On main, 3 of them are already done, 2 are partly done, and 21 are still open. Of those 21, 4 are tier 0 only through the "lowest cited tier" rule; the work itself sits in a higher tier. None of the 5 unmerged branches carries tier-0 work that main lacks. No TODO, FIXME, `todo!` or `unimplemented!` markers exist in tier-0 paths. I changed no files.

Tier-0 paths taken from `packages/component-authority/model/components.yaml`:
- **process:** `src/native/`
- **platform-foundations:** `src/util/`
- **containment-port:** `packages/process/contracts/`
- **one package each:** `packages/durable-file/`, `packages/canonical-json/`, `packages/yaml-doc/`, `packages/write-scope/`, `packages/graph/`, `packages/resource-referee/`

`packages/process/rust/` appears only in `source:`, never in any component's `paths:` (see defect D3). I still treated it as tier 0 (process / containment-port).

## Items

| id | kind | component | origin month (+how) | state | evidence | blocks | disposition |
|---|---|---|---|---|---|---|---|
| p-3edh5bpeet | row | process | 2026-11 (`-S"survivor scan"` docs/backlog.md → 11-14) | open | `packages/process/rust/src/containment/linux.rs:543,560` still reads `/proc/{pid}/environ` itself | – | real-work S |
| p-5zazr53vd2 | row | process | 2026-11 (-S → 11-13) | open | `platform/linux.rs:683-699`: the 250 ms deadline is still set per call inside `read_settled`. The row's name `read_cmdline` is out of date. | – | real-work S |
| p-de33q7h2ds | row | process | 2026-11 (-S → 11-15) | open | `platform/windows_job.rs:403` `creation_time`, `:419` `open_for_wait` still exist. The row cites the wrong path (`src/windows_job.rs`). | – | real-work S |
| p-fdw5nlu3ev | row | process | 2026-11 (-S → 11-14) | open | `containment/linux.rs:35` `INFO_POLL` 500 µs; `:613-627` `read_child_pid` sleeps and polls | – | real-work S |
| p-mw7tpl7rky | row | process | 2026-11 (-S → 11-21, also in the title) | open | 5 copies of the process-snapshot walk: `platform/windows.rs:242`, `platform/windows_job.rs:703`, `holder-lock/rust/src/route/hold.rs:485`, `apps/fgos/tests/windows_support/mod.rs:126`, `tools/platform-probe/src/windows.rs:139` | – | real-work M |
| p-pjc36yau3r | row | process | 2026-11 (-S → 11-15) | open | `.github/workflows/ci.yml:386-415`: clippy runs only in `rust-workspace` on `ubuntu-latest`. Whether Windows clippy is clean today is unverified. | – | real-work S |
| p-xqkchdr6iy | row | process (+holder-lock) | 2026-11 (-S → 11-13) | open | `holder-lock/rust/src/route.rs:694` `let Some(first) = first else { return false };`. `docs/platform/process/spec.md:110,158` does not say that an argv still empty after the settle window is "unreadable". | – | real-work S |
| p-edapguuh6j | row | process (+identity) | 2026-11 (-S → 11-12) | open | `containment/windows.rs:15,210-214` private `random_token` using `BCryptGenRandom`; `identity/rust/src/text.rs:8-25`. Two more `/dev/urandom` readers the row does not name: `config/rust/src/machine.rs:192`, `terminal-control/rust/src/core.rs:103`. | – | real-work M |
| p-o2wgf5g52o | row | process | 2026-11 (-S → 11-14) | open | `mapped.rs:236-239`: the non-glibc fallback still uses `Command`. There is no `POSIX_SPAWN_CLOEXEC_DEFAULT` or `close_range` in the crate. | – | real-work M |
| p-hwhkre752r | row | process | 2026-10 (row text: "found 2026-10-24"; -S gives 11-14, likely matching p-o2wg's text) | already-done-on-main | `mapped.rs:528-541` `posix_spawn_file_actions_addclosefrom_np`, commit `e925c2be35` (2026-11-14), which is before the row was filed (11-18). Proof: `packages/process/rust/tests/spawn_mapped.rs` | – | close-with-evidence (the non-glibc remainder is p-o2wgf5g52o) |
| p-3ha3yzzsdl | row | process | 2026-10 (row text: 10-24; -S → 11-18) | half-done | Only the gate is left: `run-supervisor/rust/src/gate/unix.rs:739` `spawn_with_fds`. No steps-runner or herdr caller found. Its `/dev/fd` walk is still at `control.rs:458-463`. | – | real-work S |
| p-yahseaukly | row | process | 2026-11 (-S → 11-15) | open | Raw start-time strings: `containment/linux.rs:461`, `platform/linux.rs:101,112`, `facts.rs:791`, `platform/windows.rs:661`. That is more sites than the 3 the row names. | – | real-work S |
| p-ijbjnmrr4v | row | process (mapped by the target crate it names, `fgos-process`; the cited paths are higher tier) | 2026-11 (-S → 11-15) | half-done | The crate has `pub fn tuple_of` at `process/rust/src/control.rs:109` and the git node-addon copy is gone. Copies remain at `apps/fgos/src/wiring/gateway_control.rs:311` and `run-supervisor/rust/src/supervise/terminal.rs:539`. | – | real-work S |
| p-tvwy24txpj | row | process | 2026-11 (created 11-24, not migrated) | open (owner decision) | `doors/run-bounded-child.yaml:58` `retiredBy: "p-tvwy24txpj…"`; `spawn.rs` has no caller-owned containment mode | retiring the `run-bounded-child` door row; p-gikx34d7bh lists it | owner decision, then real-work M or drop with a recorded reason |
| p-wo7rsefi7n | row | durable-file | 2026-11 (-S → 11-15) | open | `git/rust/src/wal.rs:3474-3476` loose prefix/suffix match (the row says `:2766`, which is out of date). `durable-file/rust/src/lib.rs` exports no temp-name predicate (its `pub fn`s are at lines 77-509). | – | real-work S (needs Git OPC review) |
| p-gnx7adt4xt | row | write-scope | 2026-11 (created 11-28) | open | `packages/write-scope/src/lib.rs:167` `parts[0] == ".fgos"` returns false. The tests at `:731-735` lock that rule in, so changing it is a design call. | rule-unit phases still land by hand (plans 261127-0144/0151) | real-work M |
| p-taifrvti2x | row | write-scope (named package, no path cited) | 2026-11 (created 11-24) | already-done-on-main | `c3374bde72` (2026-11-25) deleted `src/runner/dispatch/write-scope.mjs` (−174 lines) and added 147 lines to `packages/write-scope/src/lib.rs`. `doors/footprint-write-scope-overlap-rule.yaml` lists no dispatch file, `debt: []`, and `retiredBy` is now S7. | – | close-with-evidence |
| p-3kjg52xfaa | row | platform-foundations | 2026-11 (created 11-28) | open | `src/util/` holds 24 files | waits on step A of ds-zfqskcns7j; plan 261127-1247 phases 6 and 9 prepare per-file exceptions | real-work L |
| p-yaq4izm2x5 | row | platform-foundations | 2026-11 (-S → 11-15) | half-done | `src/util/session-identity.mjs:12` `ENV_ORDER` is still a Node copy. The shell script now asks `fgos identity` (`plugins/fgOS/skills/terminal/terminal-port.sh:18-21`) but still reads `FGOS_SESSION_ID` first at `:29`. | – | real-work S |
| p-wn7ss4iyab | row | platform-foundations (+distribution) | 2026-11 (-S → 11-09) | open | `src/util/host-bin-path.mjs:87-89` trusts `activation.releasePath`; `distribution/rust/src/shim.rs:68,74,119` does too | – | real-work M (trust boundary) |
| p-rypvkc3kai | row | platform-foundations (only by the lowest-tier rule; `src/util` is cited as a reference) | 2026-11 (-S → 11-14) | open | `herdr-fgos-common/rust/src/fgos.rs:375-381` builds the installation shim path itself | – | real-work S, belongs in herdr/distribution's tier |
| p-bxahsop7em | row | platform-foundations (by rule; the change is in `src/state`) | 2026-11 (-S → 11-09) | already-done-on-main | `src/state/domain-registry.mjs:66-68` uses `domainCatalog()` from `src/util/domain-dirs.mjs:40`. The only `readdirSync` on `domains` is `domain-dirs.mjs:23`. Fixed by `86647c9b96` (2026-11-13). | – | close-with-evidence |
| p-2a3mlt6ufk | row | process (by rule; it cites `src/native/*.mjs` only as examples) | 2026-11 (created 11-23) | open | No guard test or `.mjs` list found in `test/` or `scripts/` | ordered before p-vwpnx4gpow | real-work S, belongs to tooling/tests |
| p-kvqp2ih4mf | row | process (by rule; the work is in supervision) | 2026-11 (created 11-26) | open | No capacity gate in `packages/supervision` or `src`. It only reads input through `platform/linux.rs`. | blocks task-run-cap (ds-ipvis4jkpc §3 row 4) | real-work L, re-map to supervision |
| p-3c9e7a15 | row | yaml-doc (by rule; cited as the example already done) | 2026-10 (-S → 10-23) | stale for tier 0 | `packages/yaml-doc/upgrade-record.md` and `rust/tests/third_party_integrity.rs` exist; the rest is about other dependencies | – | re-map to distribution |
| p-99951b9e | row | yaml-document (+config) | 2026-10 (-S → 10-22) | half-done | `docs/platform/yaml-document/spec.md:7-8` is signed and says the crate and Node door are done. Still open there: Windows load G4 at `:186`. The global-file conversion on each machine is not verifiable from the repo. | – | merge-into config row; close the yaml-document part |
| plan 261125-2137-domain-agnostic-item-component | plan (draft) | durable-file (test only) | 2026-11 (created) | open | The footprint includes `packages/durable-file/rust/tests/dir_replace.rs` (plan.md:37, phase 9 at :166) | – | real-work L, owned by the item-component plan, not tier 0 |
| plan 261016-1104-holder-lock-kernel-lock-foundation | plan (draft) | process / containment-port | 2026-10 (dir name) | stale (tier-0 phases delivered) | Phase 00/01 outputs exist: `packages/process/contracts/process-facts.judge.v1.json`, `packages/process/rust/src/{facts,control}.rs`, `tests/judge_vectors.rs`. Status is still `draft`. | – | close-with-evidence (checking the non-tier-0 phases: unverified) |
| plan 261023-1649-yaml-config-slice-c-node-door-cutover | plan (running) | yaml-document / platform-foundations | 2026-10 | stale (tier-0 part delivered) | `src/util/third-party/` (js-yaml) is gone; yaml-document spec line 8 says the Node door has been done since 10-23 | – | close-with-evidence (D-12 remainder: unverified) |
| plan 261115-1501-rust-verb-migration-s4 | plan (draft) | process / platform-foundations | 2026-11 | stale (executed; 13 reports) | `reports/phase-261115-1627-s4-p02-machine-services.md:7` created `spawn.rs` `run_bounded`, which exists on main | – | close-with-evidence (whole-plan status: unverified) |
| ds-ipvis4jkpc-release-chain-command | discussion (paused) | resource-referee (as consumer) | 2026-11 | open | DISCUSSION.md:17,45: every conflict between plans must go through `resource-referee`; supervision admission does not use it today. Whether the referee crate itself needs a change: unverified. | p-kvqp2ih4mf | owner decision; any work lands in supervision |
| ds-rgiiiu46gz-state-runner-merge-boundary | discussion (open, 2026-08) | platform-foundations | 2026-08 | stale for tier 0 | Its D2 decision (move `session-identity.mjs` into `src/util/`) is done: `src/util/session-identity.mjs` exists | – | close the tier-0 part; the state/runner remainder belongs to a higher tier |
| s6/p19c-run | branch | process / `src/native` | 2026-11 | stale | Its `packages/process` commit is patch-equivalent on main (`git cherry` −). Its `src/native` commit landed as `2e3b89d764`, and the run route as `8f9b47f653`. | – | drop |
| s6/p19c-win | branch | process | 2026-11 | stale | Both commits are patch-equivalent on main | – | drop |
| s6/p20-3 | branch | `src/native` | 2026-11 | stale | `9f695f272b` landed as `140995d66f`; `bea10e871c` is local WIP, and its deletion landed as `1fe17944c0` | – | drop |
| s6/p20-3-rework | branch | `src/native` | 2026-11 | stale | Landed as `140995d66f` and `1fe17944c0` | – | drop |
| s6/p21-wip-s2 | branch | `src/native` | 2026-11 | stale | The WIP `d798413442` (`purposeSeatOf` / `unservedToolAbilitiesOf`) is on main in a reworked form: `src/native/execution-door.mjs:11,629-652` | – | drop |
| D1 | defect | graph | 2026-11 | open (no item records it) | `docs/platform/graph/spec.md` says "Implementation: Spec and contract only… skeleton". In fact `packages/graph/rust/src/analysis.rs` has 422 lines (`ffe52891a8`, 2026-11-19), `packages/git/node-addon/src/graph.rs` binds it, and `src/state/graph-adapter.mjs` exists. | – | real-work S (doc fix) |
| D2 | defect | graph, resource-referee | 2026-11 | open | `components.yaml:1534,1555` say `status: designed`, but plan `261119-0030-resource-referee-graph-write-scope-stack` is `status: done` and the resource-referee spec says the crate implements the evaluator | – | real-work S (model fix) |
| D3 | defect | process / containment-port | – | open | `packages/process/rust/` is in no component's `paths` (only in `source:` at `components.yaml:752,1365`), so a path-based mapping cannot place the crate. Also, the process row's reason (`:755`) cites `doors/process-control-signal.json`, but the file is `.yaml`. | blocks reliable path mapping for tiers 1-9 | real-work S (model fix) |

## Unmapped

- **p-vhjsoaicy5** (Node scripts read `/proc/<pid>/stat`): it cites only `scripts/lib/mailbox-live-confined.mjs:378,395` and `scripts/record-mailbox-hook-fixtures.mjs:392`, and no component owns `scripts/`. The target it names is the process door, so it is probably a process consumer, but I did not map it. Still open at those lines.
- **p-ga5w77rudy** (verify the host `.fgos` ancestor walk, ledger H17): it cites no path. `doors/resolve-invocation-root.yaml:22-23` says `src/util/host-bin-path.mjs` walks up from cwd, but the row may mean the Rust host's walk instead, so I did not map it.
- **Matched a tier-0 crate name but cites only higher-tier paths, so left out of the table:**
  - p-riuh7xxdga: still open at `distribution/rust/src/init.rs:1586`
  - p-265qfonr5w
  - p-mepuhdcxuy: it names "fgos-distribution or fgos-process" as the home, which is ambiguous
  - p-gikx34d7bh: looks done by `59d5c1f951`, but the `grep '^retiredBy'` check still shows several rows whose `retiredBy` starts with prose rather than an owner id (unverified whether that meets its Done-when)
  - p-zsy3fmbcpd
  - p-dgsxugpdgd
  - p-hxpt42sf2w
  - p-3ha3yzzsdl's cousin p-o2wg is placed in the table, so this list ends here.
- **Files tagged tier 0 inside other components** (`src/cli/exit-codes.mjs`, `src/cli/parse-args.mjs`, `src/runner/{operation-capability,rigor,capability-config}.mjs`): no proposed row cites them. They are not among the 9 components, so I did not scan them for plans, branches or defects.
- **Plan 261124-1026-harden-next-round (draft):** its footprint touches only door rows about tier-0 debts (`canonical-json-bytes.yaml`, `run-bounded-child.yaml`), not tier-0 paths. `canonical-json-bytes.yaml` still allows a `canonicalJson` copy in `src/native/door.mjs`, which retires with T9.

## Method notes

- **The origin-month lookup is broken as specified.** `plans/backlog.md` was created by the move `a1022572a8` on 2026-11-21, and no root `backlog.md` ever existed. So `git log -S… -- plans/backlog.md backlog.md` returned 2026-11-21 for every row. The legacy file was `docs/backlog.md`; adding it gave real dates for 22 of 22 rows.
- **`-S` can match the wrong row.** For example, "addclosefrom_np" occurs in both p-hwhk and p-o2wg. Where a row's text gives an origin date ("found 2026-10-24"), I preferred that.
- **The "Migrated rows carry 2026-11-21" premise holds for only about half.** 129 of the 264 migrated proposed rows have 2026-11-21; the rest keep earlier dates (2026-11-19, 11-18, 11-17, 10-24, …).
- **Many rows cite no path at all.** 185 of the 409 proposed rows cite no repo path. In the platform-foundations area, 13 of 49 have none. Matching by path alone misses rows that name only symbols (p-o2wg, p-hwhk, p-yahs, p-taif).
- **The `area: platform-foundations` label is mostly misfiled.** Of its 49 rows, about 14 actually cite tier-0 code (mostly `packages/process`, via symbols or a crate name). The rest are Git, distribution, CI, tests, the host surface, skills and the scan item itself. One row's `area` is a 300-character free-text sentence.
- **The "lowest cited tier wins" rule pulls consumer work into tier 0.** p-rypv, p-bxah, p-2a3m, p-kvqp and p-3c9e cite a tier-0 file only as a reference or example. Suggestion: map by the paths the Done-when changes, not by every path cited.
- **Plan footprints are mostly missing.** 34 of the 45 draft/ready/running plans have no frontmatter `footprint`, so I fell back to grepping plan bodies. Plan `status` is unreliable too: three tier-0 plans are `draft` or `running` with their work already on main.
- **Branch scanning gives false positives.** `git log main..<branch> --name-only` flags branches that were rebased and landed under other hashes. I needed `git cherry` plus subject search on main to clear all 5.
- **The model has its own gaps.** `packages/process/rust/` is unowned by `paths` (D3), and component `status` (D2) and spec "Implementation" lines (D1) lag behind the code. The path→component mapping should be fixed before tiers 1-9.
- **Smaller notes:**
  - zsh does not word-split unquoted variables; wrap grep loops in `bash -c`.
  - My first path regex missed `apps/` and `tools/`.

tier-0 scan: 40 items (26 rows / 4 plans / 2 discussions / 5 branches / 3 defects), 12 already done, 23 real work