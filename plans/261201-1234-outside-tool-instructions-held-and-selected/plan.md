---
contract: plan-v1
title: "Outside-tool instructions held and selected: text other tools write into AGENTS.md, CLAUDE.md and .claude/rules is held unchanged by the context engine, labelled once per digest, and loaded per persona and context by the start-context composer"
description: "Settled discussion ds-2la64d7syu (D1-D11): any text in a file an agent CLI reads whole that fgOS did not render is outside text; it is cut at the tool's own boundaries, held byte-exact with tool, version and digest, labelled by an agent (job, kind, tool dependency, when:), selected at start like an fgOS rule (inline, as a skill line, or not at all), shown per persona and tool in the start table, and re-captured when an installer writes it back."
status: running
priority: P1
blockedBy: []
base: 3fbeb872346e69e9f4b6123f37927d990194d1e7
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
  - packages/component-authority/model/doors/init-steps.yaml
  - packages/component-authority/model/doors/packaging-doctor-judgments.yaml
    - apps/fgos/src/wiring/observe_declarations.rs
  - packages/distribution/rust/src/coexistence.rs
  - .gitignore
  - test/e2e/coexistence-canary.test.mjs
  - test/suite-baseline.json
  - test/install-packaging.test.mjs
    - test/cli/fgos-setup.test.mjs
    - test/architecture.test.mjs
  - test/runner/frozen-judge.test.mjs



  

  - apps/fgos/src/main.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/outside_text.rs
  - apps/fgos/src/wiring/init.rs
  - apps/fgos/src/wiring/doctor/packaging.rs
  - apps/fgos/src/wiring/context_engine.rs
  - apps/fgos/src/wiring/context_engine/**
  - apps/fgos/src/wiring/start_context.rs
  - apps/fgos/src/wiring/session_rotation_hook.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/outside_text.rs
  - apps/fgos/tests/context_engine.rs
  - apps/fgos/tests/start_context.rs
  - src/setup/instruction-projections.mjs
  - src/setup/outside-labels.mjs
  - test/setup/instruction-projections.test.mjs
  - test/setup/outside-labels.test.mjs
  - AGENTS.md
  - CLAUDE.md
  - .fgos/instructions/outside/**
  - .fgos/instructions/effective/**
  - changelog.d/261201-1234-outside-tool-instructions-held-and-selected.md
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
  markers. It answers which harness is present, not which text to hold. Its directory rows stay, minus bee's; its `AGENTS.md` block read had one row, bee's, and is retired in phase 9 because the outside-text scan now names a tool from any marker (one door). The new scan reuses its
  read-as-data rule: an unreadable file is recorded, never raised.
- `core/skills/instruction-audit/scripts/instruction-audit.mjs` finds duplicate instruction blocks for a person to
  read. The duplicate rule here is in the composer (criterion A5), not in that script.
- ACE's nearest-rule search (spec §6.1) and its `conflicts_with` edges are the existing way to find a clash with an
  fgOS rule. Labelling reuses them, and nothing new is built for that.
- No `fgos setup` verb exists. "Setup" in D8 is the existing setup step that writes instruction files: `fgos init`,
  re-run on an installed project (ASC decision of 2026-11-25), and `npm run build:skills` in this repository. The
  doctor carries only a read-only pointer row, per the install/setup/doctor gate.

**Assumptions pinned (inside the settled frame, each reversible by changing one rule):**

1. *The project's own text is not outside text.* D2 detects text that fgOS did not render. Unmarked text in
   `AGENTS.md` and `CLAUDE.md` (this repository's hand-written head, the `@AGENTS.md` import) is the project's own,
   not a tool's, so it stays in place. Outside text is (a) a marker-delimited block whose markers are not fgOS's
   (generic grammar plus adapter data), and (b) a whole file in a read-whole folder (`.claude/rules/`) that fgOS did
   not render. Changes to the unmarked text are reported by the check (criterion A6) and never moved. A3's "block
   inserted by hand" is a marker block. Reversal trigger: the owner wants unmarked sections captured too, which adds
   a heading cut (D3's fallback) behind a baseline.
2. *A standing outside unit is placed the way a standing fgOS rule is.* ASC places a rule with no `when:` only through
   the setup projection, the fgOS managed block of `AGENTS.md`. An outside unit labelled always-on with an empty `when:` and no tool dependency by the owner (`writer: owner`; the label door refuses that label from an agent, so injected text cannot make itself standing) is rendered there by fgOS, attributed to its tool. It is then fgOS-rendered text,
   placed by selection, and A1's scan counts it as held, not as outside text. The label prompt treats standing as
   the exception. Unsure units always go out as skill lines (D6), never as standing text.
3. *A `clash` unit (load `off`) is placed only for a `hand-opened` start with no `persona` fact* (D9: "a project without fgOS personas keeps them selectable"). The gate is the start kind, not the missing fact: a `setup`, `worker`, `head` or `agent-file` start never places it. A missing `persona` fact alone would let the setup projection and every worker place it, since `selects` (`compose.rs:94`) accepts any rule at setup and a worker carries no persona (`start-request.v1.json` `x-requiredFacts`).

4. *One canonical unit form.* The AgentKit block slice in `AGENTS.md` and its `.claude/rules` file differ by two trailing blank lines (1643 B against 1641 B for `development-rules`). A unit is held, digested and compared in canonical form: trailing blank lines trimmed, one final newline. The restore path writes the held form back; AgentKit also rewrites `/ak:` to `/ak-` (adapter data), so a folder copy and the block copy are one unit with two sources only after both rules apply.

## Outcome


1. **Detection for any tool, no adapter needed (D2).** One scan in packaging-distribution reads the files each agent
   CLI reads whole inside the project. The list is data: `instruction-readers.v1.json`, per CLI. The scan reports
   every outside unit: tool (from adapter data, else `unknown:<marker name>`), source path, byte span, digest. Outside
   bytes in ancestor and global files that a CLI also reads are reported as unselectable sources with their size
   (D10). The scan never edits anything. A tool or unit name read from outside bytes is never used as a path: a name outside `[a-z0-9._-]{1,64}` gets a digest-derived slug and the raw text stays data. Every path is `lstat`-checked: a symlink, or a path that resolves outside the root, is a problem, never read or written. Ancestor and global files are regular files inside the reader rows' folders only, never followed through a symlink.
2. **Held unchanged (D1, D3).** Capture cuts each unit at the tool's own boundary: a marker block or a file it wrote.
   AgentKit's block is cut into its eight files because the adapter data names that sub-boundary. Capture writes the
   bytes unchanged to `.fgos/instructions/outside/<tool>/<unit>.md`, with `held.json` beside them (tool, version,
   digest, source paths, bytes). It then removes the unit from the file it was read from, in a fixed order: hold, fsync, read back and verify the digest, re-read the project file and compare it with the digest the scan recorded (a changed file is refused and left untouched, never cut by stale byte spans), then write it through a temporary file and rename, keeping its mode. A unit that is held but still present in a file is the state `held-but-present`: the scan reports it and the next capture converges it. A gitignored or untracked source is removed only when a held unit equal to it after the tool's equivalent rewrites exists, and only by the exact path the scan names; otherwise it is reported and left. A duplicate start marker byte-identical to a paired start of the same tool (`AGENTS.md:17-18`) is removed with that tool's block. One digest read from two
   files (GitNexus in `AGENTS.md` and `CLAUDE.md`) is held once with two sources. A tool quirk lives in
   `outside-tools.v1.json`, never in code branches: GitNexus's stats line is skipped from its digest, and AgentKit
   rewrites `/ak:` to `/ak-` in some targets. That file also names the tool's own switch to write less, which the
   scan output shows as a hint (an optimisation only, D1).
3. **Labelled once per digest (D4, D7).** A label sits beside the held text in `<unit>.label.json`: job (one line),
   kind (`always-on`, `how-to`, `reference`, or `clash` with the fgOS rule id named), tool dependency, `when:` over
   ACE's key registry, the digest it was written for, and the writer (`agent` or `owner`). ACE's label door validates
   it with the existing structural refusals (unknown key, invalid value, clash target not in force). A unit without a label for its current digest is `pending`. Only the owner can label a unit standing (`always-on`, empty `when:`, no tool dependency): the door takes `writer` from the channel (`label --as owner` from the owner's command, stdin from an agent is `agent`), never from the JSON body, and refuses a standing agent label. An owner label is kept across relabels unless the digest changes.
4. **Selected at start like an fgOS rule (D5, D6).** ACE compiles held units into the same effective set, with an
   additive `origin` object (tool, version, digest, load mode). ASC places an outside unit in one of three ways.
   *Inline*: its `when:` matches the start's facts and the tool it depends on is present (a `ToolPresence` port, host
   adapter from the adapter data). *Skill line*: label pending or unsure; one line naming the job and the held path,
   read on demand. *Not at all*: no match, a clash for a persona start, a missing tool, or a twin already loaded from
   an unselectable source for this CLI (A5).
5. **Seen in the start table (D7).** Each start's record carries its outside blocks
   (`source: outside:<tool>/<unit>`) and a per-tool summary (bytes placed inline, as skill lines, skipped, and
   unselectable). The new start-context op `table` computes, per start kind (`head`, `worker`, `hand-opened`, `setup`), persona or role, and agent CLI, the outside bytes and tokens (bytes / 4) before (what the CLI reads whole when nothing is held) and after (what compose places, plus the standing and skill lines the setup projection writes into `AGENTS.md` counted once per CLI that reads it, plus the unselectable sources). A persona the host cannot resolve (`fgos-placeholder`) is skipped with a named reason. The per-start summary is declared as Observe attributes in `observe-kinds.json`, because the start record is an Observe record.
6. **Survives installers (D8).** `fgos init` and `npm run build:skills` capture, keep the label of an unchanged digest,
   mark a changed digest pending and relabel it. They then write the files without outside text. When an
   out-of-process executor serves `review` (`fgos dispatch decide --for review`), setup relabels through
   `fgos run --capability review`. Otherwise pending units stay skill lines and setup prints how to label them. The doctor has one read-only pointer row: "N outside units not held, run `fgos init`". A host without the `outside-text` route is a refusal named `outside-text-route-unavailable`, never a silent skip, so `check:before-merge` cannot pass with outside text still in the files.
7. **Between setups (A6, debt-ok).** A read-only check reports changed outside text by tool, file, bytes and digest.
   It runs in the SessionStart hook of Claude Code heads and hand-opened sessions (one line in the hook context; the other CLIs see it through the doctor row) and before land (a warning, never a refusal).

## Acceptance criteria

1. [core] **A1.** In a fixture project carrying the GitNexus, AgentKit and MDView blocks and AgentKit's eight
   `.claude/rules` files, `fgos internal outside-text capture` leaves no unheld outside unit
   (`fgos internal outside-text scan --json` answers zero `unheld`). Every unit is held with tool, version and digest,
   and its held bytes equal the bytes the tool wrote, compared byte for byte (`cargo test -p fgos --test outside_text`).
   On this repository after phase 8, `AGENTS.md` and `CLAUDE.md` carry no outside block outside fgOS's managed block,
   and `scan` answers zero `unheld` and zero `problems` (the doubled `mdview:START` is resolved). That is measured on the tracked files of the integration worktree. The main checkout's gitignored `.claude/rules` copy is held through its twin by the closing host step, and A1 is not closed until that step's output is in `reports/closing.md`.
2. [core] **A2.** In the same fixture, re-writing the blocks the way `gitnexus analyze` (stats line changed),
   `ak kit install` and `mdview doctor --fix` write them, then capturing again: an unchanged unit keeps its label, a
   changed unit is marked pending and relabelled, and both are reported (`cargo test -p fgos --test outside_text`,
   `node --test test/setup/outside-labels.test.mjs`). Phase 8 repeats this live on this repository with the three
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
   `@AGENTS.md`) and in a linked worktree each count every held unit at most once. The count covers the files it reads after capture, the unselectable sources, the composed start text and the standing and skill lines the setup projection writes into `AGENTS.md`, together. Codex, pi and agy are checked by
   their reader rows the same way (`cargo test -p fgos --test start_context`).
6. [debt-ok] **A6.** Between setups, the SessionStart hook of Claude Code heads and hand-opened sessions prints one line per changed outside unit (tool, file, bytes,
   digest), and `fgos land` prints the same as a warning without refusing (`cargo test -p fgos --test outside_text`).
7. [debt-ok] **A7.** On this repository the three AgentKit units of discussion O5 whose clash target is an in-force rule (`primary-workflow`, `orchestration-protocol`, `documentation-management`) are labelled `clash`, each naming that fgOS rule. `skill-workflow-routing` and `development-rules` name no in-force rule (`fgos-routing` is a skill, no co-author-trailer rule exists: rules.json, 2026-12-10), so they are labelled `reference` with load `skill`. None of the three `clash` units is placed for any fgOS persona, `worker` or `setup` start in the phase 8 table.
8. [core] **A8.** Capture is safe on hostile input and a moving file: a tool or unit name with `..`, `/` or odd characters never leaves `outside/`; a symlinked project file or `.claude/rules` file is reported and never read or written; a project file that changes between scan and write is refused and left byte-identical; a crash between hold and strip leaves `held-but-present`, and the next capture converges it (`cargo test -p fgos --test outside_text`, `cargo test -p fgos-distribution --test outside_text`).
9. [core] **A9.** The bee leftovers are retired: `detect_harnesses` has no bee row and no `AGENTS.md` marker read, `test/e2e/coexistence-canary.test.mjs` and its baseline entry are gone, `.gitignore` has no `BEE:` block, and the coexistence spec makes no claim that contradicts capture (`rg -n 'BEE:|\.bee' .gitignore docs/platform test packages apps` finds nothing outside `docs/history/**` and `plans/**`) (`cargo test -p fgos-distribution`, `node --test test/cli/fgos-setup.test.mjs test/architecture.test.mjs test/runner/frozen-judge.test.mjs`).
10. [core] `npm test` and `cargo test --workspace` are green on the merged tree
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
| Scan and capture of outside text, the `internal outside-text` route (`scan`, `capture`, `check`) | packaging-distribution | overlaps coexistence `detect_harnesses` (also reads `AGENTS.md` markers). survivor: packaging-distribution outside-text scan for any marker block in instruction text; `detect_harnesses` keeps only the harness directory rows, retired: its bee row and its bee-only `AGENTS.md` block read (phase 9) |
| `instruction-readers.v1.json` (files each agent CLI reads whole, with scope project, ancestor or global) | `declare: contract instruction-readers` | model row id `distribution/instruction-readers.v1`; data, from discussion facts F3, F8, F9, F12 |
| `outside-tools.v1.json` (per tool: paths it writes, marker syntax, sub-boundaries, volatile lines, equivalent rewrites, version and presence probes, its own write-less switch) | `declare: contract outside-tools` | model row id `distribution/outside-tools.v1`; the "thin adapter, mostly data" of D2. A tool with no row still works (tool `unknown:<marker>`) |
| Placement modes (inline, skill line, not placed), `ToolPresence` port, unselectable-twin rule, outside summary in the start record, op `table` | compose-start-text | extends `agent-start-context/start-context.v1` additively (a rendered `outsideBlocks[]` for a setup start) and declares the per-start summary as Observe attrs in `observe-kinds.json`; survivor: `compose`'s one selector, so no second selector appears |
| Doctor pointer row `outside-instruction-text` | packaging-distribution | read-only warn row in `doctor-registry.v1.json`; it never repairs (install/setup/doctor gate) |
| Setup relabel step (`src/setup/outside-labels.mjs`) | packaging-distribution | calls existing doors only: `fgos dispatch decide --for review`, `fgos run --capability review`, ACE's label door |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Specs, contracts and the reversed scope decision](phase-01-specs-and-contracts.md) | - | docs/platform/agent-context-engine/spec.md, docs/platform/agent-start-context/spec.md, docs/platform/packaging-distribution/spec.md, docs/platform/coexistence/spec.md, packages/agent-context-engine/contracts/**, packages/agent-start-context/contracts/**, packages/distribution/contracts/instruction-readers.v1.json, packages/distribution/contracts/outside-tools.v1.json, packages/component-authority/model/contracts.yaml | 1 | ready |
| 2 | [ACE holds outside units: store, label door, compile with origin](phase-02-ace-held-units-and-labels.md) | 1 | packages/agent-context-engine/rust/**, apps/fgos/src/wiring/context_engine.rs, apps/fgos/src/wiring/context_engine/**, apps/fgos/tests/context_engine.rs | 2 | ready |
| 3 | [Scan and cut outside text for any tool](phase-03-scan-and-cut.md) | 1 | packages/distribution/rust/src/outside_text.rs, packages/distribution/rust/src/lib.rs, packages/distribution/rust/tests/outside_text.rs | 2 | ready |
| 4 | [Capture route, setup steps and doctor pointer](phase-04-capture-route-and-setup.md) | 2, 3, 5 | apps/fgos/src/main.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/outside_text.rs, apps/fgos/src/wiring/init.rs, apps/fgos/src/wiring/doctor/packaging.rs, apps/fgos/tests/outside_text.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/distribution/rust/tests/goldens/doctor-base-release.json, packages/git/contracts/mutation-census.v1.json, src/setup/instruction-projections.mjs, test/setup/instruction-projections.test.mjs, packages/component-authority/model/doors/init-steps.yaml, packages/component-authority/model/doors/packaging-doctor-judgments.yaml | 4 | ready |
| 5 | [The composer places outside units; start table](phase-05-compose-places-outside-units.md) | 2 | packages/agent-start-context/rust/**, packages/agent-start-context/goldens/**, apps/fgos/src/wiring/start_context.rs, apps/fgos/tests/start_context.rs, packages/agent-start-context/rust/observe-kinds.json, apps/fgos/src/wiring/observe_declarations.rs | 3 | ready |
| 6 | [Setup relabels a changed digest through the run door](phase-06-setup-relabel.md) | 2, 4 | src/setup/outside-labels.mjs, test/setup/outside-labels.test.mjs | 5 | ready |
| 7 | [Read-only check at session start and before land](phase-07-check-between-setups.md) | 4 | apps/fgos/src/wiring/session_rotation_hook.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/outside_text.rs | 5 | ready |
| 8 | [Hold this repository's outside text, label it, integrate and gate](phase-08-hold-label-integrate.md) | 1, 2, 3, 4, 5, 6, 7, 9 | AGENTS.md, CLAUDE.md, .fgos/instructions/outside/**, .fgos/instructions/effective/**, changelog.d/261201-1234-outside-tool-instructions-held-and-selected.md, plans/261201-1234-outside-tool-instructions-held-and-selected/reports/** | 6 | ready |
| 9 | [Retire the bee leftovers](phase-09-retire-bee-leftovers.md) | 1 | packages/distribution/rust/src/coexistence.rs, .gitignore, test/e2e/coexistence-canary.test.mjs, test/suite-baseline.json, test/install-packaging.test.mjs, test/cli/fgos-setup.test.mjs, test/architecture.test.mjs, test/runner/frozen-judge.test.mjs | 2 | ready |

Phases 2 and 3 share no file and run at once: ACE's held store and the distribution scan meet only in phase 4's host wiring, so neither crate depends on the other (ACE ← ASC ← packaging-distribution stays as it is). Phase 5 needs only phase 2's compiled `origin` and runs alone in wave 3: the composer returns the rendered outside blocks of a setup start (`outsideBlocks[]`), so the Node projection splices them and owns no second format string (one door, L10). Phase 4 therefore waits for 2, 3 and 5. Phases 6 and 7 run at once (Node setup against Rust wiring). Phase 9 touches only bee's files (the retired harness's detection row, canary, `.gitignore` block) and runs beside 2 and 3 in wave 2, after phase 1 rewrote the spec lines it makes false. Phase 7 extends `apps/fgos/tests/outside_text.rs` one wave after phase 4 created it. The hot files `main.rs`, `wiring/mod.rs` and the doctor registry belong to phase 4 alone. The checks were run on this table (see below).
Capabilities: phase 1 `docs:write`, phases 2-7 and 9 `code:implement`, phase 8 `code:test`.

Footprint check: `fgos resource-check --plan plans/261201-1234-outside-tool-instructions-held-and-selected` answers
`accept (9 units, 0 findings)` after validation session 1, six waves, critical path 8 → 6 → 4 → 5 → 2 → 1. Its one
collision note is phases 4 and 7 sharing `apps/fgos/tests/outside_text.rs`. They sit in waves 4 and 5, so phase 7
extends what phase 4 created. `node scripts/plan-contract-check.mjs --plan <dir>` answers `ok`; its one warning (phase 8
has 11 numbered steps) predates this session and is kept, since the steps are one sequential integration run.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |
| capture the main checkout's untracked outside copies (AgentKit's project `.claude/rules`) after phase 8 lands | fgos internal outside-text capture --root /home/vantt/projects/forgent | supervisor |

The second step changes only gitignored files in the main checkout. It removes a file only when a held unit equal to it after the tool's equivalent rewrites exists (else it reports the file and leaves it), and only by the exact path the scan names (rule `destructive-cleanup`: no computed list). It is restored by the next `ak kit install`; the held copy is the block's `/ak-` form, not the folder file's `/ak:` form, so copying it back is not byte-equal. Today the head table has no row for this argv (`ask`). The lead asks the
supervisor for the row with `fgos supervisor raise --kind coordination-help`, naming this argv, per the standing rule.

### Cleanup

Standing rule.

### Beyond the rule

None. A block of another harness is not a special case: every marker block that is not fgOS's goes through the same door (owner answer of validation session 1, 2026-12-10). Reversing the ACE/ASC "fgOS-owned text only" scope and moving outside blocks were asked and answered before
this plan (`q-ih7l4xeldo`, answer A; D1). Reading ancestor and global instruction files for their size is D10's own
start-table requirement. It is a read by the host, adds no grant, and is not a sandbox read. No new component or
decision kind, no locked law changed, no irreversible step: every held unit is byte-exact, so putting the files back
is a copy.

### Split

Parallel phases by component boundary in one release (spec, then ACE beside distribution, then the composer, then capture, then relabel beside the between-setups check, then the live hold and the gate). One release fits because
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
- **The main checkout turns dirty again** (F11). It was clean at validation (`git status`, 2026-12-10), but `gitnexus analyze` can recreate the uncommitted rewrite of `AGENTS.md` and `CLAUDE.md`, and a dirty tracked file refuses every land that writes it. Phase 8 rechecks before land and raises `coordination-help` if it is dirty.
- **A file changes under capture** (an installer rewrites `AGENTS.md` between scan and write). Capture re-reads and compares the file digest before it writes and refuses on a change, so stale byte spans never cut the wrong bytes (A8).
- **Retired bee leftovers (resolved in phase 9).** The coexistence spec lines 58, 66, 76, 146 and 157, `test/e2e/coexistence-canary.test.mjs` (it pins `AGENTS.md` byte-unchanged on a `BEE:START` fixture) and `test/cli/fgos-setup.test.mjs:226-241` (it expects `.bee/` detected) were written for bee, and capture makes them false. Phase 1 rewrites the spec lines; phase 9 retires the bee detection rows, the canary and the `.gitignore` block, and moves the init-detection test to a remaining row (`.codex/`). The release touches the coexistence manifest (`detected_harnesses` no longer lists bee; `agentsMdReadError` goes with the retired `AGENTS.md` read), a user-visible change for the changelog fragment. 
- **Hostile or odd names and symlinks** in outside text. Names become slugs, every path is `lstat`-checked and asserted under the held store (A8).
- **Injected text labels itself standing.** Only the owner channel can write a standing label; an agent label is capped at `inline` with a `when:` or `skill`.
- **Effective set readers.** `set.rs` uses `deny_unknown_fields`, so phase 2 moves every reader in the same change
  as the `origin` field (L10). A release older than this one never reads a set compiled by this one, because the
  host and payload are activated together.
- **Rollback.** Each phase is one branch; revert merges in reverse wave order. Phase 8's live hold is reverted by
  `git checkout <base> -- AGENTS.md CLAUDE.md` and removing `.fgos/instructions/outside/`.

## Validation Log

### Session 1 — 2026-12-10
**Trigger:** `/ak-plan validate` on a draft plan, Full tier (8 phases).
**Questions asked:** 6 (4 from verification, 2 from red-team adjudication)

#### Verification Results
- Tier: Full (all 4 roles). Claims checked: about 70 paths, symbols, ops and line numbers across the 8 phases.
- Verified: all existing paths and symbols; the new files are expected to be absent.
- Failed: 4 — (1) `fgos-routing` and a co-author rule are not in-force rule ids (35 rules in `rules.json`); (2) the generic marker grammar does not match `<!-- AGENTKIT-OMP:START:engineer -->` (`AGENTS.md:571`); (3) both `blockedBy` plans are `done` and `AGENTS.md`/`CLAUDE.md` are clean in main, so the F11 risk was stale; (4) the impact-analysis tool is missing here (`fgos dispatch decide --for impact-analysis` answers `tool.missing`).
- Unverified: none left.

#### Questions & Answers

1. **[Scope]** Phase 8 / A7 name clash targets that are not in-force rules (`fgos-routing`, a co-author rule). How to handle `skill-workflow-routing` and `development-rules`?
   - Options: Narrow A7 to three | Add the two rules first | Let clash name a non-rule
   - **Answer:** Narrow A7 to three. **Rationale:** the label door refuses a clash target that is not in force.
2. **[Architecture]** Should the generic marker grammar cover `NAME:START:LABEL`?
   - Options: Yes, extend grammar | Adapter data only
   - **Answer:** Yes, extend grammar. **Rationale:** an unknown tool with the same style would otherwise be unheld (A3 gap).
3. **[Risk]** Impact-analysis tool missing: what does the plan say?
   - Options: Degraded plus rg callers | Leave as written
   - **Answer:** Degraded plus rg callers.
4. **[Assumptions]** Correct three stale facts (blockedBy, F11, worktree sees AgentKit only through the AGENTS.md block)?
   - Options: Apply all three | Apply none yet
   - **Answer:** Apply all three.
5. **[Scope]** Apply the 15 red-team findings?
   - Options: Apply all | Review each | Skip
   - **Answer:** Apply all.
6. **[Scope]** Harness blocks (`BEE:START`, coexistence spec lines 58, 76, canary test): leave in place, capture, or no special case?
   - Options: Leave and report | Capture harnesses too | (second ask, after the owner noted bee is retired and every tool marks its territory with markers) Remove the harness branch, one marker rule for all
      - **Answer:** first "Capture harnesses too", then "Remove the harness branch" (supersedes the first), then the owner asked why the bee cleanup was not in the plan: it is now (phase 9 and A9, since capture makes bee's spec lines and canary false and RUL104 / L10 say to retire the old path in the same change). **Rationale:** bee is gone (no BEE block in `AGENTS.md`, no `.bee/`, canary skips); one marker rule covers any tool.

#### Confirmed Decisions
- A7 narrowed to three clash units; two units are `reference` with load `skill`.
- Marker grammar covers `NAME:START[:label]`; fgOS markers are excluded by the `fgos:` prefix.
- Impact analysis is degraded on this machine: callers are listed with `rg` in the phase reports (phases 2 and 5).
- No harness special case: any non-fgOS marker block is outside text. The bee leftovers (detection rows, canary, `.gitignore` block, spec lines) are retired in this plan (phase 9, A9).

#### Impact on Phases
- Phase 1: grammar, slug rule, canonical form, coexistence rewrite, start-context contract moves the summary to Observe.
- Phase 2: impact degraded, kind `preference`, reader inventory, label channel, ordered hold.
- Phase 3: hostile names, symlinks, digest compare, orphan start, fixtures.
- Phase 4: waits for phase 5 (wave 4), capture order and states, refusal when the route is missing, door YAMLs.
- Phase 5: placement gate by start kind, `Rule` port carries `origin`, `outsideBlocks[]`, table rows, Observe attrs.
- Phases 6 and 7: wave 5, labeler read-only, hook scope.
- Phase 9 (new): retire bee's detection rows, canary, `.gitignore` block the `.bee/config.json` exemption of the config-access rule and the test that asserts fgOS has no bee rule; init-detection test moves to `.codex/`.
- Phase 8: wave 6, A1/A7 wording, reports redact home paths.

### Whole-Plan Consistency Sweep
See the end of the Red Team Review below.

## Red Team Review

### Session — 2026-12-10
**Findings:** 15 (15 accepted, 0 rejected; 14 more raised and merged or dropped at the cap)
**Severity breakdown:** 3 Critical, 6 High, 6 Medium

| # | Finding | Severity | Disposition | Applied To |
|---|---------|----------|-------------|------------|
| 1 | Clash unit reaches `setup` and `worker` starts: the gate was "no persona fact" | Critical | Accept | plan assumption 3, phase 5 |
| 2 | Strip by stale byte spans, no compare-and-swap, no hold-then-strip order (`held-but-present`) | Critical | Accept | plan Outcome 2, A8, phases 3 and 4 |
| 3 | Tool and unit names become paths; symlinks followed | Critical | Accept | plan Outcome 1, A8, phases 1 to 4 |
| 4 | AgentKit block slice and folder file differ in bytes, so digest dedup and the A5 twin rule fail | High | Accept | plan assumption 4, phases 1 and 3 |
| 5 | An agent label can make injected text standing or claim `writer: owner` | High | Accept | plan Outcome 3, phase 2 |
| 6 | A1 and A5 cannot be met in a worktree without gitignored `.claude/rules`; capture deletes ignored files | High | Accept | plan A1, host step, phases 4 and 8 |
| 7 | `origin` readers, the ASC `Rule` port, `selects` callers (`head.rs`), Node renders the unit twice | High | Accept | phases 2, 4 and 5 |
| 8 | Table "after" and A5 omit standing text the setup projection writes; no twins at setup | High | Accept | plan Outcome 5, A5, phase 5 |
| 9 | Coexistence spec lines 58, 76 and the canary test forbid editing other harnesses' blocks | High | Accept (modified: bee is retired, so the spec lines are rewritten and the bee rows and canary deleted instead of adapting them) | phases 1 and 9, A9 |
| 10 | Orphan `mdview:START` stays and fails zero-problems | Medium | Accept | plan Outcome 2, A1, phases 1 and 3 |
| 11 | The per-start record is an Observe record with a closed attribute set, not a field of `start-context.v1` | Medium | Accept | phases 1 and 5 |
| 12 | Authority door YAMLs pin counts for `init.rs` and `doctor/packaging.rs` | Medium | Accept | plan footprint, phase 4 |
| 13 | `build:skills` through a host without the route could skip silently | Medium | Accept | plan Outcome 6, phase 4 |
| 14 | A6 hook runs only for Claude Code heads and hand-opened sessions | Medium | Accept (modified: A6 states the limit) | plan A6, phase 7 |
| 15 | Committed reports carry home paths | Medium | Accept | phase 8 |

Not applied: held-store authentication (the store is reviewed content like a rule unit; a mismatch stays a refusal), forged fgOS header on a rules file (covered by phase 3 reading headers from the existing constant; no new mechanism).

### Whole-Plan Consistency Sweep
- Files reread: plan.md, phase-01 to phase-09.
- Decision deltas checked: 12 (A7 narrowed to three; grammar `NAME:START[:label]`; no harness special case; clash gate by start kind; canonical unit form; capture order and `held-but-present`; slugs and symlinks; label channel; `outsideBlocks[]` and Observe summary; waves 4 to 6; degraded impact analysis).
- Reconciled stale references: 9 (`blockedBy`, the F11 risk, "five" clash units in plan, A7 and phase 8, "criteria 1-8" to 1-9, wave numbers of phases 4 to 8, the phases-table dependency of phase 4, the Split paragraph, the host-step undo claim, the record contract text of phase 1).
- Unresolved contradictions: 0 (the bee cleanup of phase 9 closes the spec and canary contradiction).
- Residual notes: the phase 8 step 4 and A7 now agree on three `clash` units; the bee cleanup is phase 9 and A9, and phase 1 rewrites the spec lines; impact analysis stays degraded until gitnexus is installed.
