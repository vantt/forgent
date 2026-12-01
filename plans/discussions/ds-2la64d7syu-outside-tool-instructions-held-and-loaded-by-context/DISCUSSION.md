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

Round 3 (2026-12-01, shaper `outside-tool-instructions`). The owner reframed the topic (§5, 2026-12-01) and,
through Miu, asked for a closer-reading brief before choosing on `q-ih7l4xeldo`. The question stays open; nothing
is captured or moved. The brief is §3 "Closer-reading brief" (B1-B4); new facts are F11-F14.

- **The owner's two points:** (1) outside tools write instructions in many places; how to find them, isolate and
  hold them through ACE, and see when a tool updates them. (2) The most important goal: load the right text, the
  best fit, and as little as possible. Outside tools put one big block that does many jobs, so the approach is
  unclear; should each tool get its own adapter? Kept as O10 (adapter) and §2's first goal.
- **New in round 3:** the problem is live. On 2026-11-30 18:16 a `gitnexus analyze` rewrote the GitNexus block in
  `AGENTS.md` and wrote a second copy into `CLAUDE.md`, in the main checkout, uncommitted (F11). AgentKit writes
  per target to four places, not three: `.claude/rules`, `.omp/rules`, `.codex/AGENTS.md` and the `AGENTS.md` block
  (F12). The writers' own controls (AgentKit `--target`, `--exclude-skills`; GitNexus `--skip-agents-md`,
  `gitnexus:keep`) can stop many writes without fgOS editing any tool's file (F13).
- **Provisional, held through round 3 but not minted** (the owner reopened the framing): O3, O4, O6.
- **Open for the owner:** `q-ih7l4xeldo` (O1). The owner discusses next, from the brief.

## 2. Mục tiêu & đề bài

