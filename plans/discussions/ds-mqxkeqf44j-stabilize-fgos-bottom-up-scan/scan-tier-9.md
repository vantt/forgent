# Tier-9 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3), read from main e8774950a9. Spot-checked by the shaper: D-T9-4 (a retired component's script imported by bin/fgos.mjs and src/state).

## Tier 9 scan: open and half-done work

Everything below was read from `main` at e8774950a9. Items already listed in `scan-tier-0.md` to `scan-tier-6.md` and `scan-ring.md` are left out. Those files exist only on this worktree's HEAD, not on main. I ran no `fgos` command.

Column key:
- **S/H/R/D** is stack / hexagon / ring / domain-scope. Every ring value is inferred. Domain-scope is `core` throughout, and I found no `domain-leak`.
- **Origin** says how the month was found: `c` means the `created` field, `-S` means `git log -S` on `docs/backlog.md` or `plans/backlog.md`.

| id | kind | component | S/H/R/D | origin | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-33ldeduuhm | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (-S) | open | `skill_stamp.rs:69 cut_frontmatter_body`; `apps/fgos/src/wiring/uninstall.rs:220 frontmatter_source` are both still hand-written | – | – | real-work S |
| p-4vd4wcbl5d | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (c) | half-done | f8eade7843; test `launcher.rs:1000 from_a_linked_worktree_outside_the_main_checkout…`. Windows still refuses (`launcher-cmd.txt:62`), but Done-when asks for Windows too | – | – | owner accepts the Windows refusal → close-with-evidence; otherwise S |
| p-68be2ae3 | row | packaging-distribution | 9/infra/launcher/core | 2026-10 (c) | half-done | Only `--fix --only` exists (4259868c5b, `apps/fgos/src/wiring/doctor/mod.rs:123`). No `--dry-run`, per-fix time limit or golden-backup proof found | – | – | real-work M |
| p-7e41b0d3 | row | fgos-gateway | 9/entry/surface/core | 2026-10 (c) | open | The gateway is excluded from the workspace (`Cargo.toml:46`). CI deny runs on the workspace only (`.github/workflows/ci.yml:424`) | – | – | real-work S |
| p-7kxvzimrbp | row | host-surface | 9/entry/surface/core | 2026-11 (-S) | open | `bin/fgos.mjs` has 70 top-level `import`s, so it still loads eagerly (module count unverified) | – | – | real-work M (owner choice) |
| p-7lbid77g4g | row | packaging-distribution | 9/infra/launcher/core | 2026-10 (c) | open (unverified) | `git_gate.rs:249` still refuses with `git-addon-missing`; no clone→init→setup test found | – | – | real-work M |
| p-810b034e | row | host-surface | 9/entry/router/core | 2026-07 (c) | open | No shared input check or caller record found in `bin/fgos.mjs` | – | – | real-work S (decision first) |
| p-ato5756utm | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (-S) | open; cited path is gone | Codex/agy rows are still unguarded: `agent_hooks.rs:712,719,762` use bare `shim_command`, while Claude rows are guarded (`:345`). `src/setup/agent-hooks.mjs` was deleted in 4259868c5b | – | – | real-work S; repoint the row to `agent_hooks.rs` |
| p-hrvbtwxhpi | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (c) | half-done / stale | The rc-line writer went with setup's retirement (12f8a187a; `rc_lines.rs:1-5` says it is read-only). `dead_source_lines` (`rc_lines.rs:163`) has no production caller, so doctor does not report dead lines | – | – | rewrite the row; real-work S |
| p-l23sjiury4 | row | host-surface | 9/entry/surface/core | 2026-11 (c) | open | `src/cli/command-registry.mjs:1830` still says "The label of the chosen option." | – | – | real-work S |
| p-pvs4go2qei | row | packaging-distribution (docs) | 9/infra/launcher/core | 2026-11 (c) | already-done-on-main | f2f1465feb; tests `test/setup/registrations.test.mjs:1179` and `:1186` | – | – | close-with-evidence |
| p-rnruofhvvi | row | host-surface | 9/entry/router/core | 2026-11 (-S) | open | `flag-check.mjs:49` filters retired flags out; `scripts/export-command-selectors.mjs` has no handling for them | – | must land before Work verbs port | real-work S |
| p-t2dhvgxby5 | row | decision-citation-drift (retired) | 9/infra/none/core | 2026-11 (c) | open | `check-decision-citation-drift.mjs:422` calls `ensureAddonForScript` (`git-addon-stage.mjs:187`), which prints no build line first | retired component still has code | – | real-work S |
| p-tnxbnqboeb | row | host-surface (may touch t7) | 9/entry/surface/core | 2026-11 (-S) | open | `--source` exists only on ask/answer/decision (`bin/fgos.mjs:1678,1697,1748`) | – | waits on the Work batch (decision 78) | real-work M |
| p-x2ta6ba5aj | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (text 2026-11-21) | open | `init.rs:2940 GATE_BOUND_MS = 1000.0` on Linux, asserted at `:2955` | – | – | real-work S |
| p-xpc327btjz | row | host-surface | 9/entry/surface/core | 2026-11 (-S) | open | Work arms still decide inside `bin/fgos.mjs` (e.g. pick at `:2677`) | hexagon-violation | – | real-work L |
| p-eya6aj5vkk | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (-S) | open; Node half is stale | Node writer deleted (06800f2c02). `timer.rs` has no `$$` escape and no `$` refusal (grep) | – | – | real-work S; drop the Node half |
| p-g3erqtmmib | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (-S) | open | `fetch.rs:439-444 resolve_latest_tag` still asks `<base>/releases/latest` | – | – | real-work S |
| p-i3ljk3empb | row | packaging-distribution (+ apps/fgctl) | 9/infra/launcher/core | 2026-11 (c) | open | `apps/fgctl/src/main.rs:49` still uses `current_exe`; it only refuses when inside the store (`fgctl_refresh.rs:133-147`) | – | blocks rollback | real-work S |
| p-ls4tuvflrd | row | packaging-distribution (script not modeled) | 9/infra/launcher/core | 2026-11 (c) | open | `scripts/fgos-shell-integration.sh:101,107` still runs `$root/.fgos/installation/bin/fgos` | – | – | real-work S |
| p-vhofak3qik | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (-S) | open (unverified) | `timer.rs` exists; per-host Path use not checked | – | – | real-work S |
| p-xagoeec2i4 | row | packaging-distribution (apps/fgctl) | 9/infra/launcher/core | 2026-11 (-S) | open | `apps/fgctl/src/help.rs:9 EXIT_USAGE = 2` | – | – | decision, then S |
| p-yfpixqfmdq | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (c) | open (unverified) | `git_gate.rs:249` still refuses | – | – | decision, then S |
| p-abazvjazgt | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (-S) | open (unverified) | not checked | – | – | real-work S |
| p-c7e90b52 | row | packaging-distribution | 9/infra/launcher/core | 2026-10 (-S) | open (unverified) | omp/pi extension renderer (`agent_hooks.rs:1219-1268`) not traced | – | – | verify, then S |
| p-zoy4wbg5xx | row | packaging-distribution (apps/fgos init) | 9/infra/launcher/core | 2026-11 (-S) | open (unverified) | `apps/fgos/src/wiring/init.rs:564` checks only that home exists | – | – | decision, then S |
| p-4qbpdv2cfw | row | packaging-distribution | 9/infra/launcher/core | 2026-11 (-S) | open (unverified) | not checked | – | – | real-work S |
| p-5d2e1c9a | row | packaging-distribution (test/rust-host) | 9/infra/launcher/core | 2026-10 (c) | open (unverified) | not checked | – | – | real-work S |
| p-7eb9e65b | row | packaging-distribution | 9/infra/launcher/core | 2026-10 (c) | open | No duplicate-hook doctor row found (grep in `packages/distribution/rust/src`, `apps/fgos/src/wiring/doctor`) | – | – | real-work M |
| p-bssnrehp7e | row | packaging-distribution (external `ak`) | 9/infra/launcher/core | 2026-11 (c) | open (unverified) | The fault is in the outside tool | – | – | merge-into p-7eb9e65b |
| p-i33nf2avje | row | fgos-gateway | 9/entry/surface/core | 2026-11 (c) | open | Waits on ds-64l3h22msc (already reported) | – | – | real-work L |
| p-ond3qatb7k | row | fgos-gateway | 9/entry/surface/core | 2026-11 (c) | open | Spike; no report under `plans/reports/` checked | – | blocks ds-64l3h22msc | real-work M |
| p-ixrbglli5o | row | write-door / documentation (also changes t7 `src/state`) | 9 (t7 owns by rule)/domain/none/core | 2026-11 (c) | half-done | Plan 261127-1003 phases 1-5 done (712f1b9028, 905b73d747, f835f65466); phase 6 measurement is parked (bd6b1451bc) | cross-tier | – | close after plan phase 6 |
| p-26c4a4fd | row | runner `claim-port` (t7 owns) | 7/infra/launcher/core | 2026-07 (c) | already-done-on-main | 268b1722ed; tests `test/cli/fgos-claim.test.mjs:538`, `:563` | stale citation | – | close-with-evidence |
| 261127-1003-h2-step2-core-write-door | plan (running) | write-door / document-identity | 9 (footprint incl. t7)/domain/none/core | 2026-11 | half-done | Phases 1-5 and 7 are marked done; phase 6 is running | cross-tier | p-ixrbglli5o | real-work S |
| 261115-1501-rust-verb-migration-s4 | plan (draft) | packaging-distribution / host-surface | 9/infra/launcher/core | 2026-11 | already-done-on-main | The program plan (`261114-2051…/plan.md:80`) says S4 landed as ec27d2be8 (that commit not opened); 03c9be9203 "S4 landed on main" | wrong status | – | close-with-evidence (status fix) |
| 261113-0124-docos-retrospective-claim-units | plan (draft) | write-door | 9/domain/none/core | 2026-11 | stale | Replaced by 261127-1003 (row p-ixrbglli5o); 825a848136 records the owner leaving it unchanged | – | – | drop |
| 261006-1445-fgctl-dev-activation | plan (draft) | packaging-distribution | 9/infra/launcher/core | 2026-10 | open (unverified; all 6 phases pending) | Last commit is only the status-vocabulary fix (186371db02) | possibly superseded | – | re-check, then drop or re-plan |
| 261124-1026-harden-next-round | plan (draft) | host-surface / packaging / report (its phase 4 is "Layer T9") | 9/entry/–/core | 2026-11 | open | Blocked by 261121-2110 and 261122-2108 | – | – | real-work L |
| ds-2uvyt2sey5-compound-learn-artifact-registry | discussion (open) | learning-docs-registry | 9/domain/none/core | 2026-08 | open; probably stale | 2 of 12 cited paths are missing on main; untouched since 2026-11-21 | – | – | re-check |
| ds-sp7t7toqjx-automated-changelog-compound-learn | discussion (open) | learning-docs-registry | 9/domain/none/core | 2026-08 | open (unverified) | untouched since 2026-11-21 | – | – | re-check |
| ds-gw33h3nzwg-canonical-decision-projection | discussion (open) | learning-docs-registry (`src/report/decision-index.mjs`) | 9/domain/none/core | 2026-08 | open (unverified) | 1 of 6 cited paths missing | – | – | re-check |
| ds-aixmrwypbg-install-setup-external-project-reliability | discussion (open) | packaging-distribution | 9/infra/launcher/core | 2026-08 | stale | 3 of 10 cited paths missing; `fgos setup` retired (12f8a187a) | – | – | drop or rewrite |
| ds-q7gqhcfobu-fgos-plugin-cli-resolution | discussion (open) | claude-plugin (retired) | 9/entry/surface/core | 2026-08 | stale | 4 of 9 cited paths missing | – | – | drop |
| ds-heog63l6a7-rust-verb-s4-revalidate | discussion (paused) | packaging-distribution | 9/infra/launcher/core | 2026-11 | duplicate | 990d36bdca: "S4 already landed on main" | – | – | merge-into 261115-1501 |
| h2-step2-core-write-door/p01 | branch | write-door | 9 | 2026-11 | stale (landed) | `land …/p01` 712f1b9028 | – | – | drop branch |
| h2-step2-core-write-door/p04 | branch | write-door | 9 | 2026-11 | stale (landed) | 95edb146c4, f835f65466 | – | – | drop branch |
| harden/t8-p05-source-doctrine | branch | (skills; touches t9 paths) | – | 2026-11 | stale (landed) | adb9cc2041 has the same subject | – | – | drop branch |
| heads-stable-and-able/p06f | branch | run-supervisor (touches t9) | – | 2026-11 | stale (landed) | `land heads-stable-and-able/p06f` 32e39e0ead | – | – | drop branch |
| work-data-model/p05e | branch | host-surface (command-registry) | 9 | 2026-11 | stale (superseded) | d5a414be62 "route and admit fgos migrate portfolio" | – | – | drop branch |
| D-T9-1 | defect | documentation, doc-checks, write-door | 9/domain | – | open | Model says `designed`. `documentation/spec.md:8` says doc-checks and build steps 1-2 are built; `doc-checks/spec.md:8` says "Partial… built 2026-11-22" | model drift | – | real-work S |
| D-T9-2 | defect | write-door | 9/domain | – | open | `write-door/spec.md:8` says the skill and pointer line do not exist; `core/skills/_shared/write-door.md` and `core/instructions/documentation-door.md` are on main (f835f65466). It also contradicts `documentation/spec.md:8` | spec drift | – | real-work S |
| D-T9-3 | defect | claude-plugin | 9/entry | – | open | Model says retired, but `plugins/fgOS/` (101 files, `.claude-plugin/plugin.json`) is live and unmodeled; `package.json:61` uses it | model gap | – | real-work S |
| D-T9-4 | defect | decision-citation-drift | 9/infra | – | open | Model says retired, but `scripts/check-decision-citation-drift.mjs` is imported by `bin/fgos.mjs:1805` and by t7 `src/state/retrospective-doors.mjs:23` | upward-dependency (t7→t9) | – | real-work S |
| D-T9-5 | defect | fgos-gateway | 9/entry | – | open | Status `live` with `paths: []`; its spec is the retired herdr-web-dashboard spec | model gap | – | real-work S |
| D-T9-6 | defect | packaging-distribution | 9/infra | – | open | `paths` lists only `src/setup/`. `packages/distribution/` appears only under `source`. Not modeled at all: `docs/platform/packaging-distribution/` (26 files), `apps/fgctl/`, `install.sh`, `scripts/install.ps1`, `scripts/fgos-shell-integration.sh` | model gap | – | real-work S |
| D-T9-7 | defect | host-surface | 9/entry | – | open | Paths omit `apps/fgos/` (`cli_projector.rs`, `wiring/doctor`) and `packages/host-runtime/` (earlier scans also mention these) | model gap | – | real-work S |
| D-T9-8 | defect | ui-spec | 9/entry | – | open | Model says retired; `docs/platform/ui-spec/spec.md:5` says `status: active` | spec drift | – | real-work S |
| D-T9-9 | defect | host-invocation-routing | 9/entry | – | open | Model says retired; `spec.md:15` says "R1/R2/R3 implemented preview…" and `command-routes.json` is live | model drift | – | real-work S |
| D-T9-10 | defect | learning-docs-registry | 9/domain | – | open | Its spec is `knowledge-registry.md`, whose line 8 names t7 `src/state/knowledge-registry.mjs`, not `src/report/` | model drift | – | real-work S |
| D-T9-11 | defect | packaging-distribution | 9/infra | – | open | `rc_lines.rs:7` cites `src/setup/shell-rc.mjs`, which is absent on main | stale comment | – | real-work S |
| D-T9-12 | defect | document-identity | 9/domain | – | open | `components.yaml:1150` `owns` names `apps/fgos/src/wiring/doc_locate.rs` and `doctor/documentation.rs`; neither is in its paths | model gap | – | real-work S |
| D-T9-13 | defect | (plan) | 9 | – | open | Plan 261115-1501 is still `draft` although S4 landed | status drift | – | covered by the 261115-1501 row; status fix only |
| D-T9-14 | defect | (plan) | 9 | – | open | Plan 261113-0124 is still `draft` although withdrawn | status drift | – | covered by the 261113-0124 row; drop |

