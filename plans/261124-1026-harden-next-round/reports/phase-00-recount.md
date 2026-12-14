# Phase 0: recount, triage, one-door map and debt assignment (2026-12-14)

Measured on `74d843425c42e9e361b11d35f8459b65debba8d1` (origin/main, 2026-12-14), worktree
`forgent-worktrees/261124-1026-harden-next-round`. Read-only except this report directory. The per-layer detail
(file tables, routes, door and doctor rows, slices, hard spots) is in the five inventory reports beside this one:

| Layer | Inventory |
|---|---|
| T2–T3 session, T8 supervision | `phase-00-inventory-t2t3-t8.md` |
| T6 Workflow (S6b) | `phase-00-inventory-t6.md` |
| T9 host, surface, packaging, report, low facades | `phase-00-inventory-t9.md` |
| T7 Work, state and intake | `phase-00-inventory-t7-work-state.md` |
| T7 Work, runner and merge verbs | `phase-00-inventory-t7-runner.md` |

Where an inventory leaves a question open, §6 below decides it; where they differ, §6 wins.

**One-file test door.** `node --test <file>` no longer runs alone (the suite needs the staged addon and host binary
that `scripts/run-tests.mjs` prepares). Every phase uses:

```bash
# run-one <file>...   (from the worktree root)
node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" test/a.test.mjs test/b.test.mjs
```

Checked 2026-12-14: `test/architecture.test.mjs` 86/86 pass (46 s), `test/cli/verb-exit.test.mjs` 2/2.

## 0. Step 0 (door-row owners) and the gates

- Step 0 has landed. All twelve rows name one owner. Two were re-owned later by `261122-2108` (done):
  `footprint-write-scope-overlap-rule` now reads `S7: ...` and `agent-hook-table` reads `261124-1026-harden-next-round#T9: ...`.
- Acceptance 10: both greps print nothing; `test/architecture.test.mjs` passes (run-one, above). It holds.
- `blockedBy` plans: `261121-2110` done, `261122-2108` done. The gate for steps 1–7 holds.
- `261125-2137-domain-agnostic-item-component` (D19 gate of T7): done.
- New gate (owner, 2026-12-14): `261030-1029-harden-gate-door-two-levels` is being implemented on branch
  `plan/gate-door-two-levels` (worktree created at `74d843425c`, no commits yet at this count). T6 and T7 phases that touch
  its files are `parked` with `lifts: 261030-1029-harden-gate-door-two-levels` (plan.md, phase table).

## 1. Recount (D9)

| Measure | `base` (c9f44c8, 2026-11-24) | 2026-12-14 (`74d843425c`) |
|---|---|---|
| `git ls-files 'src/*.mjs' 'bin/*.mjs'` | 322 files | 249 files, 62,071 lines |
| `"legacy-cli"` routes | 56 | 55 (33 native) |
| door rows with `retiredBy` naming S6b/S7 | 25 | 22 (1 S6b, 21 S7) |
| doctor rows `bridge:S6b|S7` | – | 13 rows (6 S6b, 7 S7); `grep -c` counts 14 lines |
| Node test files importing `src/` or `bin/` | – | 393 of 505 `*.test.mjs` (128k lines in all test files) |
| Rust→Node bridges | 1 named | 4: `doctor/bridge.rs`→`doctor-bridge.mjs`; `run.rs`→`admission-peer.mjs`; `run-supervisor/head_request.rs` `exec_payload`→`session-host/head-request.mjs` (+ its rotation executor `head-start.mjs`); `supervision.rs` spawns legacy `session start|stop|rotate` and `workflow records` |

Node files by area (lines), owning phase and verdict (detail: the inventories):

