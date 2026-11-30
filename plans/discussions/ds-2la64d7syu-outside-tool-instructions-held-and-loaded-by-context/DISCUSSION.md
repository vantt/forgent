---
id: ds-2la64d7syu
title: "Outside tools write instructions into AGENTS.md: one general way to hold and load them"
status: open
source:
  - p-pwk2jfpvqv
created: 2026-11-28
---

discussion: open

## 1. Trạng thái hiện tại

Round 2 (2026-11-30, shaper `outside-tool-instructions`). Round 1 measured every outside block and its writer
(§3 F1-F7); round 2 read pi and agy's own loaders (F8, F9) and listed the outside units with their clashes against
fgOS rules (F10). Nothing is locked yet; no D-ID, because no point has held across two rounds with new evidence.

- **Settled by the agent (provisional, §3):** the parent-folder copy `~/projects/.claude/rules` stays out of scope
  (O6); units are cut only at the tool's own boundaries (O3); which persona loads an outside unit is an fgOS-owned
  map beside the text, an unmapped unit stays standing (O4). All three held through round 2; they become D-IDs
  in round 3 if nothing contradicts them.
- **New in round 2:** pi loads one file per folder (`AGENTS.md` before `CLAUDE.md`), whole, with no size cap; agy
  loads `AGENTS.md` cut at 24,000 B and stops at the repository root. So the AgentKit block reaches neither Codex
  nor agy, and reaches pi and Claude Code. "Loaded once per session" is now measured for every CLI except an omp
  re-check (O8).
- **Conflicts (O5):** five of the eight AgentKit units give a rule that an fgOS rule already owns differently
  (plan path, reports path, docs door, workflow order, commit trailer); the other three and MDView/GitNexus do not
  clash. Draft: hold all of them, exclude the five from every fgOS persona with a recorded reason, report-only.
- **Open, parked for the owner:** `q-ih7l4xeldo` (§3 O1, asked 2026-11-28, still open on 2026-11-30): may fgOS move
  a whole outside block, unchanged, out of the always-loaded files of a project it manages? It holds up only O1/O2
  (capture and drift); the store shape, the map and the measurement go on.

## 2. Mục tiêu & đề bài

Outside tools integrate with agent CLIs by writing instruction text into the files every agent reads at start:
AgentKit writes eight rule files into `.claude/rules/` and the same eight as the `AGENTKIT-OMP` block of
`AGENTS.md`, GitNexus writes its block into `AGENTS.md` and `CLAUDE.md`, MDView writes its block into `AGENTS.md`.
The Agent Context Engine (ACE) and the Agent Start Context composer (ASC) select fgOS's own rules by persona and
context, but by a settled decision they never touch outside text, so that text is always loaded, by every persona,
sometimes three times, and pushes `AGENTS.md` past what Codex reads. The owner wants one general way, not an
AgentKit patch: hold each outside tool's text as data (tool, version, digest, text unchanged), select what a given
persona and context loads through the same engine and compose door as the fgOS rules, survive the tool's installer
re-running (detect drift by digest, never overwrite silently), load the same text once per session, never edit
the tool's text, and show the before/after bytes and tokens per persona and per tool in the start table.

## 3. Vấn đề rõ / chưa rõ

### Facts (measured 2026-11-28 on main `20d29c47be`)

