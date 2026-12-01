---
id: ds-2la64d7syu
title: "Outside tools write instructions into AGENTS.md: one general way to hold and load them"
status: settled
source:
  - p-pwk2jfpvqv
created: 2026-11-28
planner: head:planner-ds-2la64d7syu
host: fg-server2-jdp2bv
---

discussion: settled

> **Hand-off to the planner (settled 2026-12-01).**
> **Outcome:** every agent loads the right outside-tool text for its persona and context, as little as possible, and
> the same text at most once per session; outside text is held unchanged, labelled, and selected through ACE and ASC
> like fgOS's own rules (D1-D7).
> **Constraints:** never edit a tool's text or installer (D3); detection works for any tool, no adapter needed (D2);
> a tool's own switch is an optimisation only (D1); an unsure unit loads as a skill, never dropped (D6); labels apply
> on their own and show in the start table (D7).
> **Non-goals:** `~/projects/.claude/rules` (D10); `AGENTS.md` under Codex's 32 KiB (`p-yrhsr6wf7v`); hooks and
> `settings.json` (`p-7eb9e65b`, D11).
> **Acceptance:** §7, A1-A5 `[core]`, A6-A7 `[debt-ok]` (owner, 2026-12-01).
> **Authority:** `fgos authority locate` → `agent-context-engine` holds the units and labels (rule units, effective
> set), `agent-start-context` door `compose-start-text` selects and delivers them. No new component needed.
> **Open:** none. `q-ih7l4xeldo` answered A by the owner in the store (2026-12-01), acknowledged.
> **Sources:** `p-pwk2jfpvqv`; related `p-7eb9e65b`, `p-yrhsr6wf7v`.

## 1. Trạng thái hiện tại

Settled 2026-12-01 (round 4). The owner agreed the general shape (D1-D7) and the acceptance marks (§7). The
shaper's provisional points inside that frame became D8-D11 with the owner's agreement to the criteria and non-goals.
`q-ih7l4xeldo` is answered A in the store; nothing open. Outside this discussion: the main checkout still
carries the uncommitted GitNexus rewrite of `AGENTS.md` and `CLAUDE.md` (F11), for the secretary or supervisor.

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

Authority located 2026-12-01: `agent-context-engine` (units, labels) and `agent-start-context` door `compose-start-text` (selection, delivery).

### Points