| Area | Files | Lines | Component (stack) | Verdict | Phases |
|---|---|---|---|---|---|
| `src/state` | 35 | 10,923 | work-item (T8), domain-registry-loader (T7) | delete (decision 78, §6 D-R2); knowledge registry ported (5j, 5k); decision-question ported (5l) | 5c–5n |
| `src/runner` (top) | 33 | 10,400 | runner (T8) | delete; `main-checkout-reset` ported (1d); beacon ported (Rust op 1c, Node writer deleted 5o) | 1c, 1d, 5d–5f, 5l, 5n, 5o |
| `src/workflow` | 33 | 7,658 | workflow (T6) | port to new crate `packages/workflow/rust`; kernel trio stays as T7 twin debt | 3a–3k, 5n |
| `src/runner/dispatch` | 15 | 4,987 | dispatch-transport, agent-confinement (T5) | delete (Rust twins exist) | 3b, 4g |
| `bin` | 2 | 3,771 | host-surface (T9) | delete (`fgos-runner` 5d; `fgos.mjs` 5p) | 5d, 5p |
| `src/cli` | 5 | 3,632 | host-surface | manifest becomes JSON data (4a); rest deleted | 4a, 5o |
| `src/session-host` | 9 | 3,452 | session-host (T3) | port to `run-supervisor`/`session-host` crates + wiring | 1e–1g, 4e |
| `src/setup` | 15 | 3,351 | packaging-distribution (T9) | doctor bodies ported (3d, 3g, 5i); tooling to scripts (4e); dead deleted (4d); bridge deleted (5p) | 3d, 3g, 4d, 4e, 5i, 5p |
| `src/verbs` | 14 | 2,468 | host-surface | delete | 5d–5i, 5m |
| `src/intake` | 6 | 2,070 | work-item | delete (gate files excepted) | 5g |
| `src/report` | 10 | 2,066 | learning-docs-registry (T9) | `plan-lint` ported (4c); dead routes deleted (4b); knowledge readers ported (5k) | 4b, 4c, 5k |
| `src/holder-lock` | 10 | 1,781 | holder-lock (T1) | facade: delete with last caller | 5o |
| `src/native` | 12 | 1,720 | process (T0) | the Node→Rust door: delete last | 5o, 5p |
| `src/git` | 14 | 986 | git (T2) | delete guard ported (1b); facades deleted | 1b, 5p |
| event-store, observe, config, convention, identity, util | 24 | 1,800 | T0–T3 | facades: delete with last caller | 4d, 5o |
| `src/session-rotation` | 2 | 352 | session-rotation (T2) | port (writer side) into `session-host` rotation | 1g |
| `src/terminal-control` | 2 | 286 | terminal-control (T2) | dead facade: delete | 4g |
| seat-binding, evolve, portfolio | 3 | 412 | T5, T7, T8 | seat client with last caller (5n); iron-law = gate plan; portfolio inlined (2) | 2, 5n |

Unreached from any entry today (dead): 13 files, 1,358 lines (`fanout-batch.mjs` is reached only by a skill's
`node src/runner/fanout-batch.mjs` line; `admission-peer.mjs` only by Rust; the rest are dead and go in the phase of
their area).

**H5 (N6).** `test/cli/fgos-workflow.test.mjs` 9/9 pass; `test/setup/instruction-projections.test.mjs` 25/25 pass
(run-one, 2026-12-14). Both HARDEN reds are gone; H5 is closed.

**N4 / C5.** T8 is the `supervision` component (`components.yaml` `stack: T8-delivery`). Its Node is one file,
`src/portfolio/plan-sections.mjs` (82 lines, only importer `scripts/plan-contract-check.mjs`); `packages/portfolio/*.mjs`
no longer exists. C5 is already fixed: `layers.yaml:46-49` names `T8-delivery` "Work delivery lifecycle" and
`T7-domain` "Skill and Domain" (since `1e7860f76e`). Backlog `p-rypvkc3kai` (herdr shim) is done (`423e133532`).
Tier labels changed since the discussion: `work-item` and `runner` are `T8-delivery` in the model. This plan keeps
its phase labels T2–T3/T6/T7/T8/T9 as names (they are the anchors door rows cite), not as model tiers.

## 2. Triage (D13)

Council weight is now a **decision-record weight**: the owner's 2026-12-14 instruction replaces the council and owner
ask by an agent decision record (plan.md "Revision 2026-12-14"). Full = the layer's first phase writes the target shape
(authority, contracts, one door, Rust/Node boundary, delete list) into the spec and model before code; light = the
phase states the shape in its commit and spec fact; skip = a facade or dead code, deleted with its last caller (D1).