| # | Fact | Evidence |
|---|---|---|
| F1 | `AGENTS.md` is 54,833 B: hand-written head 1,746; MDView block 806; GitNexus block 2,902; fgOS projection block 32,423; AgentKit block 16,953. Codex reads 32 KiB (32,768 B). fgOS's own block plus the head is 34,169 B, so `AGENTS.md` stays over the limit even with no outside block. | `awk` byte count over the marker lines of `AGENTS.md` (lines 17-47, 49-92, 94-548, 550-915) |
| F2 | AgentKit's eight rules exist three times: `~/projects/.claude/rules/` (8 files, 16,867 B, 2026-10-17), the main checkout's `.claude/rules/` (gitignored, `.gitignore:64`, 2026-11-08) and the `AGENTKIT-OMP:engineer` block of `AGENTS.md`. The block is the same text with `/ak:` rewritten to `/ak-` (omp naming); the two folder copies differ in the same way. | `diff` of the three copies |
| F3 | Which copies a session loads: a Claude Code session in a linked worktree (this one) loads two (parent folder `.claude/rules` and the block through `CLAUDE.md` → `@AGENTS.md`); in the main checkout it loads three. An omp worker loads only `AGENTS.md`, not `.omp/rules/` (measured 2026-10-16). Codex reads `AGENTS.md` cut at 32 KiB, so the AgentKit block (after byte 37,877) never reaches Codex. pi and agy: not measured. | this session's own loaded context; `p-7eb9e65b` notes |
| F4 | Writers and what they allow. **GitNexus** (`gitnexus analyze`, `dist/cli/ai-context.js`): replaces the text between its own-line markers in `AGENTS.md` and `CLAUDE.md`, appends a new block when the markers are absent, has `--skip-agents-md` (writes neither file) and a `<!-- gitnexus:keep -->` marker (keeps a trimmed block, refreshes only the stats line). **AgentKit** (`ak kit install`, v3.0.0): chooses emitters with `--target`, has `--fresh` reset; no flag to send the rules elsewhere or skip the `AGENTS.md` block. **MDView**: `mdview doctor --fix` writes its block, `mdview uninstall` removes it; no other control seen. | `ak kit install --help`; `mdview --help`; GitNexus source |
| F5 | `AGENTS.md:17-18` carries `<!-- mdview:START -->` twice with one end marker; a tool that rewrites from the first start marker can swallow a line it does not own. Already reported 2026-11-25 in `p-7eb9e65b`. | `grep -n` on the markers |
| F6 | Prior art: ACE spec §1 and ASC spec §1 (decision row "fgOS-owned text only", owner 2026-11-22 17:15) keep outside text out of scope; ASC never edits rule text (owner approval `plans/261122-1946-agent-start-context/reports/owner-approval-ace-boundary.md` item 2). `p-7eb9e65b` (P2, proposed) asks for an ownership contract between fgOS and other installers plus a doctor duplicate report, and records two owner points: 2026-11-17 an open owner decision whether the 2026-10-06 rule "do not modify ak/ck files" still holds; 2026-11-25 the fix "touches only fgOS-owned surfaces, never AgentKit's installer or the global files". `core/skills/instruction-audit/scripts/instruction-audit.mjs` already detects duplicate instruction blocks. | files named |
| F7 | The fgOS block reaches `AGENTS.md` through packaging-distribution's setup projection calling ASC `compose` with the `agent-file` delivery (ASC spec §1, §3). A standing rule (no `when:`) is placed only there; every other start places only matched rules. | ASC spec §3 |
| F8 | **pi** (v1.3.0, `pi-coding-agent/dist/core/resource-loader.js` `loadProjectContextFiles`): loads the global agent dir's file, then walks from cwd up to `/`, taking **one** file per folder in the order `AGENTS.override.md`, `AGENTS.md`, `AGENTS.MD`, `CLAUDE.md`, `CLAUDE.MD`; a linked worktree nested inside the main checkout shadows the main copy. No size cap in the loader. Does not read `.claude/rules/`. On this machine no account dir and no ancestor (`~/projects`, `~`) holds such a file, so pi loads exactly the worktree's `AGENTS.md`, whole: every outside block once, AgentKit once. `--no-context-files` turns it off. | source lines 115-196 |
| F9 | **agy** (Antigravity CLI binary, its embedded docs): reads `GEMINI.md`, `AGENTS.md`, `.agents/rules/*.md`, `.agents/rules.json` from cwd up to the repository root (so a linked worktree never sees the main checkout's files), plus `~/.gemini/config/` (empty on every account here). Each rule file is cut at **24,000 B** on a line boundary; always-on rules share a 20,000-token budget, over-budget rules are demoted to a file reference. Does not read `CLAUDE.md` or `.claude/rules/`. So agy sees `AGENTS.md` bytes 1-24,000: the head, MDView and GitNexus blocks and the first ~18.5 KB of fgOS's block; the AgentKit block never reaches it. `.agents/rules/` is a per-rule door agy offers (frontmatter `trigger`), unused today (this repo's `.agents/` holds only `skills/`). | `strings` on `~/.local/bin/agy` |
| F10 | **Outside units on main** (`AGENTS.md` 55,294 B on 2026-11-30, grown 461 B since F1): MDView 1 unit (806 B), GitNexus 1 unit (2,902 B), AgentKit 8 units cut at its own `#` headings, matching its eight files: skill-domain-routing 3,878, primary-workflow 2,369, orchestration-protocol 2,162, process-management 2,020, skill-workflow-routing 1,879, development-rules 1,643, documentation-management 1,535, review-audit-self-decision 1,430. Clashes with fgOS rules are in O5. | `awk` over the AGENTKIT-OMP markers (lines 553-918) |

`authority: ` not yet located; run `fgos authority locate` once the store's shape is settled (§7).

### Points

| # | Point | State | Notes |
|---|---|---|---|
| O1 | **Moving outside text out of the always-loaded files.** Selection needs the text not to be in `AGENTS.md`/`CLAUDE.md`/project `.claude/rules` for every start. Something must move a whole marked block (unchanged) into the held store and leave the file without it. That reverses the ACE/ASC "fgOS-owned text only" scope and touches the 2026-10-06 "do not modify ak/ck files" rule (F6). | **owner question `q-ih7l4xeldo`** | Miu counter-point 1 and 2. The owner's row implies it; still a standing-constraint change, so asked. |
| O2 | **Installer fights back.** GitNexus re-appends a removed block on the next `analyze` unless `--skip-agents-md` is set (F4); AgentKit re-writes on every install; MDView on `doctor --fix`. So a capture is undone unless (a) a capture step runs after every outside write, idempotently, by digest, or (b) the tool is told not to write (only GitNexus has such a switch). | open, shapes after O1 | Draft: capture runs in `fgos setup` and in a check that reports "outside block reappeared, N bytes, run `fgos setup`"; GitNexus gets `--skip-agents-md` once its text is held. |
| O3 | **Unit size.** Whole block per tool, or the tool's own sub-units (AgentKit's block is eight concatenated files, each with its own `#` heading; `.claude/rules` holds them as eight files). | provisional (agent) | Cut only at boundaries the tool itself made (marker block, file written by the tool); never inside a text. Cutting AgentKit at its eight files is selection, not editing. Reversal trigger: a tool whose block has no own sub-boundary is held whole. |
| O4 | **Who decides which persona loads an outside unit.** | provisional (agent) | An fgOS-owned map (unit id → `when:` keys of ACE's registry), kept beside, never inside, the tool's text. Unmapped unit = standing, loaded whole, its size shown in the start table (row's "cannot be selected stays whole"). Reversal trigger: the owner wants tools to declare their own `when:`. |
| O5 | **Conflicts with fgOS rules.** | open, draft in notes | From F10, units that state a rule fgOS already owns differently: **primary-workflow** ("create or update a plan in `plans/`", "update docs" → fgOS plan contract and `convention-paths`, documentation write door); **orchestration-protocol** (reports at `{work_context}/plans/reports/` → `convention-paths`; its `kongming` escalation vs fgOS `dispatch decide`); **skill-workflow-routing** (brainstorm → plan → implement order → fgOS stage skills via `fgos-routing`); **documentation-management** ("update the smallest owning surface" → `fgos doc locate` write door); **development-rules** (commit "without AI references" vs the harness's co-author trailer; `/ak-preview`). No clash: skill-domain-routing, process-management, review-audit-self-decision, MDView, GitNexus (fgOS's `impact-analysis-capability-gate` already wraps GitNexus's rules). Draft: hold all ten units; the map excludes the five clashing ones from every fgOS persona, each with its reason; a project without fgOS personas keeps them standing; ACE's conflict check runs over outside units, report only. |
| O6 | **Parent folder `~/projects/.claude/rules`.** | provisional (agent) | Out of scope: it is machine-level and loaded for every project under `~/projects`, not a file of a project fgOS manages; touching it widens a trust boundary. The start table shows it as an unselectable outside source with its size. Reversal trigger: owner asks to manage the machine level too. |
| O7 | **Codex limit.** | settled as a fact (F1) | Holding outside text removes about 20.6 KB from `AGENTS.md`; still 34.2 KB, over 32 KiB. The rest is `p-yrhsr6wf7v` (load long fgOS rules by path). Acceptance here measures the outside part only. |
| O8 | **Readers per CLI.** | measured (F3, F8, F9) except omp | Claude Code: `CLAUDE.md` → `@AGENTS.md` + every `.claude/rules` from cwd up (2 copies in a worktree, 3 in main). Codex: `AGENTS.md` to 32 KiB. pi: `AGENTS.md` whole, once. agy: `AGENTS.md` to 24,000 B, once. omp: `AGENTS.md` only (measured 2026-10-16, re-check before the plan relies on it). Only Claude Code loads AgentKit twice or three times; the fix there is the `.claude/rules` copies, which O6 keeps out (parent) and O1 covers (project). |
| O9 | **Relation to `p-7eb9e65b`** (installer ownership contract, hooks in `settings.json`, doctor duplicates). | open | Instruction text is this discussion; hooks and `settings.json` stay in `p-7eb9e65b`. Propose to the secretary that `p-7eb9e65b` narrows to hooks once this settles. |

## 4. Quyết định đã chốt

| ID | Decision | Source | Date |
|---|---|---|---|

(none yet; D-IDs are minted only after a point holds for more than one round)

## 5. Q&A log

- **2026-11-28, Miu (opening):** the AgentKit problem is a problem of every outside tool that writes into
  `AGENTS.md`; five counter-points to test: selection versus capture, the installer fights back, not all of it is
  waste, where the triplication comes from, host limits. Kept as O1-O7.
- **2026-11-28, shaper round 1:** measured F1-F7. Answered counter-point 4 (three readers: parent folder, project
  folder, `AGENTS.md` block; worktrees miss the project copy) and counter-point 5 (fgOS's own block alone fills
  Codex's limit). Counter-point 2: only GitNexus offers a switch not to write. Parked O1 for the owner as `q-ih7l4xeldo`.
- **2026-11-30, shaper round 2:** read pi's loader source and agy's embedded docs (F8, F9) instead of paid runs;
  listed the ten outside units and their sizes (F10) and drafted O5 (five AgentKit units clash with fgOS rules).
  `q-ih7l4xeldo` still open; nothing changed in O1-O4, O6.

## 6. Thiết kế đã chốt {#design}

Not yet. Working shape for discussion (nothing settled):

```mermaid
flowchart LR
  T[Outside tool installer<br/>AgentKit / GitNexus / MDView] -->|writes marked block| F[AGENTS.md, CLAUDE.md,<br/>project .claude/rules]
  F -->|capture: whole unit, unchanged,<br/>tool, version, digest| S[Held outside units<br/>beside ACE's rule store]
  M[fgOS-owned map<br/>unit id → when:] --> E
  S --> E[ACE effective set]
  E --> C[ASC compose]
  C -->|standing units| A[AGENTS.md block]
  C -->|matched units| O[opening / prompt / hook]
  F -.->|block reappears| D[drift check by digest:<br/>report, re-capture]
```

## 7. Danh mục hạng mục / task {#tasks}

Not yet; filled once O1 and O2 settle.