| # | Point | State | Notes |
|---|---|---|---|
| O1 | **Moving outside text out of the always-loaded files.** Selection needs the text not to be in `AGENTS.md`/`CLAUDE.md`/project `.claude/rules` for every start. Something must move a whole marked block (unchanged) into the held store and leave the file without it. That reverses the ACE/ASC "fgOS-owned text only" scope and touches the 2026-10-06 "do not modify ak/ck files" rule (F6). | **settled (D1); `q-ih7l4xeldo` answered A** | Miu counter-point 1 and 2. The owner's row implies it; still a standing-constraint change, so asked. |
| O2 | **Installer fights back.** GitNexus re-appends a removed block on the next `analyze` unless `--skip-agents-md` is set (F4); AgentKit re-writes on every install; MDView on `doctor --fix`. So a capture is undone unless (a) a capture step runs after every outside write, idempotently, by digest, or (b) the tool is told not to write (only GitNexus has such a switch). | settled (D8) | `fgos setup` captures, relabels on a changed digest and rewrites the files without outside text; between setups a read-only check at session start and before land reports "outside text changed: tool, file, bytes, digest". A tool's own switch (GitNexus `--skip-agents-md`, AgentKit `--target`) is set where it exists, as an optimisation (D1). |
| O3 | **Unit size.** Whole block per tool, or the tool's own sub-units (AgentKit's block is eight concatenated files, each with its own `#` heading; `.claude/rules` holds them as eight files). | settled (D3) | Cut only at boundaries the tool itself made (marker block, file written by the tool); never inside a text. Cutting AgentKit at its eight files is selection, not editing. Reversal trigger: a tool whose block has no own sub-boundary is held whole. |
| O4 | **Who decides which persona loads an outside unit.** | settled (D4, D5, D7) | Replaced by the per-digest label written by an agent; an unsure unit loads as a skill (D6), not standing. |
| O5 | **Conflicts with fgOS rules.** | settled (D9) | From F10, units that state a rule fgOS already owns differently: **primary-workflow** ("create or update a plan in `plans/`", "update docs" → fgOS plan contract and `convention-paths`, documentation write door); **orchestration-protocol** (reports at `{work_context}/plans/reports/` → `convention-paths`; its `kongming` escalation vs fgOS `dispatch decide`); **skill-workflow-routing** (brainstorm → plan → implement order → fgOS stage skills via `fgos-routing`); **documentation-management** ("update the smallest owning surface" → `fgos doc locate` write door); **development-rules** (commit "without AI references" vs the harness's co-author trailer; `/ak-preview`). No clash: skill-domain-routing, process-management, review-audit-self-decision, MDView, GitNexus (fgOS's `impact-analysis-capability-gate` already wraps GitNexus's rules). Draft: hold all ten units; the map excludes the five clashing ones from every fgOS persona, each with its reason; a project without fgOS personas keeps them standing; ACE's conflict check runs over outside units, report only. |
| O6 | **Parent folder `~/projects/.claude/rules`.** | settled (D10) | Out of scope: it is machine-level and loaded for every project under `~/projects`, not a file of a project fgOS manages; touching it widens a trust boundary. The start table shows it as an unselectable outside source with its size. Reversal trigger: owner asks to manage the machine level too. |
| O7 | **Codex limit.** | settled as a fact (F1) | Holding outside text removes about 20.6 KB from `AGENTS.md`; still 34.2 KB, over 32 KiB. The rest is `p-yrhsr6wf7v` (load long fgOS rules by path). Acceptance here measures the outside part only. |
| O8 | **Readers per CLI.** | measured (F3, F8, F9) except omp | Claude Code: `CLAUDE.md` → `@AGENTS.md` + every `.claude/rules` from cwd up (2 copies in a worktree, 3 in main). Codex: `AGENTS.md` to 32 KiB. pi: `AGENTS.md` whole, once. agy: `AGENTS.md` to 24,000 B, once. omp: `AGENTS.md` only (measured 2026-10-16; not on PATH on 2026-12-01, F14). Only Claude Code loads AgentKit twice or three times; the fix there is the `.claude/rules` copies, which O6 keeps out (parent) and O1 covers (project). |
| O10 | **One adapter per tool?** (owner, 2026-12-01) | settled (D2): detection needs no adapter; adapter only for a tool quirk | Draft: yes, but thin, and mostly data: per tool, the paths it writes and its marker syntax (F11, F12), its own unit boundaries (O3), its own switches to write less (F13), how to read its version. One shared engine does capture, digest, selection and the start table; no per-tool selection logic. A tool with no adapter is reported as "unknown outside text, N bytes, loaded whole". For one big block doing many jobs, the lightest correct load is: unmapped or clashing units off for fgOS personas, a long narrow unit loaded by path (one line saying when to read it) rather than inline, which agy already does above its budget (F9) and `p-yrhsr6wf7v` proposes for fgOS's own rules. Detection does not depend on adapters: fgOS knows every file it renders (generated headers), so any other text in a path some CLI reads (B1 table) is outside text, known tool or not. An adapter earns code only for a tool-specific quirk, e.g. GitNexus rewrites its stats line on every `analyze`, so its digest must skip that line or every index run reads as an update. Three levers for goal 2, cheapest first: drop duplicates, select by persona, load long narrow units by path. Open with the owner: the default load for a unit fgOS cannot classify. |
| O9 | **Relation to `p-7eb9e65b`** (installer ownership contract, hooks in `settings.json`, doctor duplicates). | settled (D11) | Instruction text is this discussion; hooks and `settings.json` stay in `p-7eb9e65b`. Propose to the secretary that `p-7eb9e65b` narrows to hooks once this settles. |

## 4. Quyết định đã chốt

| ID | Decision | Source | Date |
|---|---|---|---|
| D1 | Outside text is moved out of the files a CLI reads whole (`AGENTS.md`, `CLAUDE.md`, project `.claude/rules`), unchanged, for every tool, known or not. A tool's own switch not to write is an optimisation, never the mechanism, since not every tool has one. | owner, §5 2026-12-01 ("đồng ý") | 2026-12-01 |
| D2 | Detection: any text in a file a CLI reads that fgOS did not render is outside text. No adapter is needed to detect it; an adapter exists only for a tool quirk (e.g. GitNexus's stats line skipped from its digest). | same | 2026-12-01 |
| D3 | Units are cut at the tool's own boundaries (marker block, file it wrote), else at its headings; never inside a text, never edited. Held with tool, version and digest. | same | 2026-12-01 |
| D4 | Each unit gets a label written by an agent, beside the text: job (one line), kind (always-on / how-to / reference / clash with fgOS rule X, found with ACE's duplicate and conflict search), tool dependency, and `when:` over ACE's key registry. Relabelled only when the digest changes. | same | 2026-12-01 |
| D5 | At start an outside unit is selected like an fgOS rule: its `when:` matches the live keys ASC fills, and the agent has the tool it depends on. | same | 2026-12-01 |
| D6 | A unit the label cannot place loads as a skill (one description line, read on demand); never always-on, never dropped. | same | 2026-12-01 |
| D7 | Labels apply on their own and show in the start table (per persona and tool, before/after bytes and tokens); the owner can override a label. | same | 2026-12-01 |
| D8 | `fgos setup` captures, relabels on a changed digest and rewrites the files without outside text; between setups a read-only check at session start and before land reports changed outside text (A6). | owner agreed A6 (debt-ok), 2026-12-01 | 2026-12-01 |
| D9 | Units that state a rule fgOS owns differently are labelled `clash` with the fgOS rule named and are not loaded for fgOS personas (A7); a project without fgOS personas keeps them selectable. | owner agreed A7 (debt-ok) | 2026-12-01 |
| D10 | The machine-level `~/projects/.claude/rules` stays out of scope; the start table shows it as an unselectable outside source with its size. | owner agreed non-goals | 2026-12-01 |
| D11 | Instruction text is this topic; hooks and `settings.json` stay in `p-7eb9e65b`, which the secretary may narrow accordingly. | same | 2026-12-01 |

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
- **2026-12-01, owner:** "không hiểu. không phải tool nào cũng như gitnexus hoặc agentkit. move-selection vẫn phải
  là một việc cần xử lý?" Shaper: yes. Framing B only works for tools that offer a switch not to write (GitNexus,
  AgentKit); MDView has none and an unknown tool may have none, so B cannot be the general way. Moving the text out
  stays the core step, because nothing can be selected while it sits in a file every CLI loads whole. Merged shape
  proposed: fgOS owns the files CLIs read; any text in them that fgOS did not render is outside text, whatever the
  tool (detection needs no adapter); it is moved out unchanged, held, and loaded by selection; a tool's own switch,
  where one exists, only stops the re-writing and is an optimisation, not the mechanism. C (always-on / skill / off)
  becomes the question of how a held unit loads, not a separate frame. Asked the owner to confirm this shape.
- **2026-12-01, owner:** "làm sao nhận diện khối text chuyển ra làm những việc gì và làm sao biết agent nào cần."
  Shaper draft (O4 and O10 rewritten around it): fgOS rules already carry `when:` over ACE's key registry
  (`packages/agent-context-engine/contracts/when-keys.v2.json`: domain, workType, workflow, stage, persona, role,
  sessionType, agentFamily, ...); outside text has none, so fgOS writes a label for it. (1) Cut: at the tool's own
  boundaries, else at its headings. (2) Label once per digest: an agent reads the unit and writes, beside the text,
  its job in one line, its kind (always-on rule / how-to / reference / clashes with fgOS rule X, found with ACE's
  existing duplicate and conflict search), the tool it depends on, and a `when:` over the registry keys. Re-labelled
  only when the digest changes. (3) Match at start: ASC already fills those keys from live data, so the outside unit
  is matched the same way as an fgOS rule; one extra mechanical signal is tool dependency (a GitNexus unit is useless
  to an agent without GitNexus tools). (4) Unsure: load as a skill (one description line, read on demand), never
  always-on, never dropped. Example from this session: a shaper, which never edits code, loaded GitNexus "MUST run
  impact before editing" and AgentKit's development-rules. Open: does a label apply on its own (reported in the start
  table) or does the owner review it first.
- **2026-12-01, owner:** "đồng ý" to the general shape; shaper recorded D1-D7 and drafted A1-A7.
- **2026-12-01, owner:** "ủa A1-A7 là gì chưa thấy nhắc tới." Shaper listed them in the chat with proposed marks
  (A1-A5 core, A6-A7 debt-ok) and the non-goals. **Owner: "đồng ý".** Discussion settled.
- **2026-12-01, owner, question store:** `q-ih7l4xeldo` answered **A. Move whole blocks, unchanged, re-capture**; matches D1 and D3. Acknowledged.

## 6. Thiết kế đã chốt {#design}

Shape settled by D1-D7; the store's location and owning component are for the planner (`fgos authority locate`).

```mermaid
flowchart LR
  T[Any outside tool<br/>writes text] --> F[Files a CLI reads<br/>AGENTS.md, CLAUDE.md, .claude/rules]
  F -->|not rendered by fgOS = outside text| X[cut at tool's own boundaries,<br/>held unchanged: tool, version, digest]
  X -->|digest new or changed| L[agent writes label:<br/>job, kind, tool dependency, when:]
  L --> E[ACE effective set<br/>beside fgOS rules]
  E --> C[ASC compose at start]
  C -->|when: matches + tool present| A[loaded inline]
  C -->|label unsure| K[loaded as a skill line]
  C -->|clash / no match| N[not loaded]
  C --> ST[start table: bytes, tokens,<br/>per persona and tool]
  F -.->|between setups| D[read-only check at session start / before land:<br/>outside text changed]
```

## 7. Danh mục hạng mục / task {#tasks}

Acceptance criteria (marked by the owner, 2026-12-01):

- **A1** `[core]` After `fgos setup`, no outside text remains in `AGENTS.md`, `CLAUDE.md` or the project's `.claude/rules`;
  every outside unit is held with tool, version and digest, and its held bytes equal what the tool wrote.
- **A2** `[core]` Re-running `gitnexus analyze`, `ak kit install` and `mdview doctor --fix`, then `fgos setup`: an unchanged
  unit keeps its label (no relabel); a changed unit is relabelled; both are reported.
- **A3** `[core]` A block from a tool fgOS has never seen, inserted by hand, is detected, held and labelled; when the label is
  unsure it loads as a skill line.
- **A4** `[core]` The start table shows, per persona and per tool, outside bytes and tokens before and after. A shaper start
  loads neither GitNexus's edit rules nor AgentKit's development-rules.
- **A5** `[core]` No CLI loads the same outside unit twice in one session (Claude Code in main and in a linked worktree).
- **A6** `[debt-ok]` Between setups, a read-only check at session start and before land reports changed outside text by tool,
  file, bytes and digest.
- **A7** `[debt-ok]` The five AgentKit units that clash with fgOS rules (O5) are labelled `clash` with the fgOS rule named and are
  not loaded for fgOS personas.

Non-goals: the parent folder `~/projects/.claude/rules` (D10); getting `AGENTS.md` under Codex's 32 KiB
(`p-yrhsr6wf7v`); hooks and `settings.json` (`p-7eb9e65b`); editing any tool's text or installer.

Tasks: left to the planner (`core/skills/_shared/plan-contract.md`).

## Miu counter-points (to test, not decisions)

1. **Selection or capture?** ASC never edits rule text. Selecting whole blocks per persona is safe; trimming inside a block is editing someone else's text. Only whole-block selection fits the existing rule.
2. **The installer fights back.** AgentKit's installer and `gitnexus analyze` rewrite their blocks every run. A capture that strips the block from AGENTS.md is undone on the next update, so the design needs a drift check by digest, or a place the tool is told to write instead (an own file, with AGENTS.md carrying only a pointer). Which of these do the tools allow? Needs reading, not guessing.
3. **Not all of it is waste.** Some AgentKit rules are generic; some conflict with fgOS rules (previews, MDView, plan paths). The selection needs to know which block applies to which persona, and conflicts need an owner, or the engine's conflict check (a narrower rule never overrides a law) must reach outside text too.
4. **Where does the triplication come from?** Three readers: the parent directory's `.claude/rules`, the project's, and the AGENTS.md block. Dropping two of three may be enough for AgentKit before any general mechanism exists. Measure which readers load which copy per agent CLI first.
5. **Host limits.** Codex reads at most 32 KiB of AGENTS.md; this file is 54 KB. A general mechanism should be judged by what it does for that limit.