| Component | Weight | Reason (N7 signs) |
|---|---|---|
| session-host | full | a hidden Rust→Node bridge (`head_request.rs` `exec_payload`); 4 per-file exceptions; Rust twin of the head client |
| session-rotation | full | Rust has the reader, Node the writer of the same lineage files; path spelled in 5 Rust places (one door missing) |
| git (delete guard) | full | the verdict has no Rust owner; `git.owns` does not name it |
| holder-lock (beacon) | light | Rust reader exists (`status.rs` `parse_beacon`); move the writer beside it |
| terminal-control | skip | dead facade (no production caller) |
| supervision | light | 82 lines, one script caller |
| workflow | full | no crate; spec N14 says "stays Node"; 4 bridges; consent shared with the gate plan |
| execution-core, dispatch-transport, agent-confinement, seat-binding | skip | Rust twins own every job; Node left is dead or a facade |
| host-surface | full | the verb manifest's source of truth is Node; 55 legacy routes |
| host-runtime | light | owns the route/manifest contracts already |
| packaging-distribution | full | payload `legacyNode` is also the content root; `requires.node`; addon in the manifest |
| learning-docs-registry | full | knowledge registry has no Rust owner; it rides the Work stream |
| work-item (old Work store), runner | full | decision 78; three other plans claim parts of the deletion |
| domain-registry-loader | light | Rust `work-item` already reads `compiled.json` |
| questions | light | decision-question free-text check moves into the crate |
| process, config, convention, identity, observe, event-store, util, holder-lock facades | skip | facades over Rust; die with the last caller |

## 3. One-door map (D15)

Method: every door row of `packages/component-authority/model/doors/` (85 rows) read for its job, `allowed` and
`debt` paths; Node entries (`src/`, `bin/`) are the extra doors. 47 rows carry a Node entry or a `retiredBy`. For each,
the kept door is the Rust entry already in the row (lowest layer that needs it); the Node entries go in the phase
below. Jobs the model lacks, sent to the model's owner (component-authority) through the phase that meets them:
"main-checkout mass-delete verdict" (git, 1a/1b), "workflow definition validation" (twin row, 3a), "lineage folder of a
head" (session-host, 1g).

| Door row (job) | Kept door | Node door(s) removed | Phase |
|---|---|---|---|
| delete-guard-keyword-list | `agent_hooks.rs` prefilter data | Node test matcher | 1b |
| main-checkout-activity-beacon | `holder-lock/rust/src/beacon.rs` (new, split of `status.rs`) | `src/runner/main-checkout-activity.mjs` | 1c (Rust op), 5o (hook switch, Node deleted) |
| execution-s-node-seam | Rust execution ops | session-host head-* (1f/1g); dispatch facades (3b); workflow files (3i, 3k); runner/verbs (5d–5i); setup (3d) | 1f, 1g, 3b, 3d, 3i, 3k, 5d–5n |
| case-admission-crosses-…-peer-protocol | in-process port | `admission-peer.mjs`, `serveAdmissionPeer`, `peer.rs` | 3i (row deleted) |
| node-callers-reach-execution-only-through-its-seam… / the-node-bind-facade-has-only-its-named-callers | seat-binding crate | setup checks (3d); `loop.mjs`, `definition.mjs` (5d, 5n) | 3d, 5d, 5n |
| choose-an-executor-…-seat-binding-crate-ask-bind | seat-binding crate | `src/setup/seat-binding-checks.mjs` | 3d |
| list-run-directories | `case_paths` | `execution-door.mjs` exports | 3k |
| derive-executor-facts, global-fgos-directory | execution engine | `provider-*`, `llm-accounts` | 4g; `config/facade.mjs` 5o |
| footprint-write-scope-overlap-rule | `packages/write-scope` | propose files (3f); state/intake (5g, 5i, 5m) | 3f, 5g, 5i, 5m |
| process-control-signal, process-facts-proc | `packages/process` | mailbox script debt (4g); `holder-lock/index.mjs`, probe (5o) | 4g, 5o |
| agent-hook-table | `agent_hooks.rs` | mailbox script entries | 4g |
| read-and-clear-a-hot-mutex-record | `hot_record.rs` | `src/state/hot-lock.mjs` | 5m |
| admit-store-access, resolve-invocation-root, installation-shim-location, agent-definition-tier-directories, read-runner-capabilities-only-through-… | git/execution crates | `runner/{worktree,paths,agent-definitions,capability-config}.mjs`, `native/host-bin-path.mjs`, `bin/fgos.mjs` | 5n, 5p |
| parse-cli-arguments, record-a-malformed-call, start-a-detached-event-store-child, read-the-event-store-config-section, read-a-yaml-frontmatter-block, write-a-yaml-frontmatter-fence, take-a-holder-lock-from-node, writer-and-session-id-environment, canonical-json-bytes, event-store-maintain-policy, join-fgos-onto-project-root | the Rust crate in each row | the `src/` facade in each row | 5o |
| verb-manifest-projection, decide-the-lane-of-an-invocation, render-cli-help-from-the-manifest | `command-{manifest,routes}.json` read by `routing.rs`/`help.rs` | `command-registry.mjs` projection; the legacy lane | 4a, 5q |
| doctor-readiness-registry, node-rows-bridge | `doctor.rs` + registry JSON | `registrations.mjs`, `checks.mjs`, `doctor-bridge.mjs`, `bridge.rs` | 4d, 5p |
| no-node-from-native-packaging, kernel-lock-primitive | distribution manifest without Node; holder-lock | `legacy_exec.rs` lane, `node-addon` crate, `requires.node` | 5q |
| skill-generated-stamp, run-bounded-child | (owned by `p-6ectcp6jyg`, `p-tvwy24txpj`) | – | outside this plan |

