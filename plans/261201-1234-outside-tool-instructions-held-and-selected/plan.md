---
contract: plan-v1
title: "Outside-tool instructions held and selected: text other tools write into AGENTS.md, CLAUDE.md and .claude/rules is held unchanged by the context engine, labelled once per digest, and loaded per persona and context by the start-context composer"
description: "Settled discussion ds-2la64d7syu (D1-D11): any text in a file an agent CLI reads whole that fgOS did not render is outside text; it is cut at the tool's own boundaries, held byte-exact with tool, version and digest, labelled by an agent (job, kind, tool dependency, when:), selected at start like an fgOS rule (inline, as a skill line, or not at all), shown per persona and tool in the start table, and re-captured when an installer writes it back."
status: running
priority: P1
blockedBy: [261201-1155-no-new-node-files-guard, 261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts]
base: 8320dd828a36c0f1fc68455e4650127ff112df44
source:
  - plans/discussions/ds-2la64d7syu-outside-tool-instructions-held-and-loaded-by-context/DISCUSSION.md
  - p-pwk2jfpvqv
created: 2026-12-01
footprint:
  - plans/261201-1234-outside-tool-instructions-held-and-selected/**
  - docs/platform/agent-context-engine/spec.md
  - docs/platform/agent-start-context/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/coexistence/spec.md
  - packages/agent-context-engine/contracts/**
  - packages/agent-context-engine/rust/**
  - packages/agent-start-context/contracts/**
  - packages/agent-start-context/rust/**
  - packages/agent-start-context/goldens/**
  - packages/distribution/contracts/instruction-readers.v1.json
  - packages/distribution/contracts/outside-tools.v1.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/distribution/rust/src/outside_text.rs
  - packages/distribution/rust/src/lib.rs
  - packages/distribution/rust/tests/outside_text.rs
  - packages/distribution/rust/tests/goldens/doctor-base-release.json
  - packages/component-authority/model/contracts.yaml
  - packages/git/contracts/mutation-census.v1.json
  - apps/fgos/src/main.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/outside_text.rs
  - apps/fgos/src/wiring/outside_text/**
  - apps/fgos/src/wiring/init.rs
  - apps/fgos/src/wiring/doctor/packaging.rs
  - apps/fgos/src/wiring/context_engine.rs
  - apps/fgos/src/wiring/context_engine/**
  - apps/fgos/src/wiring/start_context.rs
  - apps/fgos/src/wiring/session_rotation_hook.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/outside_text.rs
  - apps/fgos/tests/outside_relabel.rs
  - apps/fgos/tests/context_engine.rs
  - apps/fgos/tests/start_context.rs
  - src/setup/instruction-projections.mjs
  - test/setup/instruction-projections.test.mjs
  - AGENTS.md
  - CLAUDE.md
  - .fgos/instructions/outside/**
  - .fgos/instructions/effective/**
  - changelog.d/261201-1234-outside-tool-instructions-held-and-selected.md
  - apps/fgos/src/wiring/authority_model_dir.rs
  - apps/fgos/tests/authority_check.rs
  - docs/platform/architecture-map.md
  - docs/platform/system-overview/spec.md
lead: head:lead-forgent-261201-1234-outsid-9ad31
host: fg-server2-jdp2bv
---

# Outside-tool instructions held and selected

Planned from the settled discussion `ds-2la64d7syu` (owner, 2026-12-01; `q-ih7l4xeldo` answered A). The owner's first
goal: every agent loads the right outside-tool text for its persona and context, as little of it as possible, and the
same text at most once per session. Everything below serves that.

**What exists and what is missing (prior art).**

- ACE (`packages/agent-context-engine`) compiles fgOS's own rule units from three roots into
  `.fgos/instructions/effective/rules.json`. ASC (`packages/agent-start-context`) selects from that set for every start
  (`compose`, `selects` in `rust/src/compose.rs`). Both specs exclude outside text by the decision "fgOS-owned text
  only" (owner 2026-11-22 17:15). D1 of this discussion reverses that decision; phase 1 records the reversal in both
  specs' decision history.
- The fgOS block of `AGENTS.md` is written by `src/setup/instruction-projections.mjs` (called from
  `renderSkillSurfaces`, `npm run build:skills`). Its splice knows only fgOS's own markers and leaves every other byte
  of the file alone. That is why outside blocks are loaded whole today.
- `packages/distribution/rust/src/coexistence.rs` `detect_harnesses` already reads `AGENTS.md` for other harnesses'
  markers. It answers which harness is present, not which text to hold, so it stays as it is. The new scan reuses its
  read-as-data rule: an unreadable file is recorded, never raised.
- `core/skills/instruction-audit/scripts/instruction-audit.mjs` finds duplicate instruction blocks for a person to
  read. The duplicate rule here is in the composer (criterion A5), not in that script.
- ACE's nearest-rule search (spec §6.1) and its `conflicts_with` edges are the existing way to find a clash with an
  fgOS rule. Labelling reuses them, and nothing new is built for that.
- No `fgos setup` verb exists. "Setup" in D8 is the existing setup step that writes instruction files: `fgos init`,
  re-run on an installed project (ASC decision of 2026-11-25), and `npm run build:skills` in this repository. The
  doctor carries only a read-only pointer row, per the install/setup/doctor gate.
- Since plan `261201-1155-no-new-node-files-guard` landed, a new `src/**/*.mjs` file turns `npm test` red (new code
  is Rust). This plan adds no `.mjs` file: the setup relabel step, first drafted as `src/setup/outside-labels.mjs`,
  is a Rust module of the host's outside-text route (phase 6), reached by both setup steps through `capture`. The only
  Node file it edits is the existing `src/setup/instruction-projections.mjs` (phase 4). Re-checked against main
  `f357f76938` on 2026-12-10, after both blocking plans were done: every other path and symbol this plan names still
  exists.

**Assumptions pinned (inside the settled frame, each reversible by changing one rule):**

1. *The project's own text is not outside text.* D2 detects text that fgOS did not render. Unmarked text in
   `AGENTS.md` and `CLAUDE.md` (this repository's hand-written head, the `@AGENTS.md` import) is the project's own,
   not a tool's, so it stays in place. Outside text is (a) a marker-delimited block whose markers are not fgOS's
   (generic grammar plus adapter data), and (b) a whole file in a read-whole folder (`.claude/rules/`) that fgOS did
   not render. Changes to the unmarked text are reported by the check (criterion A6) and never moved. A3's "block
   inserted by hand" is a marker block. Reversal trigger: the owner wants unmarked sections captured too, which adds
   a heading cut (D3's fallback) behind a baseline.
2. *A standing outside unit is placed the way a standing fgOS rule is.* ASC places a rule with no `when:` only through
   the setup projection, the fgOS managed block of `AGENTS.md`. An outside unit labelled always-on with an empty
   `when:` and no tool dependency is rendered there by fgOS, attributed to its tool. It is then fgOS-rendered text,
   placed by selection, and A1's scan counts it as held, not as outside text. The label prompt treats standing as
   the exception. Unsure units always go out as skill lines (D6), never as standing text.
3. *A `clash` unit is placed only for a start with no `persona` fact* (D9: "a project without fgOS personas keeps
   them selectable"). The setup projection never places it, so a clash unit never becomes standing.

## Outcome

1. **Detection for any tool, no adapter needed (D2).** One scan in packaging-distribution reads the files each agent
   CLI reads whole inside the project. The list is data: `instruction-readers.v1.json`, per CLI. The scan reports
   every outside unit: tool (from adapter data, else `unknown:<marker name>`), source path, byte span, digest. Outside
   bytes in ancestor and global files that a CLI also reads are reported as unselectable sources with their size
   (D10). The scan never edits anything.
2. **Held unchanged (D1, D3).** Capture cuts each unit at the tool's own boundary: a marker block or a file it wrote.
   AgentKit's block is cut into its eight files because the adapter data names that sub-boundary. Capture writes the
   bytes unchanged to `.fgos/instructions/outside/<tool>/<unit>.md`, with `held.json` beside them (tool, version,
   digest, source paths, bytes). It then removes the unit from the file it was read from. One digest read from two
   files (GitNexus in `AGENTS.md` and `CLAUDE.md`) is held once with two sources. A tool quirk lives in
   `outside-tools.v1.json`, never in code branches: GitNexus's stats line is skipped from its digest, and AgentKit
   rewrites `/ak:` to `/ak-` in some targets. That file also names the tool's own switch to write less, which the
   scan output shows as a hint (an optimisation only, D1).
3. **Labelled once per digest (D4, D7).** A label sits beside the held text in `<unit>.label.json`: job (one line),
   kind (`always-on`, `how-to`, `reference`, or `clash` with the fgOS rule id named), tool dependency, `when:` over
   ACE's key registry, the digest it was written for, and the writer (`agent` or `owner`). ACE's label door validates
   it with the existing structural refusals (unknown key, invalid value, clash target not in force). A unit without a
   label for its current digest is `pending`. An owner label is kept across relabels unless the digest changes.
4. **Selected at start like an fgOS rule (D5, D6).** ACE compiles held units into the same effective set, with an
   additive `origin` object (tool, version, digest, load mode). ASC places an outside unit in one of three ways.
   *Inline*: its `when:` matches the start's facts and the tool it depends on is present (a `ToolPresence` port, host
   adapter from the adapter data). *Skill line*: label pending or unsure; one line naming the job and the held path,
   read on demand. *Not at all*: no match, a clash for a persona start, a missing tool, or a twin already loaded from
   an unselectable source for this CLI (A5).
5. **Seen in the start table (D7).** Each start's record carries its outside blocks
   (`source: outside:<tool>/<unit>`) and a per-tool summary (bytes placed inline, as skill lines, skipped, and
   unselectable). The new start-context op `table` computes, per persona and per agent CLI, the outside bytes and
   tokens (bytes / 4) before (what the CLI reads whole when nothing is held) and after (what compose places plus the
   unselectable sources).
6. **Survives installers (D8).** `fgos init` and `npm run build:skills` capture, keep the label of an unchanged digest,
   mark a changed digest pending and relabel it. They then write the files without outside text. When an
   out-of-process executor serves `review` (`fgos dispatch decide --for review`), setup relabels through
   `fgos run --capability review`. Otherwise pending units stay skill lines and setup prints how to label them. The
   doctor has one read-only pointer row: "N outside units not held, run `fgos init`".
7. **Between setups (A6, debt-ok).** A read-only check reports changed outside text by tool, file, bytes and digest.
   It runs in the SessionStart hook (one line in the hook context) and before land (a warning, never a refusal).

## Acceptance criteria

1. [core] **A1.** In a fixture project carrying the GitNexus, AgentKit and MDView blocks and AgentKit's eight
   `.claude/rules` files, `fgos internal outside-text capture` leaves no unheld outside unit
   (`fgos internal outside-text scan --json` answers zero `unheld`). Every unit is held with tool, version and digest,
   and its held bytes equal the bytes the tool wrote, compared byte for byte (`cargo test -p fgos --test outside_text`).
   On this repository after phase 8, `AGENTS.md` and `CLAUDE.md` carry no outside block outside fgOS's managed block,
   and `scan` answers zero `unheld`.
2. [core] **A2.** In the same fixture, re-writing the blocks the way `gitnexus analyze` (stats line changed),
   `ak kit install` and `mdview doctor --fix` write them, then capturing again: an unchanged unit keeps its label, a
   changed unit is marked pending and relabelled, and both are reported (`cargo test -p fgos --test outside_text`,
   `cargo test -p fgos --test outside_relabel`). Phase 8 repeats this live on this repository with the three
   real tools where they are installed, and records the output.
3. [core] **A3.** A block with markers no adapter knows (`<!-- acme:start -->` ... `<!-- acme:end -->`), inserted by
   hand, is detected as tool `unknown:acme`, held and labelled. With a label of kind unsure, or no label, compose
   places it as a skill line (`cargo test -p fgos --test outside_text`,
   `cargo test -p fgos-agent-start-context`).
4. [core] **A4.** `fgos internal start-context table --json` lists, per persona of `core/agents/` and per agent CLI,
   the outside bytes and tokens before and after, per tool. In it, a `shaper` head start places neither the GitNexus
   unit nor AgentKit's `development-rules`. Phase 8 writes the table for this repository to
   `reports/start-table.md` (`cargo test -p fgos --test start_context`).
5. [core] **A5.** No CLI loads the same outside unit twice in one session. In a fixture, Claude Code in the main
   checkout (project `.claude/rules`, ancestor `.claude/rules` carrying AgentKit's files, `CLAUDE.md` with
   `@AGENTS.md`) and in a linked worktree each count every held unit at most once. The count covers the files it reads
   after capture, the unselectable sources and the composed start text together. Codex, pi and agy are checked by
   their reader rows the same way (`cargo test -p fgos --test start_context`).
6. [debt-ok] **A6.** Between setups, the SessionStart hook prints one line per changed outside unit (tool, file, bytes,
   digest), and `fgos land` prints the same as a warning without refusing (`cargo test -p fgos --test outside_text`).
7. [debt-ok] **A7.** On this repository the five AgentKit units of discussion O5 (`primary-workflow`,
   `orchestration-protocol`, `skill-workflow-routing`, `documentation-management`, `development-rules`) are labelled
   `clash`, each naming the fgOS rule it clashes with. None is placed for any fgOS persona in the phase 8 table.
8. [core] `npm test` and `cargo test --workspace` are green on the merged tree
   (`fgos release check --worktree <integration worktree>`).

## Non-goals

- The machine-level `~/projects/.claude/rules` and any other file outside the project: read for its size and for A5
  twins, never written (D10).
- Getting `AGENTS.md` under Codex's 32 KiB. This plan removes only the outside part; the rest is `p-yrhsr6wf7v`.
- Hooks and `settings.json` (`p-7eb9e65b`, D11).
- Editing any tool's text or installer, and setting a tool's own switch. The switch is only shown as a hint (D1, D3).
- Skills a tool writes (`.claude/skills/gitnexus-*`, `.claude/skills/ak-*`): a CLI loads them by description on
  demand, not whole, so they are not outside text in this sense.
- Capturing the project's own unmarked text (assumption 1).

## Authority map

`fgos authority locate` (2026-12-01) gives `agent-context-engine` for the held units and labels, and
`agent-start-context` with its door `compose-start-text` for selection and delivery, as the discussion recorded.
`packaging-distribution` owns "which file for which CLI, block markers, other tools' blocks, doctor drift rows" (ACE
spec §1), so the scan and the capture are its own. No new component or decision kind.

| New thing | Model row | Note |
|---|---|---|
| Held outside units and their labels (store layout, `held.json`, `<unit>.label.json`, label door, label prompt) | agent-context-engine | the third ACE input beside the three rule roots; no new port, `RuleStore` reads it |
| `outside-unit.v1.json` contract (held entry and label schema) | `declare: contract outside-unit` | model row id `agent-context-engine/outside-unit.v1`; no contract row covers outside units (locate 2026-12-01); provider `agent-context-engine`, consumer `agent-start-context` |
| Optional `origin` object on a compiled rule | agent-context-engine/effective-rules.v1 | additive field on the existing contract; every reader (`set.rs`, ASC `ace.rs`, `readEffectiveRules` in Node) moves in the same phase |
| Scan and capture of outside text, the `internal outside-text` route (`scan`, `capture`, `check`) | packaging-distribution | overlaps coexistence `detect_harnesses` (also reads `AGENTS.md` markers). survivor: packaging-distribution outside-text scan for instruction text; `detect_harnesses` keeps only harness presence, retired: none, since the two decide different things |
| `instruction-readers.v1.json` (files each agent CLI reads whole, with scope project, ancestor or global) | `declare: contract instruction-readers` | model row id `distribution/instruction-readers.v1`; data, from discussion facts F3, F8, F9, F12 |
| `outside-tools.v1.json` (per tool: paths it writes, marker syntax, sub-boundaries, volatile lines, equivalent rewrites, version and presence probes, its own write-less switch) | `declare: contract outside-tools` | model row id `distribution/outside-tools.v1`; the "thin adapter, mostly data" of D2. A tool with no row still works (tool `unknown:<marker>`) |
| Placement modes (inline, skill line, not placed), `ToolPresence` port, unselectable-twin rule, outside summary in the start record, op `table` | compose-start-text | extends `agent-start-context/start-context.v1` additively; survivor: `compose`'s one selector, so no second selector appears |
| Doctor pointer row `outside-instruction-text` | packaging-distribution | read-only warn row in `doctor-registry.v1.json`; it never repairs (install/setup/doctor gate) |
| Setup relabel step (`apps/fgos/src/wiring/outside_text/relabel.rs`, a `Labeler` port and its host adapter) | packaging-distribution | calls existing doors only: `decide_purpose` for `review` (the door behind `fgos dispatch decide --for review`), `fgos run --capability review`, ACE's label door |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Specs, contracts and the reversed scope decision](phase-01-specs-and-contracts.md) | - | docs/platform/agent-context-engine/spec.md, docs/platform/agent-start-context/spec.md, docs/platform/packaging-distribution/spec.md, docs/platform/coexistence/spec.md, packages/agent-context-engine/contracts/**, packages/agent-start-context/contracts/**, packages/distribution/contracts/instruction-readers.v1.json, packages/distribution/contracts/outside-tools.v1.json, packages/component-authority/model/contracts.yaml, `apps/fgos/src/wiring/authority_model_dir.rs`, `apps/fgos/tests/authority_check.rs`, `docs/platform/architecture-map.md`, `docs/platform/system-overview/spec.md` | 1 | parked |
| 2 | [ACE holds outside units: store, label door, compile with origin](phase-02-ace-held-units-and-labels.md) | 1 | packages/agent-context-engine/rust/**, apps/fgos/src/wiring/context_engine.rs, apps/fgos/src/wiring/context_engine/**, apps/fgos/tests/context_engine.rs | 2 | parked |
| 3 | [Scan and cut outside text for any tool](phase-03-scan-and-cut.md) | 1 | packages/distribution/rust/src/outside_text.rs, packages/distribution/rust/src/lib.rs, packages/distribution/rust/tests/outside_text.rs | 2 | parked |
| 4 | [Capture route, setup steps and doctor pointer](phase-04-capture-route-and-setup.md) | 2, 3 | apps/fgos/src/main.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/outside_text.rs, apps/fgos/src/wiring/init.rs, apps/fgos/src/wiring/doctor/packaging.rs, apps/fgos/tests/outside_text.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/distribution/rust/tests/goldens/doctor-base-release.json, packages/git/contracts/mutation-census.v1.json, src/setup/instruction-projections.mjs, test/setup/instruction-projections.test.mjs | 3 | parked |
| 5 | [The composer places outside units; start table](phase-05-compose-places-outside-units.md) | 2 | packages/agent-start-context/rust/**, packages/agent-start-context/goldens/**, apps/fgos/src/wiring/start_context.rs, apps/fgos/tests/start_context.rs | 3 | parked |
| 6 | [Setup relabels a changed digest through the run door](phase-06-setup-relabel.md) | 2, 4 | apps/fgos/src/wiring/outside_text.rs, apps/fgos/src/wiring/outside_text/**, apps/fgos/tests/outside_relabel.rs | 4 | parked |
| 7 | [Read-only check at session start and before land](phase-07-check-between-setups.md) | 4 | apps/fgos/src/wiring/session_rotation_hook.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/outside_text.rs | 4 | parked |
| 8 | [Hold this repository's outside text, label it, integrate and gate](phase-08-hold-label-integrate.md) | 1, 2, 3, 4, 5, 6, 7 | AGENTS.md, CLAUDE.md, .fgos/instructions/outside/**, .fgos/instructions/effective/**, changelog.d/261201-1234-outside-tool-instructions-held-and-selected.md, plans/261201-1234-outside-tool-instructions-held-and-selected/reports/** | 5 | parked |

Phases 2 and 3 share no file and run at once: ACE's held store and the distribution scan meet only in phase 4's host
wiring, so neither crate depends on the other (ACE ← ASC ← packaging-distribution stays as it is). Phase 5 needs only
phase 2's compiled `origin` and runs beside phase 4. Phases 6 and 7 run at once (the outside-text route module against the session hook and land wiring).
Phase 7 extends `apps/fgos/tests/outside_text.rs` one wave after phase 4 created it. The hot files `main.rs`,
`wiring/mod.rs` and the doctor registry belong to phase 4 alone. The checks were run on this table (see below).
Capabilities: phase 1 `docs:write`, phases 2-7 `code:implement`, phase 8 `code:test`.

Footprint check: `fgos resource-check --plan plans/261201-1234-outside-tool-instructions-held-and-selected` answers
`accept (8 units, 0 findings)` (re-run 2026-12-10 on `f357f76938`), five waves, critical path 8 → 6 → 4 → 2 → 1.
Its two collision notes are phase 4 with phase 7 on `apps/fgos/tests/outside_text.rs`, and phase 4 with phase 6 on
`apps/fgos/src/wiring/outside_text.rs`. In both, phase 4 sits in wave 3 and the other in wave 4, so the later phase
extends what phase 4 created; phases 6 and 7 write no file in common. `node scripts/plan-contract-check.mjs` answers
`ok`, with one warning that phase 8 has 11 steps. Phase 8 stays one phase on purpose: its steps are one live
sequence on this repository (capture, label, compose, table, gate) and each needs the previous one's output.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |
| capture the main checkout's untracked outside copies (AgentKit's project `.claude/rules`) after phase 8 lands | fgos internal outside-text capture --root /home/vantt/projects/forgent | supervisor |

The second step changes only gitignored files in the main checkout. The held store already has their bytes, so it is
undone by copying the held files back, and the next `ak kit install` writes them back anyway. Today the head table has no row for this argv (`ask`). The lead asks the
supervisor for the row with `fgos supervisor raise --kind coordination-help`, naming this argv, per the standing rule.

### Cleanup

Standing rule.

### Beyond the rule

None. Reversing the ACE/ASC "fgOS-owned text only" scope and moving outside blocks were asked and answered before
this plan (`q-ih7l4xeldo`, answer A; D1). Reading ancestor and global instruction files for their size is D10's own
start-table requirement. It is a read by the host, adds no grant, and is not a sandbox read. No new component or
decision kind, no locked law changed, no irreversible step: every held unit is byte-exact, so putting the files back
is a copy.

### Split

Parallel phases by component boundary in one release (spec, then ACE beside distribution, then capture beside
composer, then relabel beside the between-setups check, then the live hold and the gate). One release fits because
every phase is a code change behind setup. The only live state change is phase 8's capture on this repository, and
it is reverted by restoring two tracked files from git and deleting `.fgos/instructions/outside/`.

## Owner questions

None. Every point the owner could decide is settled in D1-D11 and `q-ih7l4xeldo`. The three pinned assumptions above
lie inside that frame and are reported here, not asked.

## Risks and rollback

- **Cutting a line a tool does not own** (F5: `mdview:START` twice, one end). Each end marker pairs with the nearest
  start marker of the same name before it. An unpaired start line stays in place and is reported. Phase 3 proves this
  with the F5 shape.
- **Installer fights back** (O2). Every `gitnexus analyze` re-appends its block. Capture is idempotent by digest, and
  the stats line is skipped from GitNexus's digest, so a re-index reads as unchanged (A2). The between-setups check
  (A6) makes a re-write visible at once.
- **A label that hides a needed rule.** Kinds are agent-written. The start table shows every placement per persona,
  the owner can override a label (`writer: owner`), and an unsure unit always becomes a skill line, never dropped (D6).
- **The main checkout is dirty** (F11: uncommitted GitNexus rewrite of `AGENTS.md` and `CLAUDE.md`). Phase 8's land
  touches both files, and a dirty tracked file in main refuses lands. The secretary or supervisor clears F11 before
  phase 8 lands. The lead raises it as `coordination-help` if it is still dirty then.
- **Effective set readers.** `set.rs` uses `deny_unknown_fields`, so phase 2 moves every reader in the same change
  as the `origin` field (L10). A release older than this one never reads a set compiled by this one, because the
  host and payload are activated together.
- **Rollback.** Each phase is one branch; revert merges in reverse wave order. Phase 8's live hold is reverted by
  `git checkout <base> -- AGENTS.md CLAUDE.md` and removing `.fgos/instructions/outside/`.