No TODO, FIXME, `todo!` or `unimplemented!` markers exist in tier-9 code. The only match is a JS constant named `TODO` in `apps/fgos-gateway/web/src/lib/status.ts:30`.

### Unmapped, or owned by a lower tier

These rows cite tier-9 paths only as reference, or what they would change sits lower:
- **Tier 7:** p-73d99989 changes `src/runner/worktree.mjs`.
- **Tier 8:** p-5iq6tnsjdl is supervision ordering.
- **Tier 5:** p-bv4xcs2xdl's wording now lives in `packages/execution/rust/src/checks.rs:690,761,792`. Its cited `src/setup/model-pool-checks.mjs` was deleted in 6ea3cc113c.
- **Spans tiers:** p-msgissf743 (temp dirs, lowest tier owns). p-qkrdwo5xj6's cause is `src/runner/worktree.mjs:1390`; `edit.mjs` is only the mutant target.
- **Unplaceable:**
  - p-782e25aa: a data migration of an outside repo.
  - p-ces4w7vbsi: a cargo-target reaping verb with no owner.
  - p-ibbgkehpsx, ds-e6j4mqobei, ds-sk6z2kthec: release-check code is not modeled.
  - p-ltwb2h3k6s: `packages/host-runtime` is not modeled.
  - p-a4763bywbo: doc edits across lower-tier specs.
  - ds-hbzdweblpr: gate-bypass (runner?).
  - Plans 261021-1513 (rule checks in `scripts/` and `.githooks`) and 261118-1117 (external UI, blocked by the project-supervisor plan).