Each layer's close phase refreshes this table for its rows (1h, 2, 3k, 4h, 5r).

## 4. The 22 S6b/S7 door rows (D21) and the 13 bridged doctor rows

Verdict **retire** = the job ends, the row is deleted; **keep** = a lasting door: Node entries removed and `retiredBy`
rewritten with no step name (acceptance 6).

| Row | Severity | Phase | Verdict |
|---|---|---|---|
| case-admission-crosses-the-process-boundary-only-through-the-peer-protocol (S6b) | low | 3i | retire |
| decide-the-lane-of-an-invocation | low | 4a (generator entry), 5q (lane gone) | retire at 5q (corrects the program-close "lasting" claim: it lasts only while a legacy lane exists) |
| node-rows-bridge | low | 5p | retire |
| render-cli-help-from-the-manifest | low | 4a | keep (confirmed lasting) |
| classify-a-failed-event-store-child | low | 4f | keep (confirmed; already Rust-only) |
| capability-rows-hold-jobs-and-tool-abilities | low | 5n | keep (lasting ban; the coding-rows stopgap is `p-nnbfsrxcss`) |
| release-source-payload-selection, shell-rc-fgos-lines, locate-and-read-a-project-config-file | low | 4f | keep (already Rust-only) |
| global-fgos-path-cache | low | 4d | keep |
| writer-and-session-id-environment | low | 4a, 5o | keep |
| footprint-write-scope-overlap-rule | high | 3f, 5i, 5m | keep (final rewrite 5m) |
| list-run-directories | high | 3a, 3k | keep |
| admit-store-access, agent-definition-tier-directories | low | 5n | keep |
| doctor-readiness-registry | medium | 5p | keep |
| parse-cli-arguments, record-a-malformed-call, start-a-detached-event-store-child, read-the-event-store-config-section, read-a-yaml-frontmatter-block, write-a-yaml-frontmatter-fence | low | 5o | keep |

Totals: 3 retire, 19 keep (the program close named four "keep"; three are confirmed, one corrected). Rows owned by
`261124-1026-harden-next-round#T9` that cannot close in T9 because they need the payload gone move to T7 (4f rewrites
their `retiredBy`): `no-node-from-native-packaging` (5q), `node-rows-bridge` (5p), the Node entries of
`process-control-signal` and `process-facts-proc` (5o).

Doctor rows on the bridge:

