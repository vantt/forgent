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

Round 1 (2026-11-28, shaper `outside-tool-instructions`). Scouted the prior art and measured every outside block,
its writer, and which agent CLI reads which copy (§3 F1-F7). Nothing is locked yet.

- **Settled by the agent (provisional, §3):** the parent-folder copy `~/projects/.claude/rules` stays out of scope
  (machine-level, shared by every project under `~/projects`); units are cut only at the tool's own boundaries
  (its marker block, or a file it wrote), never inside its text; which persona loads an outside unit is an
  fgOS-owned map beside the text, an unmapped unit stays standing (loaded whole).
- **Key finding:** fgOS's own block in `AGENTS.md` is 32,423 B, already at Codex's 32 KiB limit alone. Holding the
  outside text does not bring `AGENTS.md` under the limit; that needs `p-yrhsr6wf7v` too (F1).
- **Open, parked for the owner:** `q-ih7l4xeldo` (§3 O1): may fgOS move a whole outside block, unchanged, out of
  the always-loaded files of a project it manages? This lifts the 2026-11-22 "fgOS-owned text only" scope of
  ACE/ASC and the 2026-10-06 rule "do not modify ak/ck files". Shaping of the store shape and the selection map
  continues meanwhile.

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

`authority: ` not yet located; run `fgos authority locate` once the store's shape is settled (§7).

### Points

| # | Point | State | Notes |
|---|---|---|---|
| O1 | **Moving outside text out of the always-loaded files.** Selection needs the text not to be in `AGENTS.md`/`CLAUDE.md`/project `.claude/rules` for every start. Something must move a whole marked block (unchanged) into the held store and leave the file without it. That reverses the ACE/ASC "fgOS-owned text only" scope and touches the 2026-10-06 "do not modify ak/ck files" rule (F6). | **owner question `q-ih7l4xeldo`** | Miu counter-point 1 and 2. The owner's row implies it; still a standing-constraint change, so asked. |
| O2 | **Installer fights back.** GitNexus re-appends a removed block on the next `analyze` unless `--skip-agents-md` is set (F4); AgentKit re-writes on every install; MDView on `doctor --fix`. So a capture is undone unless (a) a capture step runs after every outside write, idempotently, by digest, or (b) the tool is told not to write (only GitNexus has such a switch). | open, shapes after O1 | Draft: capture runs in `fgos setup` and in a check that reports "outside block reappeared, N bytes, run `fgos setup`"; GitNexus gets `--skip-agents-md` once its text is held. |
| O3 | **Unit size.** Whole block per tool, or the tool's own sub-units (AgentKit's block is eight concatenated files, each with its own `#` heading; `.claude/rules` holds them as eight files). | provisional (agent) | Cut only at boundaries the tool itself made (marker block, file written by the tool); never inside a text. Cutting AgentKit at its eight files is selection, not editing. Reversal trigger: a tool whose block has no own sub-boundary is held whole. |
| O4 | **Who decides which persona loads an outside unit.** | provisional (agent) | An fgOS-owned map (unit id → `when:` keys of ACE's registry), kept beside, never inside, the tool's text. Unmapped unit = standing, loaded whole, its size shown in the start table (row's "cannot be selected stays whole"). Reversal trigger: the owner wants tools to declare their own `when:`. |
| O5 | **Conflicts with fgOS laws** (AgentKit: plans path, `/ak-preview`, commit rules, docs rules vs fgOS's write door). | open | Draft: the map can exclude a unit for every fgOS persona (`when:` that matches nothing fgOS starts) with a recorded reason; ACE's conflict check runs over outside units too, report only. Needs the unit list first. |
| O6 | **Parent folder `~/projects/.claude/rules`.** | provisional (agent) | Out of scope: it is machine-level and loaded for every project under `~/projects`, not a file of a project fgOS manages; touching it widens a trust boundary. The start table shows it as an unselectable outside source with its size. Reversal trigger: owner asks to manage the machine level too. |
| O7 | **Codex limit.** | settled as a fact (F1) | Holding outside text removes about 20.6 KB from `AGENTS.md`; still 34.2 KB, over 32 KiB. The rest is `p-yrhsr6wf7v` (load long fgOS rules by path). Acceptance here measures the outside part only. |
| O8 | **pi and agy readers.** | open, agent measures | Needed so "loaded once per session" is proved per CLI, not assumed. |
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