### Model gaps
These are D-T9-1 to D-T9-12 above. The main ones:
- Three of the six retired components (claude-plugin, decision-citation-drift, host-invocation-routing) still have live code or live artifacts.
- fgos-gateway is `live` with no paths.
- packaging-distribution and host-surface miss `apps/fgctl`, `apps/fgos`, `packages/host-runtime`, the install scripts and the packaging docs directory.
- The four documentation subcomponents' statuses lag their specs.

### Method notes
- Many tier-9 rows cite `src/setup/*.mjs` files that were moved to Rust (4259868c5b, 6ea3cc113c, 06800f2c02) or retired with setup (12f8a187a). Every such citation had to be re-traced.
- Ownership is ambiguous for code under `apps/fgos` and `apps/fgctl`, since no component models them. I placed those rows by their crate in `packages/distribution`.
- The "already reported" check matched ids as text in the scan files, so a reported id that is only mentioned in passing could be missed.

### Not reached
- Code checks for p-vhofak3qik, p-abazvjazgt, p-c7e90b52, p-zoy4wbg5xx, p-4qbpdv2cfw, p-5d2e1c9a, p-7lbid77g4g and p-yfpixqfmdq. These are marked unverified.
- Body reads of plans 261017-1313 (program board), 261020-1757 and 261023-1649. They touch tier-9 paths but look owned by lower tiers or be cross-cutting.
- The content of the three learning-docs-registry discussions; I only counted missing paths.
- Opening ec27d2be8 directly.

tier-9 scan: 64 items (34 rows / 5 plans / 6 discussions / 5 branches / 14 defects), 3 already done, 51 real work