| Row | Owner today | Phase | End |
|---|---|---|---|
| runner-patterns-config, workflow-capabilities-configured, seat-binding-dry-bind, blind-steps-use-proven-pools | bridge:S6b | 3d | Rust rows (`rust:execution`, `rust:workflow`) |
| workflow-case-binding-sentinel, workflow-case-bindings | bridge:S6b | 3g | Rust; bindings becomes `pointer: true` (warns, ≤ 250 ms, names `fgos workflow status <case>`; hand-off of `261106-1216` phase 09) |
| work-classification-vocabulary, work-step-vocabulary, work-recorded-conflicts | bridge:S7 | 5i | deleted with the Work view (hand-off: rows and pointer go if Work is deleted) |
| root-drift, delivered-not-on-trunk | bridge:S7 | 5f | deleted with `sync-root` and Work Land |
| worker-slots-ceiling-usable | bridge:S7 | 5i | ported (`rust:supervision`, reuses `required_capacity`) |
| domain-registry-compiled | bridge:S7 | 5n | deleted (a rule about the repo's own files belongs in `npm test`, owned by `test/scripts/build-domain-registry.test.mjs`) |

## 5. HARDEN carry-over (acceptance 9)

| Item | State on `74d843425c` | Closed by |
|---|---|---|
| H1 Workflow in Node, no crate, rows on the bridge | open | T6 (3a–3k) |
| H2 T9: 211-module entry, Node +2,136, PATH walkers | dies with Node | 5p, 4d |
| H2 doctor 15 s vs 12 s | open | re-measured at 4h and 5r |
| H2 H9b echo fixture; Node `version` arm; did-you-mean copy (`p-xtawpgzvjy`); row catalog twice (`p-pvs4go2qei`); H9d RouterPolicy | already fixed (inventory T9 §5) | this report |
| H2 H9c tautological admission gate (`p-ltwb2h3k6s`) | declined here: Rust-only, owner deferred 2026-11-18 | this report |
| H2 first-run text in three places | declined: intended copies pinned by a test (`apps/fgos/src/main.rs:95-111`) | this report |
| H2 H11 canonical-JSON producer twin | declined: repo tooling stays a script (`scripts/lib/release-artifact.mjs:23`) | this report, row `canonical-json-bytes` (4f) |
| H3 14 MUST fails | UX-01, RS-03 declined; CMD-08, DOC-02, INS-04 closed; the feature ideas stay in the owner-ideas list (RUL104) | this report |
| H3 `is_store_entry_name` | open | 4f |
| H3 `setup` pieces of D2 | already fixed | this report |
| H3 `doctor-bridge.mjs` with the last bridged row | open | 5p |
| H4 WORK ledger rows | die with Work (decision 78 = delete) | 5m |
| H5 two reds | closed (both pass, §1) | this report |
| H6 session-host/rotation never through a council | decision record | 1a |
| H7 S1 hook verdicts | delete guard 1b, decision-question 5l, `runner/hook.mjs` 5l | 1b, 5l |
| C5 stale T8 tier name | already fixed (§1) | this report |

## 6. Decisions taken from evidence (owner instruction 2026-12-14: decide inside the approved goal)

| Id | Decision | Evidence | Recorded where |
|---|---|---|---|
| D-R1 | Layer phases carry concrete implementation phases in this plan; no sub-plans; council and owner ask become an agent decision record in each layer's first phase | plan.md "Revision 2026-12-14" | plan.md |
| D-R2 | Decision 78: **delete Work** (the old store, its status machine and its verbs); port none of it. Port only the non-Work jobs that live in its files: knowledge registry (5k), decision-question check (5l), `worker-slots-ceiling-usable` (5i), `main-checkout-reset` (1d) | `docs/platform/work-state/spec.md:110,1310` already says "deleted, not ported" (owner-approved plan `261125-2137`); the frame's parts have native owners (inventory T7 state §0) | 5a writes it into `docs/platform/work-state/spec.md` decision history (id from `fgos identity mint d-adr`) |
| D-R3 | Deletion overlap with set B `261205-1429` (phases 8–9), set C `261205-2218` (phase 7) and the gate plan: no ownership moves. Whichever plan reaches a frozen file first deletes it; a phase here that finds a file already gone shrinks, and a plan that finds it gone after this one lands does the same | the files are frozen Work code; transferring a `ready` phase of another plan is the secretary's, not this plan's (red team 2026-12-14) | 5a (work-state spec) |
| D-R4 | Program Q1: supersede the "no native Rust hook" clause of HARDEN decision 76(b); keep its prefilter clause. The delete guard (1b) and decision-question (5l) hooks run natively | 76(b) was a cost fix, not a rule that verdicts stay in Node; the zero-Node goal (owner-approved) removes the Node option; ~110 ms saved on ~30% of agent Bash calls (inventory T2–T3 (a)) | 1a, `docs/platform/packaging-distribution/spec.md` decision history; closes program Q1 of hand-off `p-kmjpeyui2e`; reported to the owner, not asked, because the owner-approved zero-Node outcome leaves no Node to keep a hook in |
| D-R5 | Workflow spec N14 ("Workflow stays Node") is superseded: its own trigger ("when the Execution Core door moves to Rust") fired with S6a | `docs/platform/workflow/spec.md:625,655` | 3a |
| D-R6 | Workflow ports to a new crate `packages/workflow/rust` (`fgos-workflow`) as a path of the existing `workflow` component (no new component) | `components.yaml` workflow row; T5 must not import T6 (`execution/rust/src/admission/mod.rs:1-3`) | 3a |
| D-R7 | The verb manifest's source becomes the two checked-in JSON files owned by `host-runtime`; the generator's invariants become Rust tests | Rust already embeds both files (`routing.rs:22`, `help.rs:17`) | 4a |
| D-R8 | Delete guard verdict owner: `git` (adds "main-checkout mass-delete verdict" to `git.owns`) | `driver::main_checkout_root` is the twin of the Node `checkoutOf` | 1a, 1b |
| D-R9 | Frozen mailbox measurement harnesses (behaviour/live modules, `record-mailbox-hook-fixtures.mjs`, `mailbox-live-confined.mjs`) are deleted; their recorded measurements stay in history | measurements recorded; `mailbox-live-confined` is a slow trunk-red file; they hold ~4k lines of dead dispatch twins alive | 4g |
| D-R10 | Scripts that need YAML after the addon goes read it through an existing host verb with `--json` where one serves; otherwise through one dev-dependency parser in `scripts/lib/yaml.mjs`, the repo-tooling YAML door (door row `yaml-parser-loads` amended) | `package.json` has no dependencies today; repo tooling is not shipped | 5o |
| D-R11 | Human merge consent and the Iron Law (owner decision 55) survive the deletion of `approve`/`sync-root`; **where** they live is owner question Q-D (a trust boundary), not an agent decision | `fgos land` has no consent check today (inventory T7 runner §0.4); the gate plan keeps consent at `approve` | 5f (parked on Q-D) |
| D-R12 | Gateway and herdr dashboard: endpoints whose job a native verb does are rebound (`list/show/ready/graph/triage/rollup` → `backlog show|query`; MCP `ask_work`/`answer_work` deleted, never rebound; REST `answer` moves to `questions` after 5h); runner endpoints (`take/return/approve/reject`, `runner/tick`) are deleted | `apps/fgos-gateway/src/{mcp,gateway}.rs`, `herdr-fgos-common/rust/src/fgos.rs:417-443` | 5b |
| D-R13 | Plan contract check stays a repo script (inline `plan-sections`) | `plan-contract.md:10`: other projects do not ship it | 2 |
| D-R14 | `npm run setup:hooks` sets `core.hooksPath` with a census-declared `git config` in the script; no new doctor fix | no host verb exposes `ensure_hooks` | 4e |
| D-R15 | `fgos workflow operations` is deleted (no caller); `discover`/`plan` bound-item branches go with those verbs (5g) | `rg "fgos workflow operations" core domains` empty | 3j |
| D-R16 | `decision-index` regenerates from committed decision-history rows only; `context-render` follows the coding-skill answer (Q-B) | inventory T9 §2 | 5k |

## 7. Owner questions (genuine; batched, five-part form)

Only these depend on owner intent. Q-A, Q-B and Q-F have a default the plan follows if no answer comes before the phase starts; Q-C, Q-D and Q-E hold their phase until answered.

**Answers (2026-12-14).** Q-D: (a), `fgos land` calls the human gate's `require` (question store `q-wvjqtaxbze`). Q-E: (a), schema version 2, release notes tell users to upgrade fgctl first (`q-robkowdwg2`). Q-A (a), Q-B (a), Q-C (b) and Q-F (a) take their defaults; the owner did not object (2026-12-14 21:46). No owner question holds a phase any more; 5f and 5q still wait on the gate door plan.

**Q-A. Other projects with open items in the old Work store (mission #1).**
- What is happening: phases 5d–5m delete the Work verbs (`add`, `take`, `return`, `approve`, `list`, …). Projects outside
  this repo that still keep items in the old store lose those verbs; their events stay readable (`fgos events export`).
- Cause: decision 78 = delete (D-R2); the one-time import done here (`261125-2137` phase 13) was a script for this repo.
- Options: **(a) announce in `changelog.d/` only** — 0 sessions; a project with open Work items re-creates them with
  `fgos backlog add` by hand. (b) extend the existing `fgos migrate` door with a `work-items` kind that imports open items
  as `parked` backlog rows — about 1 session, one more Rust path to keep.
- Recommendation: (a). Not measured: other projects' stores are not reachable from this machine; (b) is a feature (RUL104), worth it only if the owner knows of open items.
- Scope: phases 5g–5m only. Default: (a) if no answer when 5g starts.

**Q-B. Coding-domain skills that drive the old Work lifecycle.**
- What is happening: `fgos-routing`, `fgos-clarifying`, `fgos-fanout` and `fgos-coding-{driving,discovering,exploring,planning,validating,implement,knowledge,shaping}`
  hold ~150 command lines calling Work verbs that phase 5 deletes.
- Cause: those skills predate the item record; the lead/plan/backlog path replaced them for this repo.
- Options: **(a) rewrite each command line onto the native door that does the job** (`backlog`, `questions`, `workflow`,
  `land`); retire only `fgos-coding-driving` (its whole job is the Work stage loop) — about 1.5 sessions. (b) retire all
  Work-lifecycle coding skills — about 0.5 session, other projects lose them. (c) keep them unchanged — not possible
  once the verbs are deleted.
- Recommendation: (a), because other projects use the coding skills (mission #1) and the rewrite is text.
- Scope: phase 5a (and `context-render`, 5k). Default: (a).

**Q-C. Where porting state lives once `src/state` goes (revised after the red team: L3).**
- What is happening: `forgent/state/porting-store` (a `package.json` export) writes porting transitions to an
  event-store stream. The `distill` skill and the outside project forgent-workshop use it
  (`docs/platform/distillery/spec.md:160`). `src/state` is being deleted.
- Cause: zero Node payload; the export points into `src/`.
- Options:
  - **(b) the events stay the truth (L3); `distill.mjs` reads and appends them through the host's event door**, with a
    smoke test. About 1 session, no format change.
  - (a) the skill's `porting-log.md` becomes the only truth. 0.5 session, but truth moves from JSONL to markdown
    against L3, and earlier event-only history is orphaned.
  - (c) a native porting verb. A new feature.
- Recommendation: (b).
- Scope: phase 5c (parked until answered). Default: (b).

**Q-D. Where human merge consent lives once `fgos approve` is deleted (trust boundary).**
- What is happening: phase 5f deletes `approve`, `sync-root` and `merge`, which `fgos land` supersedes. The gate plan
  keeps merge consent and the Iron Law at `approve` (owner decision 55).
- Cause: deleting the verb deletes the place consent is asked, and `fgos land` checks none today.
- Options:
  - **(a) `fgos land` calls the human gate's `require` for a guarded change.** About 1 session. Unattended lands of
    guarded changes then wait for a grant or a policy grant.
  - (b) keep a thin native `approve` that only calls `require` and records the grant land reads. About 1 session, one
    more verb.
  - (c) consent ends with `approve`. 0 sessions, but owner decision 55 is dropped.
- Recommendation: (a). There is one door at the moment of merge, and the gate's policy grants keep routine lands
  unattended.
- Scope: phase 5f (parked). Default: none; 5f waits.

**Q-E. The release manifest without Node (frozen contract).**
- What is happening: phase 5q drops `requires.node`, the native addon and the `legacyNode` entry. Schema V1 is frozen
  (`docs/platform/packaging-distribution/contracts/release-manifest.md:8,35`), and every installed fgctl refuses
  another version (`packages/distribution/rust/src/manifest.rs:165-166`).
- Cause: zero Node; the manifest names Node parts.
- Options:
  - **(a) schema version 2: one content payload entry, digest-verified, under an exactly-one-payload rule; the new
    fgctl reads V1 and V2.** About 1.5 sessions. An older fgctl cannot manage a V2 install.
  - (b) keep V1 and add an optional content entry, leaving `legacyNode` empty. About 1 session, but the frozen file
    keeps dead fields.
- Recommendation: (a), with the older-fgctl direction tested and release notes telling users to upgrade fgctl first.
- Scope: phase 5q (parked). Default: none; 5q waits.

**Q-F. Carry-over items phase 0 declines.**
- What is happening: §5 declines, from evidence:
  - H9c (Rust-only; the owner deferred it on 2026-11-18);
  - the first-run text in three places (the copies are pinned by a test);
  - H11 (repo tooling stays a script);
  - the H3 MUST fails UX-01 and RS-03.
- Cause: the discussion asks that a carry-over be either closed or declined by the owner.
- Options:
  - **(a) the declines stand.**
  - (b) name the ones to reopen; each becomes a phase or a backlog row.
- Recommendation: (a).
- Scope: program close (5r). Default: (a).