The owner's first goal (2026-12-01): every agent loads the right outside text, the best fit for its persona and
context, and as little of it as possible; everything else below serves that. Outside tools integrate with agent CLIs by writing instruction text into the files every agent reads at start:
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
| F11 | **An installer rewrite, live.** Main checkout, 2026-11-30 18:16:15 (same second as `.gitnexus/meta.json`): `AGENTS.md` and `CLAUDE.md` modified, uncommitted. The GitNexus block grew 2,902 → 3,574 B with new rules (graph first; `UNKNOWN` is not low risk); `CLAUDE.md` got a 3,574 B copy of the same block, which commit `40c667c835` (2026-10-17) had removed on purpose. Claude Code now reads that block twice in the main checkout (`CLAUDE.md` + `@AGENTS.md`). A dirty tracked file in main refuses other heads' lands (rule writes-to-main). `.claude/settings.json` is also modified there; owner unknown. | `git status`, `git diff`, `stat` in `/home/vantt/projects/forgent` |
| F12 | **Where AgentKit writes, per target (all gitignored):** `.claude/rules/` (8 files, 16,867 B; claude-code), `.omp/rules/` (8 files; omp, which does not read them, F3), `.omp/agents/` (16 agents), `.codex/AGENTS.md` (16,962 B, `ak-managed-rules-engineer` marker; Codex reads `$CODEX_HOME/AGENTS.md`, default `~/.codex`, so this copy is read only if `CODEX_HOME` points at the project's `.codex`), `.codex/agents/*.toml`, and the tracked `AGENTS.md` block (16,953 B). Skills: `.claude/skills/ak-*` (gitignored). GitNexus also writes `.claude/skills/gitnexus-*` (6, tracked). | `ls`, `git check-ignore`, `wc -c`; `src/runner/dispatch/llm-accounts.mjs:215` |
| F13 | **Writers' own controls.** AgentKit 3.0.0: `--target` picks the emitters (default `claude-code`), `--skills` and `--exclude-skills` pick skills, `ak kit refresh` removes stale generated files, `ak kit uninstall` removes a kit. GitNexus: `--skip-agents-md`, `<!-- gitnexus:keep -->`, `--index-only` (index without rewriting files). MDView: `doctor --fix` / `uninstall` only. | `ak kit install --help`; F4; the GitNexus block's own text |
| F14 | **omp re-check:** `omp` is not on PATH on this machine, so no re-read; the 2026-10-16 measurement (reads only `AGENTS.md`) stands, unconfirmed. | `command -v omp` |

### Closer-reading brief (round 3, for the owner)

**B1. Which files each agent CLI reads, and which copy reaches it** (bytes of outside text, main as of 2026-12-01):

| CLI | Reads | AgentKit (16.9 KB) | GitNexus (3.6 KB) | MDView (0.8 KB) |
|---|---|---|---|---|
| Claude Code, linked worktree | `CLAUDE.md` → `@AGENTS.md`; every `.claude/rules` from cwd up | 2× (parent folder + block) | 1×, or 2× if the worktree's `CLAUDE.md` carries the block | 1× |
| Claude Code, main checkout | same, plus the project's `.claude/rules` | 3× | 2× today (F11) | 1× |
| Codex | `AGENTS.md` up to 32 KiB | 0 (block starts at byte 39,013) | 1× | 1× |
| pi | one file per folder, `AGENTS.md` whole | 1× | 1× | 1× |
| agy | `AGENTS.md` up to 24,000 B | 0 | 1× | 1× |
| omp | `AGENTS.md` (F14) | 1× (block), not `.omp/rules` | 1× | 1× |

Every persona that gets a copy gets all of it, whatever its job. Only Claude Code gets duplicates.

**B2. What the move costs in the two standing rules, and whether dropping duplicates is enough for AgentKit.**
- *"fgOS-owned text only"* (ACE/ASC, owner 2026-11-22): today ACE/ASC never read outside text. The move makes them
  hold it as data (stored unchanged, with tool, version and digest) and select it. The other part of that rule,
  never edit rule text, can stay as it is: units are cut only at the tool's own boundaries (O3).
- *"Do not modify ak/ck files"* (2026-10-06; the owner's 2026-11-25 note: "touches only fgOS-owned surfaces, never
  AgentKit's installer or the global files"): the move takes AgentKit's block out of a file AgentKit wrote, and the
  next `ak kit install` puts it back (O2). There is a softer path (F13): change which targets AgentKit is installed
  with, so it stops writing the copies nobody reads or that are duplicates. That uses AgentKit's own switch and edits
  no AgentKit file.
- *Dropping duplicates alone, for AgentKit:* it fixes the extra copies but not goal 2. Measured effect: Claude Code
  in main goes from 3 copies to 1 (about −34 KB), in a worktree from 2 to 1 (about −17 KB); Codex, agy and pi do not
  change. One full 16.9 KB copy still loads for every persona, including the five units that state rules fgOS owns
  differently (O5). It also does not need the "fgOS-owned text only" rule lifted. So it is a safe first step, not the
  end state.

**B3. Codex 32 KiB against `AGENTS.md`:** `AGENTS.md` is 55,294 B committed (55,966 B dirty in main, F11). fgOS's
own block plus the head is 34,630 B, over 32,768 on its own. Codex today gets the head, MDView, GitNexus and most of
fgOS's block; it never gets AgentKit and loses fgOS's tail. Removing all outside text cuts about 21.3 KB and leaves
about 34.6 KB, still over. Getting under the limit needs `p-yrhsr6wf7v` (load long fgOS rules by path); this topic
only removes the outside part.

**B4. Between an installer rewrite and the next setup.** Measured case F11: the rewrite lands in the working tree
at once, every new session loads the new text (and any re-added duplicate) from that moment, and nothing reports it.
In the main checkout it also leaves tracked files dirty, which blocks other heads' lands until someone commits or
restores them. A digest check run only in `fgos setup` would see it only when setup runs next. To catch it sooner,
something has to run at session start or before land (a read-only check that reports "outside block changed: tool,
bytes, digest") or the tool has to be told not to write there (F13). Both are options, not choices; the owner
decides with O1/O2.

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
| O8 | **Readers per CLI.** | measured (F3, F8, F9) except omp | Claude Code: `CLAUDE.md` → `@AGENTS.md` + every `.claude/rules` from cwd up (2 copies in a worktree, 3 in main). Codex: `AGENTS.md` to 32 KiB. pi: `AGENTS.md` whole, once. agy: `AGENTS.md` to 24,000 B, once. omp: `AGENTS.md` only (measured 2026-10-16; not on PATH on 2026-12-01, F14). Only Claude Code loads AgentKit twice or three times; the fix there is the `.claude/rules` copies, which O6 keeps out (parent) and O1 covers (project). |
| O10 | **One adapter per tool?** (owner, 2026-12-01) | open, draft in notes | Draft: yes, but thin, and mostly data: per tool, the paths it writes and its marker syntax (F11, F12), its own unit boundaries (O3), its own switches to write less (F13), how to read its version. One shared engine does capture, digest, selection and the start table; no per-tool selection logic. A tool with no adapter is reported as "unknown outside text, N bytes, loaded whole". For one big block doing many jobs, the lightest correct load is: unmapped or clashing units off for fgOS personas, a long narrow unit loaded by path (one line saying when to read it) rather than inline, which agy already does above its budget (F9) and `p-yrhsr6wf7v` proposes for fgOS's own rules. Detection does not depend on adapters: fgOS knows every file it renders (generated headers), so any other text in a path some CLI reads (B1 table) is outside text, known tool or not. An adapter earns code only for a tool-specific quirk, e.g. GitNexus rewrites its stats line on every `analyze`, so its digest must skip that line or every index run reads as an update. Three levers for goal 2, cheapest first: drop duplicates, select by persona, load long narrow units by path. Open with the owner: the default load for a unit fgOS cannot classify. |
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
- **2026-12-01, owner (relayed by the supervisor, verbatim):** "các vấn đề cần thảo luận bao gồm: 1) các tool ngoài ghi
  instructions khắp nơi, làm sao nhận ra để cách ly và lưu trữ bằng ace và nhận ra nó có update để cập nhật. 2) đây là
  mục tiêu quan trọng nhất: load đúng, phù hợp nhất  và load nhẹ nhất . các tool ngoài thường nhét cả khối
  instruction lớn làm đủ các thứ việc khác nhau cùng lúc cho nên không rõ cách tiếp cận ra sao. liệu mỗi tool có nên
  làm một adapter để quản lý riêng."
- **2026-12-01 10:50, owner via Miu:** no choice yet on `q-ih7l4xeldo`; wants a closer discussion first; keep it
  open, capture or move nothing; asked for a brief on four points (readers per CLI; cost of lifting the two rules and
  whether dropping duplicates is enough for AgentKit; Codex 32 KiB; what happens between a rewrite and the next setup).
- **2026-12-01, shaper round 3:** measured F11-F14, wrote brief B1-B4, drafted O10 (thin adapter per tool, mostly
  data). Found the live GitNexus rewrite in the main checkout (F11).
- **2026-12-01, owner (directly, same two points):** shaper answered in the chat: detection by "not rendered by fgOS,
  in a path a CLI reads", digest per unit with volatile lines skipped, thin adapters, three load levers; asked the
  owner one question: the default load for an outside unit fgOS cannot classify (O10).
- **2026-12-01, owner:** "giải pháp có vẻ chưa tốt lắm." Shaper's own critique of the capture-and-select shape:
  it chases installers after they write, it grows a store, a map and adapters (RUL104), the persona map needs manual
  upkeep, and load-by-path depends on the agent choosing to read. Offered two other framings: (B) fgOS is the only
  writer of instruction files and tools are told not to write (their own switches), their text becomes source
  material; (C) split outside text by kind: a few always-on lines, how-to as on-demand skills (every CLI here loads
  skills by description), clashing doctrine off. Asked the owner what feels wrong. The default-load question is
  withdrawn until the frame is chosen.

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
