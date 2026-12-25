---
topic: how-to-use-herdr
date: 2026-07-15
based_on: [herdr@fc0f99a]
entries: [herdr:socket-api-control-surface, herdr:workspace-tab-pane-model, herdr:agent-detection-manifests, herdr:shipped-agent-skill-file, herdr:wait-primitives, herdr:native-agent-session-restore]
---

> **Re-read 2026-12-25** — re-verified against `herdr@fc0f99a5c54e` (was `a0678a3`); pin moved to `fc0f99a`. Entries still valid (no key removed/superseded). Changed since the first writing:
> - **Agent CLI rewritten (B3, appendix):** `herdr wait output|agent-status` is gone; use `herdr pane wait-output <pane> (--match|--regex)` and `herdr agent wait <target> [--until STATUS]…`; new `agent prompt [--wait]` and `agent send-keys`; `agent send` is gone. `agent start <name> --kind KIND --pane ID [-- args]` now **activates an existing shell pane** (never splits/creates; the old `--cwd/--workspace/--tab/--split -- <argv>` form is gone). Evidence: `herdr@fc0f99a5c54e:docs/next/website/src/content/docs/cli-reference.mdx#Agents`, `…/agent-automation.mdx#Agent identity and launch`, `src/cli/agent/bindings.rs#L259-L263`.
> - **Skill moved:** root `SKILL.md` → `skills/herdr/SKILL.md`, printed by `herdr --skill` (`src/main.rs#L450`, `#L712`); install is `npx skills add herdrdev/herdr --skill herdr -g` (owner `herdrdev`, no longer `ogulcancelik`). `agent-guide.md` is no longer advertised (`agent-skill.mdx`).
> - **Status authority has more sources (B1):** Hermes is no longer a lifecycle-authority agent; Codex hooks were dropped (session identity only, state from screen); new in-band OSC 7501 status and self-reported agents (`pane report-agent` with `--source`/`--seq`, resume argv after `--`). Evidence: `…/agents.mdx#Supported by Herdr`, `…/integrations.mdx#How Herdr uses integrations`, `…/add-herdr-support.mdx`.
> - **Resume table grew:** + Antigravity (`agy --conversation`), Grok (`grok --resume`), Qwen, Letta; Hermes now needs integration v5 (`integrations.mdx#L64`). Integration list adds `qwen`, `letta`, `grok`, `antigravity-cli`.
> - **Windows is GA, not beta:** stable binaries (`herdr-windows-x86_64.zip`), `herdr --remote`/saved machines support Windows (`install.mdx`, `windows-beta.mdx`, `persistence-remote.mdx`). Repo owner is now `herdrdev` (nix/mise paths).
> - **New surfaces:** saved SSH machines (`herdr machine …`, global `--machine <label-or-id>` prefix to route CLI/API to a remote server — `cli-reference.mdx#Saved SSH machines`); `herdr plugin update`; plugin `[[startup]]` hooks; `[server] headless_cols/rows`; array `keys.prefix`; `session-snapshots/` recovery; server ignores `SIGHUP`. Update keeps endpoint-generation-1 servers running (no forced restart) — see lesson `frozen-endpoint-generation-contract`.
> - **Gone/undocumented:** `--no-session` escape hatch (no longer in docs; only a test references it), pane graphics socket methods (`pane.graphics.*`), `agent.send`; preview channel is now tag-driven (not scheduled from master).
> - **Still true (re-read):** one status authority per pane; strict `blocked` with idle fallback (`src/detect/manifest.rs#L14`); priority-wins/first-seen detection (`manifest.rs#L431-L465`); `wait.rs` waits on `AgentStatus` Working/Blocked (`src/api/wait.rs#L212-L247`); `PLUGIN_HOOK_EVENT_KINDS` still contains `workspace.created` (`src/api/schema/events.rs#L286`) so B5 holds; no project-local config file or top-level `herdr layout` CLI (only `pane layout`; `layout.export/apply` stay socket-only).
> - **Not re-verified:** the `herdr-plugin-examples` cookbook claims in B5 (a separate repo, not part of this pin, left as written); `src/api/schema/*.rs` per-struct detail and the vendored-terminal-library question (a local hook blocks that path). Counts in the appendix tables were updated from the docs, not by enumerating every CLI binding.

# How to use herdr (deeply)

**Bottom line:** herdr is a Rust terminal multiplexer purpose-built for running and coordinating multiple AI coding agents at once — it is tmux-shaped (server + client, prefix keys, BSP splits) but adds an agent layer: it detects agent identity/status per pane, rolls that state up to tabs/workspaces, and exposes the *entire* thing — layout, panes, agents, waits — over a local JSON socket that the `herdr` CLI, official integrations, and any script or coding agent can drive. Install with `curl -fsSL https://herdr.dev/install.sh | sh`, then just run `herdr` from a project directory — it launches a background server and attaches a client, auto-creating a workspace. The single most important mental model: **workspace → tab → pane** is the org structure (like tmux session→window→pane), every pane may additionally carry an **agent identity + status** (`idle`/`working`/`blocked`/`done`/`unknown`), and literally everything the mouse/keyboard does in the TUI has a 1:1 CLI/socket equivalent — so a human and an AI agent can drive the exact same surface.

---

## 0. Install & first run

```bash
curl -fsSL https://herdr.dev/install.sh | sh          # Linux/macOS
brew install herdr                                     # Homebrew
mise use -g herdr                                      # mise
powershell -ExecutionPolicy Bypass -c "irm https://herdr.dev/install.ps1 | iex"   # Windows (GA; stable channel by default)
nix run github:herdrdev/herdr/v0.x.y                   # Nix (also: nix build, nix profile install)
```
Manual binaries: `herdr-linux-x86_64`, `herdr-linux-aarch64`, `herdr-macos-x86_64`, `herdr-macos-aarch64` (Windows: `herdr-windows-x86_64.zip` — keep the extracted directory together, it carries the ConPTY runtime) from GitHub releases. *(Re-read: was `.exe`, preview-only.)*

First run:
```bash
herdr                    # launch or attach to the default background session
```
No socket management needed. If no workspace exists yet, herdr creates one automatically from the launch directory. `herdr --default-config > ~/.config/herdr/config.toml` seeds a full commented config if you want to edit one.

**What gets created on disk:**
| Path | Purpose |
| --- | --- |
| `~/.config/herdr/config.toml` (Linux/macOS) · `%APPDATA%\herdr\config.toml` (Windows) | optional config |
| `~/.config/herdr/session.json` | snapshot-restore state (workspaces/tabs/panes/cwd/layout/focus); unreadable copies are preserved in `session-backups/`, up to 48 layout copies in `session-snapshots/` (new) |
| `~/.config/herdr/session-history.json` | opt-in pane screen-history replay (`[experimental] pane_history = true`) |
| `~/.config/herdr/plugins.json` | installed/linked plugin registry |
| `~/.config/herdr/herdr.sock` | default session's Unix socket (Windows: named pipe) |
| `~/.config/herdr/sessions/<name>/herdr.sock` | named-session sockets |
| `~/.config/herdr/agent-detection/<agent>.toml` | local override for a bundled/remote detection manifest |
| `~/.config/herdr/herdr.log`, `herdr-client.log`, `herdr-server.log` | rotating logs (`HERDR_LOG=herdr=debug` for more detail) |

Update: `herdr update` (installer-managed installs only — Homebrew/mise/Nix update through their own tools). Channels: `herdr channel show`, `herdr channel set preview`, `herdr channel set stable`. Direct installs (Windows included) now default to stable; existing Windows preview installs stay on preview until `herdr channel set stable`. Preview is built from `preview-*` tags, and stable promotes a published preview (lesson `preview-promotion-release-diff-gate`), not master on a schedule.

---

## 1. Mental model

**Hierarchy** (opaque, never-reused, never-retargeted IDs — always re-read them from JSON responses, never construct them):
```
workspace (w1)         — project-level container, rolls up agent state for the sidebar
  └─ tab (w1:t1)        — a layout inside the workspace (e.g. "agents", "logs", "server")
       └─ pane (w1:p1)  — a real terminal (BSP split tree: right/down)
            └─ agent    — optional identity+status Herdr assigns to what's running in the pane
```
A **pane** is just a terminal. An **agent** is a semantic layer herdr can attach to a pane's foreground process (via detection, an integration hook, or manual `pane report-agent`). `herdr agent ...` commands only work on panes with agent identity; `herdr pane ...` commands work on any pane. Closed IDs are dead forever; a pane moved cross-workspace gets a *new* public pane id (continue with `.result.move_result.pane.pane_id`).

**Agent status states** — five, and only five:
| State | Meaning |
| --- | --- |
| `blocked` | needs input/approval/decision |
| `working` | actively running |
| `done` | finished, **not yet seen** (background tab/workspace) |
| `idle` | finished/waiting, **seen** (foreground, or you already looked) |
| `unknown` | herdr can't confidently classify it |

`idle`/`done` are the *same* underlying finished state — the only difference is whether the tab/workspace was in the foreground when it finished. Focusing the pane/tab (or regaining outer-terminal focus) flips an existing `done` to `idle`; it never flips `idle` back to `done` retroactively — a *new* completion while unseen is what produces `done`. Rollups propagate `blocked`/`working` upward: pane → tab → workspace, so the sidebar shows which project needs attention without polling every pane by hand.

**Client/server**: herdr always runs a background server (owns panes/process state) plus one or more attached clients (render the UI). Detach with `ctrl+b q` — server and every agent keep running; `herdr` again reattaches. `herdr server stop` actually ends the session and kills its pane processes. ~~`herdr --no-session` single-process escape hatch~~ — no longer documented at `fc0f99a` (only a schema test still passes the flag); do not rely on it.

---

## Part A — Operator mastery (you, the human)

### A1. Layout control

herdr's layout is a **BSP (binary space partition) split tree** — every split is right/down, recursively.

Keyboard (prefix default `ctrl+b`):
| Action | Key |
| --- | --- |
| Split right / down | `prefix+v` / `prefix+minus` |
| Move between panes | `prefix+h/j/k/l` |
| Swap panes | `prefix+shift+h/j/k/l` |
| Zoom focused pane | `prefix+z` |
| Close pane | `prefix+x` |
| Resize mode | `prefix+r` |
| Copy mode | `prefix+[` |

Mouse (first-class, not a fallback): click panes/tabs/workspaces/agents to focus; **drag split borders** to resize; **right-click** for context menus including split/new-tab; **drag-select** text to copy (no `ctrl+c` needed); **double-click** a token to copy it; **ctrl-click** opens OSC-8/plain URL pane links (macOS: ctrl-click while mouse capture is on, or shift-cmd-click / `ui.mouse_capture = false` to bypass to terminal-native).

CLI/API equivalents (every mouse/keyboard layout action has one):
```bash
herdr pane split --current --direction right --ratio 0.333 [--cwd PATH] [--env K=V] [--focus|--no-focus]
herdr pane resize --direction left|right|up|down [--amount FLOAT] [--pane ID|--current]
herdr pane swap --direction left|right|up|down [--pane ID|--current]
herdr pane swap --source-pane ID --target-pane ID
herdr pane move <pane_id> --tab <tab_id> --split right|down [--target-pane ID] [--ratio FLOAT] [--focus|--no-focus]
herdr pane move <pane_id> --new-tab [--workspace ID] [--label TEXT] [--focus|--no-focus]
herdr pane move <pane_id> --new-workspace [--label TEXT] [--tab-label TEXT] [--focus|--no-focus]
herdr pane zoom [<pane_id>|--pane ID|--current] [--toggle|--on|--off]
herdr pane neighbor --direction left|right|up|down [--pane ID|--current]
herdr pane edges [--pane ID|--current]
herdr pane layout [--pane ID|--current]     # returns the tab's full BSP layout snapshot
```
Reason codes come back structured instead of needing string parsing: `pane.swap` → `no_neighbor`/`same_pane`/`not_found`/`cross_tab`; `pane.move` (same-tab) → `same_tab`; either into a zoomed tab → `zoomed_tab`; `pane.zoom` → `single_pane`/`already_zoomed`/`already_unzoomed`.

**Popup/overlay** (session-modal, not a tiled pane — no pane ID, doesn't export `HERDR_PANE_ID`):
```toml
[[keys.command]]
key = "prefix+alt+g"
type = "popup"          # popup | pane (zoomed, closes on exit) | shell (detached) | plugin_action
command = "lazygit"
width = "80%"           # number = cells, "N%" = percentage; omit for half-size default
height = "80%"
description = "run lazygit"
```
Plugin panes support the same idea programmatically: `herdr plugin pane open --plugin ID --entrypoint ID --placement overlay|popup|split|tab|zoomed [--width SIZE] [--height SIZE] [--workspace ID] [--target-pane PANE] [--direction right|down]`.

**Layout export/apply** — portable, declarative topology (not a live-process snapshot):
```bash
herdr layout export     # via socket: layout.export {"tab_id":"w1:t1"} → BSP tree of pane/split nodes
herdr layout apply      # via socket: layout.apply — recreates structure/labels/cwd/env/argv, NOT live PTYs/scrollback
```
(No dedicated top-level `herdr layout` CLI subcommand exists yet — these are raw socket methods `layout.export` / `layout.apply` / `layout.set_split_ratio`; drive them via `herdr api schema` + a socket client, or a plugin.)

### A2. Keybindings

The **prefix model**: press `ctrl+b` (default), release, then press the action key — one reserved chord instead of dozens, so herdr doesn't steal keys from shells/editors/tmux running inside it. `prefix+?` shows every active binding live.

**Five keys first**:
| Action | Key |
| --- | --- |
| New tab | `prefix+c` |
| Split right / down | `prefix+v` / `prefix+minus` |
| Move between panes | `prefix+h/j/k/l` |
| Workspace navigation | `prefix+w` |
| Detach | `prefix+q` |

Everything else (tab 1-9 jump `prefix+1..9`, rename tab `prefix+shift+t`, close tab `prefix+shift+x`, new workspace `prefix+shift+n`, goto picker `prefix+g`, toggle sidebar `prefix+b`) can stay on the mouse.

**Chord-safety** ("going prefix-free"): a direct (no-prefix) chord must survive OS → outer terminal → in-pane program. herdr mapped the defaults of Ghostty/iTerm2/Terminal.app/kitty/WezTerm/Alacritty/Warp/Windows Terminal/GNOME Terminal/Konsole plus GNOME/KDE globals and found **`ctrl+alt`** is the one modifier family left almost untouched everywhere — the safe default for direct bindings. Avoid `ctrl+alt+arrows` (GNOME/Ghostty/Konsole), `ctrl+alt+t` (Ubuntu/Fedora "launch terminal"), `ctrl+alt+l/a` (KDE lock/attention), `ctrl+alt+s/u` (Konsole), `ctrl+alt+f1..f12` (Linux VT switch).
```toml
[keys]
prefix = "ctrl+a"                                            # change the prefix itself
focus_pane_left = ["prefix+h", "ctrl+alt+h"]                  # array = multiple bindings for one action
switch_tab = "prefix+1..9"                                    # indexed jumps
```
`herdr config reset-keys` backs up `config.toml`, strips `[keys]`/`[[keys.command]]`, restores v2 defaults after restart/`reload-config`.

**Copy mode** (`prefix+[`): `h/j/k/l`, tmux-style `w/b/e`, `{`/`}`, PageUp/PageDown, `ctrl+b`/`ctrl+f`, `ctrl+u`/`ctrl+d` to move; `/`/`?` search (case-insensitive unless query has uppercase), `n`/`N` repeat; `v`/Space select, `y`/Enter copy, `q`/Esc cancel. Output stays live during copy mode — it isn't paused.

### A3. Remote & persistence

Two distinct remote paths — pick by what you need:

| Path | What happens | Use when |
| --- | --- | --- |
| `ssh you@server` then `herdr` | herdr runs *entirely* remote (server + client) — tmux-style | already in an SSH shell, phone SSH client, simplest setup |
| `herdr --remote workbox` | local herdr is a **thin client**: SSHes in, starts/attaches remote server, streams UI back | want local desktop features bridged (image clipboard paste), local muscle-memory keybindings |

```bash
herdr --remote workbox                       # SSH config host alias
herdr --remote ssh://you@server:2222          # explicit target
herdr --remote workbox --remote-keybindings server   # use remote config's keys instead of local snapshot-at-attach
herdr --remote workbox --session agents       # attach a named session on the remote host
herdr --remote workbox --handoff              # opt into experimental live handoff instead of restart/stop
```
`--remote` now supports Linux/macOS/Windows local clients and Linux/macOS (x86_64/aarch64) or Windows x86_64 hosts (Windows ARM64 best-effort); it checks remote PATH/Homebrew/mise/Nix locations for a matching `herdr`, prompts to install to `~/.local/bin/herdr` interactively (fails non-interactively instead of modifying the host). `HERDR_REMOTE_BINARY=path` forces a local/custom binary for install. Passphrase keys in non-interactive contexts: `ssh-add` first. `[remote] manage_ssh_config = false` disables herdr's private temp SSH config + control-socket connection reuse in favor of plain `ssh`.

**Saved SSH machines** *(new since first writing)* — keep Local plus several remotes in one window: `herdr machine list|add <ssh-host> [--label T]|rename|enable|disable|remove|status|reconnect`. Route any CLI/API command to a saved machine with the global prefix `herdr --machine <label-or-id> agent list` (IDs and agent names are per server; `--current` cannot refer to your local pane; not combinable with `--session`/`--remote`). The bridge never installs/starts/restarts a server (`cli-reference.mdx#Saved SSH machines`, `connecting-machines.mdx`).

**Detach/reattach** (works locally and over either remote path): `ctrl+b q` detaches; run `herdr` again to reattach — server and every agent process keep running the whole time. `herdr server stop` (or `herdr session stop <name>`) actually ends the session and kills pane processes; the server now ignores `SIGHUP` (use `SIGTERM`/`server stop`).

**Session survival across restart** — the state-path table that matters:
| Case | Processes keep running | Layout returns | Recent screen returns | Agent conversation resumes |
| --- | --- | --- | --- | --- |
| Detach/reattach | Yes | Yes | Yes (live terminal) | Yes (process never stopped) |
| Server restart | No | Yes (`session.json`) | Only with pane screen history | Only with native agent session restore |
| Update, no `--handoff` | endpoint-generation-1 servers keep running; client updates immediately, new server-side actions wait for a server restart | Yes after restart | only with pane history | only with native resume |
| Update `--handoff` | best-effort | Yes | Yes if handoff succeeds | Yes if handoff succeeds |

**Named sessions** — fully separate runtime namespaces (own panes/tabs/workspaces/sockets/state, shared config file):
```bash
herdr session list [--json]
herdr session attach <name>
herdr session stop <name> [--json]
herdr session delete <name> [--json]
```

**Thin client / bridges** (no full herdr UI needed):
```bash
herdr agent attach reviewer [--takeover]           # direct-attach one agent terminal (ctrl+b q detaches, ctrl+b ctrl+b sends literal ctrl+b)
herdr terminal attach <terminal_id> [--takeover]
herdr terminal session observe <target> [--cols N] [--rows N]   # read-only; newline-delimited JSON terminal.frame (base64 ANSI) + terminal.closed
herdr terminal session control <target> [--takeover] [--cols N] [--rows N]  # writable; reads terminal.input/resize/scroll/release on stdin
```

**Clipboard bridge**: only `herdr --remote` (thin-client mode) can bridge local desktop clipboard (e.g. image paste → remote temp file + path paste); SSH-then-`herdr` cannot reach your local desktop clipboard beyond normal terminal text paste. Remote clipboard image bridging is Unix/macOS-only.

### A4. Config

Location: `~/.config/herdr/config.toml` (Linux/macOS) or `%APPDATA%\herdr\config.toml` (Windows). Fully optional — herdr runs with defaults. `herdr --default-config` prints the full commented default; `herdr --default-config > ~/.config/herdr/config.toml` seeds a starting file. `herdr server reload-config` (or the in-app global menu "reload config") applies most settings live without restarting panes; a few are startup-only.

Settings you'll actually touch:
```toml
onboarding = false                       # skip first-run setup flow

[terminal]
default_shell = "nu"                     # executable name/path for new interactive panes (else $SHELL / /bin/sh / PowerShell)
shell_mode = "auto"                      # auto | login | non_login — macOS auto = login shell for PATH setup
new_cwd = "follow"                       # follow | home | current | fixed path — new pane/tab/workspace cwd policy

[worktrees]
directory = "~/.herdr/worktrees"         # root for git worktree checkouts; layout is <directory>/<repo>/<branch-slug>

[theme]
name = "catppuccin"
auto_switch = true                       # follow host terminal light/dark reports
light_name = "catppuccin-latte"
dark_name = "catppuccin"

[ui.sidebar.agents]                      # per-row token layout for the Agent panel — see A-note below
rows = [["state_icon","workspace","tab"], ["agent"]]
row_gap = 0

[ui.toast]
delivery = "herdr"                       # herdr | terminal | system | off
delay_seconds = 1

[session]
resume_agents_on_restore = true          # native agent session resume after server restart (see B1)

[experimental]
pane_history = false                     # replay recent pane screen contents across a full restart — off by default: can contain secrets/tokens
kitty_graphics = false                   # image rendering for attached local clients
```
Safe-fallback behavior: **any invalid config value falls back to a safe default plus a startup warning** — a bad config never blocks startup.

Sidebar row tokens (Agent panel): `state_icon`, `state_text`, `workspace`, `tab`, `pane`, `agent`, `terminal_title`, `terminal_title_stripped`, `$name` (custom token, set via `pane report-metadata --token name=value`). Space panel tokens: `state_icon`, `state_text`, `workspace`, `branch`, `git_status`, `$name`. Override per-agent with `[ui.sidebar.agents.rows_by_agent]` keyed by canonical agent id (`claude`, `codex`, `pi`, …) — an override *replaces* `rows`, it doesn't extend it.

Full canonical key/type/default/allowed-value table: `herdr --default-config` or the generated config reference (all keys, filterable) — too large to duplicate here faithfully.

### A5. Everyday workflows

**Running agents in panes** — just run the executable, herdr detects it:
```bash
herdr                    # launch/attach
claude                   # or codex, pi, opencode, omp, ... — herdr auto-detects and tracks status
```
The sidebar shows `working`/`blocked`/`done`/`idle` across every workspace — that's the core workflow: start several agents in parallel, glance at the sidebar for which one needs a decision vs. which is still running vs. ready to review.

**Worktrees as workspaces** — a Git worktree checkout is a first-class herdr workspace with provenance, grouped under its parent repo workspace:
```bash
herdr worktree create [--workspace ID | --cwd PATH] [--branch NAME] [--base REF] [--path PATH] [--label TEXT] [--focus|--no-focus] [--json]
herdr worktree open   [--workspace ID | --cwd PATH] (--path PATH | --branch NAME) [--label TEXT] [--focus|--no-focus] [--json]
herdr worktree list   [--workspace ID | --cwd PATH] [--json]
herdr worktree remove --workspace ID [--force] [--json]
```
`worktree create` checks out an existing local branch if `--branch` already exists, else creates it from `--base`/`HEAD`; default path is `<worktrees.directory>/<repo>/<branch-slug>`. `worktree remove` runs `git worktree remove` (never deletes the branch); use `--force` when Git refuses a dirty checkout. **`workspace close` only closes herdr state — it never deletes files or branches.** Deleting a checkout is the explicit, separate `worktree remove` action.

**Troubleshooting quick hits**:
```bash
herdr -V && herdr status              # version + client/server/protocol compatibility
herdr server stop && herdr            # updated binary but old server still running → force new server
HERDR_LOG=herdr=debug herdr           # verbose logs at ~/.config/herdr/herdr*.log
```
Enter/Tab/Backspace double-firing → outdated outer terminal (fix: kitty ≥0.33.0, foot ≥1.20.0, Alacritty ≥0.15.0 — Kitty keyboard protocol release-byte bug). Alt+Left/Right showing `;3D`/`;3C` → add zsh `bindkey` for modified-arrow word nav, or map in `kitty.conf`; herdr deliberately doesn't rewrite these since apps may want raw Alt+arrows.

---

## Part B — Agent-driving mastery

### B1. How herdr understands agent types

Several sources can feed pane state (screen manifest, lifecycle hook/plugin, self-report, and the in-band OSC 7501 program status added since the first writing — it takes over the pane while active and resets process detection), and **each pane still has exactly one status authority at a time**:

1. **Screen-manifest detection** (`src/detect/`) — a TOML rule engine reads the pane's *live bottom-of-buffer* text (never scrolled viewport, never scrollback) on a period and matches AND/OR gates of `contains`/`regex`/`line_regex`/OSC title/progress evidence against per-agent manifests (22 bundled `.toml` files at `fc0f99a`, was 19) to classify `idle`/`working`/`blocked`. Manifests hot-reload from `herdr.dev/agent-detection/index.toml` without a restart; precedence is **local override (`~/.config/herdr/agent-detection/<agent>.toml`) > newer of {cached remote, bundled binary manifest}**.
2. **Lifecycle hook/plugin authority** — an installed official integration reports state directly over the socket. When one is installed *and actively reporting* for a pane, it becomes authoritative for `idle`/`working`/`blocked` and screen-manifest fallback is **disabled** for that pane (avoids two competing truths).

| Authority type | Agents | Effect |
| --- | --- | --- |
| Lifecycle authority (state + session) | Pi, OMP, Kimi Code CLI, OpenCode, Kilo Code CLI, MastraCode | hook/plugin reports author `idle`/`working`/`blocked` directly (Hermes moved out of this row at `fc0f99a`) |
| Session identity only | Claude Code, Codex (turn hooks dropped, `287da807`), GitHub Copilot CLI, Devin CLI, Droid, Qoder CLI, Cursor Agent CLI, Hermes, Qwen Code, Letta Code, Grok CLI, Antigravity CLI | state stays on screen-manifest detection (hooks don't cover every lifecycle transition — permission cancels, interrupts) |
| Detection only, no integration | Amp, Kiro CLI, Maki (also: Gemini CLI, Cline — less thoroughly tested) | screen manifest only |
| Self-reporting (agent supports herdr) | Command Code, Crush, Kiro CLI, Muse Code, Prime Agent, or any agent calling `pane report-agent` / OSC 7501 | the agent's own reports decide state; see `add-herdr-support.mdx` |

**`blocked` is deliberately strict**: only fires on a known visible approval/question/permission screen match; unmatched known-agent screens fall back to `idle` (`default_known_agent_idle_fallback` in explain output) rather than guessing blocked.

**Sandbox/VM escape hatch**: `HERDR_AGENT=<agent> fence -- claude` tells herdr which manifest to use when a wrapper (VM, Bubblewrap, `fence`) hides the real process from host `/proc`. Scope it to the one foreground process — don't export it globally.

**Debug detection**:
```bash
herdr agent read <target> --source detection --format text     # exact bottom-buffer snapshot detection sees
herdr agent explain <target> [--json|--verbose]                 # live: agent, state, manifest source/version, matched rule + evidence, fallback/skip reasons
herdr agent explain --file screen.txt --agent codex --json       # explain a saved fixture offline
herdr server agent-manifests [--json]                            # active manifest sources + remote-update diagnostics
herdr server update-agent-manifests [--json]                     # fetch + reload immediately
herdr server reload-agent-manifests                              # reload after editing a local override
```

**Integrations** — install per agent to get hook/plugin reporting instead of detection-only:
```bash
herdr integration install {pi|omp|claude|codex|copilot|devin|droid|kimi|opencode|kilo|hermes|qodercli|qwen|letta|cursor|mastracode|antigravity-cli|grok}
herdr integration uninstall <same-list>
herdr integration status [--outdated-only]
```

**Native session resume** — after a full server restart, herdr relaunches the agent's own resume command instead of a plain shell, if a current-enough integration reported a native session reference:
| Agent | Min integration version | Resume command |
| --- | --- | --- |
| Pi | 2 | `pi --session <path-or-id>` |
| OMP | 3 | `omp --resume=<path-or-id>` |
| Claude Code | 6 | `claude --resume <id>` |
| Codex | 5 | `codex resume <id>` |
| Cursor Agent CLI | 1 | `cursor-agent --resume <id>` |
| GitHub Copilot CLI | 2 | `copilot --resume=<id>` |
| Devin CLI | 2 | `devin --resume <id>` |
| Droid | 2 | `droid --resume <id>` |
| Kimi Code CLI | 3 | `kimi --session <id>` |
| Qoder CLI | 2 | `qodercli --resume <id>` |
| OpenCode | 5 | `opencode --session <id>` |
| Kilo Code CLI | 1 | `kilo --session <id>` |
| Hermes Agent | 5 | `hermes --resume <id>` |
| MastraCode | 1 | `mastracode --thread <id>` |
| Antigravity CLI | 1 | `agy --conversation <id>` |
| Grok CLI | 2 | `grok --resume <id>` |
| Qwen Code | 1 | `qwen --resume <id>` |
| Letta Code | 1 | `letta --conversation <id>` (or `default --agent <agent-id>`) |

An agent that reports its *own* resume command (args after `--` in `pane report-agent`; plain command name on `PATH`, no apostrophes) is also restored. Toggle: `[session] resume_agents_on_restore = false`. `herdr integration status` shows installed versions; reinstall to upgrade.

**Custom/manual reporting** (for agents with no integration, or your own hooks):
```bash
herdr pane report-agent <pane_id> --source ID --agent LABEL --state idle|working|blocked|unknown [--message TEXT] [--seq N] [--agent-session-id ID] [--agent-session-path PATH] [-- RESUME_COMMAND...]
herdr pane report-agent-session <pane_id> --source ID --agent LABEL [--seq N] [--agent-session-id ID] [--agent-session-path PATH] [--session-start-source SOURCE] [-- RESUME_COMMAND...]
herdr pane release-agent <pane_id> --source ID --agent LABEL [--seq N]
herdr pane report-metadata <pane_id> --source ID [--agent LABEL] [--applies-to-source ID] [--title TEXT|--clear-title] [--display-agent TEXT|--clear-display-agent] [--state-label STATUS=TEXT] [--clear-state-labels] [--token NAME=VALUE] [--clear-token NAME] [--seq N] [--ttl-ms N]
```
`--seq` must strictly increase per source; a report not higher than the last accepted one is ignored (the `herdr:` source prefix is reserved). `report-agent` sets *semantic* state (drives waits/notifications/rollups). `report-metadata` is *display-only* (title, display name, per-state labels, `$name` tokens) and never overrides lifecycle authority — use it for cosmetic hooks that sit next to an existing integration.

### B2. The socket API

**Transport**: newline-delimited JSON over a local Unix domain socket (Windows: named pipe). One request per line; response echoes the same `id`.
```json
{"id":"req_1","method":"ping","params":{}}
{"id":"req_1","result":{"type":"pong"}}
```
Resolution order for which socket: (1) explicit CLI `--session <name>`, (2) `HERDR_SOCKET_PATH`, (3) `HERDR_SESSION=<name>`, (4) default session socket. Errors: `{"id":..., "error":{"code":"not_found","message":"..."}}`.

**Method surface by area** (dot notation — the same surface the CLI, integrations, and third-party clients all use):
| Area | Methods |
| --- | --- |
| Server | `ping`, `server.stop`, `server.reload_config`, `server.agent_manifests`, `server.reload_agent_manifests` |
| Notification | `notification.show` |
| Client | `client.window_title.set`, `client.window_title.clear` |
| Session | `session.snapshot` |
| Workspace | `workspace.create`, `.list`, `.get`, `.focus`, `.rename`, `.move`, `.move_block`, `.report_metadata`, `.close` |
| Worktree | `worktree.list`, `.create`, `.open`, `.remove` |
| Tab | `tab.create`, `.list`, `.get`, `.focus`, `.rename`, `.move`, `.close` |
| Pane | `pane.split`, `.swap`, `.move`, `.zoom`, `.layout`, `.process_info`, `.neighbor`, `.edges`, `.focus_direction`, `.resize`, `.list`, `.current`, `.get`, `.rename`, `.send_text`, `.send_keys`, `.send_input`, `.read`, `.report_agent`, `.report_agent_session`, `.report_metadata`, `.clear_agent_authority`, `.release_agent`, `.close`, `.wait_for_output` |
| Popup | `popup.close` |
| Layout | `layout.export`, `.apply`, `.set_split_ratio` |
| Agent | `agent.list`, `.get`, `.read`, `.explain`, `.send_keys`, `.prompt`, `.wait`, `.rename`, `.focus`, `.start`, `.view.set`, `.view.clear` |
| Events | `events.subscribe`, `.wait` |
| Integrations | `integration.install`, `.uninstall` |
| Plugins | `plugin.link`, `.list`, `.unlink`, `.enable`, `.disable`, `.action.list`, `.action.invoke`, `.log.list`, `.pane.open`, `.pane.focus`, `.pane.close` |

`agent.wait` is server-owned and event-driven and pins the resolved pane occupant (a replacement agent cannot satisfy it); `agent.prompt` takes an optional `wait {until, timeout_ms}` so submit+wait is one request. `herdr api schema` (short summary) / `herdr api schema --json` (full JSON Schema of requests/responses/errors/events, generated via `schemars` from Rust wire types — self-describing, not hand-maintained) / `herdr api schema --output PATH`.

**Bootstrap pattern** for stateful clients:
```bash
herdr api snapshot     # CLI wrapper for session.snapshot — one-time bootstrap, NOT a subscription
```
`session.snapshot` returns version/protocol metadata, focused ids, and full workspace/tab/pane/agent/layout records. After reading it once, subscribe to events and update your local cache incrementally — call `session.snapshot` again only after reconnecting or if the cache may be stale.
```json
{"id":"sub_1","method":"events.subscribe","params":{"subscriptions":[
  {"type":"pane.agent_status_changed","pane_id":"w1:p1","agent_status":"blocked"}
]}}
```
Event families: workspace (`workspace.created/.updated/.metadata_updated/.renamed/.moved/.closed/.focused`), tab (`.created/.closed/.focused/.renamed/.moved`), pane (`.created/.updated/.closed/.focused/.moved/.exited/.agent_detected/.output_matched/.agent_status_changed/.scroll_changed`), layout (`.updated`), worktree (`.created/.opened/.removed`); workspace also gained `.reordered` at `fc0f99a`.

### B3. Driving herdr from an agent via CLI

**Gate**: only act if inside a herdr-managed pane —
```bash
test "${HERDR_ENV:-}" = 1   # if this fails: say you're not running inside Herdr, and stop
```
Injected context (per managed pane): `HERDR_SOCKET_PATH`, `HERDR_ENV=1`, `HERDR_WORKSPACE_ID`, `HERDR_TAB_ID`, `HERDR_PANE_ID`. Prefer `--current` on pane commands rather than an omitted target (which falls back to the *UI-focused* pane, possibly someone else's).

Install the shipped agent-facing contract into any coding agent that supports reusable skills:
```bash
npx skills add herdrdev/herdr --skill herdr -g   # -g installs globally; omit for project-only
herdr --skill                                      # print the release-matched copy bundled in the binary
```
(Source of truth / manual fallback: `skills/herdr/SKILL.md`; the old root `SKILL.md` is gone — if you installed it from the root, rerun the add command once instead of `skills update`.) The skill now tells the agent to learn syntax from the installed binary (`herdr --help`, then run a command group without a subcommand, e.g. `herdr agent`). `herdr.dev/agent-guide.md` is no longer advertised from CLI help/docs.

**Split a sibling pane without stealing focus, run something, read it back**:
```bash
herdr pane split --current --direction right --no-focus   # read result.pane.pane_id from the JSON response — never guess it
herdr pane rename <returned-pane-id> "reviewer"
herdr pane run <returned-pane-id> "just test"              # submits text + Enter atomically (prefer over send-text + send-keys Enter)
herdr pane wait-output <returned-pane-id> --match "test result" --timeout 120000
herdr pane read <returned-pane-id> --source recent-unwrapped --lines 120
```
Read `--source` options: `visible` (current viewport, UI feedback loops), `recent` (scrollback, soft-wrapped), `recent-unwrapped` (scrollback, unwrapped — best for logs/transcripts), `detection` (bottom-buffer snapshot, agent-detection debugging). `--format ansi` when color/styling is evidence, else `text`.

**Start and coordinate an actual agent** (interactive TUI, not a one-shot prompt-as-argv):
```bash
herdr pane split --current --direction right --cwd "$PWD" --no-focus   # layout is created separately; read .result.pane.pane_id
herdr agent start reviewer --kind codex --pane <returned-pane-id> [-- <native agent args>]
herdr agent prompt reviewer "Review the current diff and report only actionable findings." --wait --timeout 120000
herdr agent read reviewer --source recent-unwrapped --lines 120
```
*(Re-read: the first-writing recipe — `pane run "codex"` then `wait agent-status` — and the `agent start <name> [--cwd/--workspace/--tab/--split] -- <argv>` form no longer exist.)*

`agent start` argument breakdown: `<name>` is your own label, must match `[a-z][a-z0-9_-]{0,31}` and be unique among live agents (cleared when the agent exits/is released); `--kind` picks a supported agent and its canonical executable (`pi claude codex gemini cursor devin agy cline omp mastracode opencode copilot kimi kiro droid amp grok hermes kilo qodercli qwen letta maki muse`); `--pane ID` must be an **available shell pane** (interactive shell in the foreground, nothing else running); everything after `--` goes unchanged to the executable. It returns only once the agent owns the same terminal and is ready for input; if detection says `blocked` during startup it returns `agent_not_ready` (the name stays usable for `agent read`/`agent send-keys`). A manually launched agent is auto-detected and addressed by pane ID (`herdr agent rename <pane> reviewer` to name it).

`agent prompt` submits text plus encoded Enter in one ordered write honoring bracketed paste, even while the agent is `working`; if the agent is already `blocked` it returns `agent_blocked` without typing (use `agent send-keys <target> esc|enter|…` deliberately). `--wait` needs observed `working`/`blocked` activity within 5 s, else `agent_prompt_stalled` — which does **not** prove nothing was sent: read the agent before retrying. `--until STATUS` is only for state-specific waits (e.g. `agent wait reviewer --until blocked`).

`herdr pane ...` vs `herdr agent ...`: use `pane` for ordinary terminals/servers/tests/shells (`pane split` + `pane run` for `cargo test`, not `agent start`); use `agent` when Herdr must validate agent identity or lifecycle. Agent targets accept a unique live name or the hosting pane ID — not terminal IDs or bare kind labels.

**`pane wait-output` vs `agent wait`** — the two first-class wait primitives (the old top-level `herdr wait …` group no longer exists):
```bash
herdr pane wait-output <pane_id> (--match <text> | --regex <pattern>) [--source visible|recent|recent-unwrapped] [--lines N] [--timeout MS] [--raw]
herdr agent wait <target> [--until idle|working|blocked|done|unknown]… [--timeout MS]
```
`wait-output` checks the snapshot immediately (existing output matches; default source `recent`, latest 80 rendered rows), then polls; `agent wait` is event-driven and pinned to the current occupant. With no `--timeout` both wait indefinitely; a timeout/server error prints JSON to stderr and exits `1` (invalid syntax: `2`). `idle` and `done` both mean ready for input (CLI/API: `done` = finished, not yet marked seen; `focus` marks seen, reads do not). Use `pane wait-output` for generic command/server completion, `agent wait` for coding-agent lifecycle. Antigravity and Grok count as idle at their prompt even with background tasks running. **Always inspect before waiting** — read current output/state first, then wait for the *next* transition, since a wait can't retroactively see something that already happened.

**Coordinating multiple agents** (wait-on-each-other): have agent A finish (`agent prompt A … --wait` or `agent wait A --until idle`), then read A's transcript and feed it into agent B with `agent prompt B` — the same wait/read primitives compose across as many panes as you split.

**Safety rules** (from `skills/herdr/SKILL.md`): use `--no-focus` for background work; use `--current` or an explicit ID, never rely on another client's focused pane; parse every ID from JSON, never from sidebar order; don't close panes/tabs/workspaces/sessions you didn't create unless asked; never run `herdr server stop` from an active session unless explicitly intended; never kill the main herdr process — use a named test session for anything that needs an isolated server. Also: default to a sibling pane in the current tab/cwd unless the user asks otherwise; and without `--machine`, commands from your pane always hit your own inherited session, never a machine selected in the TUI.

### B4. Extending

**Plugins** — a plugin is just a `herdr-plugin.toml` manifest plus argv commands herdr can launch; there is **no separate plugin SDK** — the entire `herdr` CLI (every command above) is the plugin API, invoked via `HERDR_BIN_PATH` for portability across Unix sockets / Windows named pipes.
```toml
id = "example.worktree-bootstrap"
name = "Worktree Bootstrap"
version = "0.1.0"
min_herdr_version = "0.7.0"     # required; herdr refuses to link/install if this exceeds the running binary
platforms = ["linux", "macos", "windows"]

[[build]]
command = ["bun", "install"]                 # GitHub installs only; plugin.link does not run builds

[[startup]]                                    # new: runs at server startup
command = ["node", "restore.js"]

[[actions]]
id = "bootstrap"
title = "Bootstrap worktree"
contexts = ["workspace"]
command = ["bun", "run", "bootstrap.ts"]

[[events]]
on = "worktree.created"                       # validated against known event names at link time (warning, not hard error, if unknown)
command = ["bun", "run", "bootstrap.ts"]

[[panes]]
id = "board"
placement = "overlay"                          # overlay (default) | popup | split | tab | zoomed
command = ["bun", "run", "board.ts"]

[[link_handlers]]
id = "github-issue"
pattern = "^https://github\\.com/[^/]+/[^/]+/(issues|pull)/[0-9]+$"
action = "bootstrap"
```
```bash
herdr plugin install <owner>/<repo>[/subdir...] [--ref REF] [--yes]     # GitHub shorthand only; clones with git, shows trust preview interactively
herdr plugin uninstall <plugin_id|owner/repo[/subdir...]>
herdr plugin update [<plugin_id|owner/repo>...] [--yes]   # new: refresh GitHub installs
herdr plugin link <path> [--disabled]           # local authoring/dev — no build step, no trust preview
herdr plugin unlink <plugin_id>                 # unregisters only, leaves files
herdr plugin list [--plugin ID] [--json]
herdr plugin enable <plugin_id> / disable <plugin_id>
herdr plugin config-dir <plugin_id>              # stable dir for .env/user config, seeded from legacy locations
herdr plugin action list [--plugin ID]
herdr plugin action invoke <action_id> [--plugin ID]   # use qualified plugin.id.action if action ids collide
herdr plugin log list [--plugin ID] [--limit N]
herdr plugin pane open --plugin ID --entrypoint ID [--placement ...] [--width SIZE] [--height SIZE] ...
herdr plugin pane focus <pane_id> / close <pane_id>
```
Runtime env injected into plugin commands: `HERDR_SOCKET_PATH`, `HERDR_BIN_PATH`, `HERDR_ENV=1`, `HERDR_PLUGIN_ID`, `HERDR_PLUGIN_ROOT`, `HERDR_PLUGIN_CONFIG_DIR`, `HERDR_PLUGIN_STATE_DIR`, `HERDR_PLUGIN_CONTEXT_JSON`, plus `HERDR_WORKSPACE_ID`/`HERDR_TAB_ID`/`HERDR_PANE_ID` when available; action commands also get `HERDR_PLUGIN_ACTION_ID`, event hooks get `HERDR_PLUGIN_EVENT(_JSON)`, pane commands get `HERDR_PLUGIN_ENTRYPOINT_ID`.

**Trust model** — explicit, no sandboxing: a plugin runs as your user with your environment and full CLI access, same as any editor/shell/agent extension. `herdr plugin install` previews source + commands and requires confirmation (or `--yes`) in interactive terminals; `herdr` validates the manifest and isolates each plugin's config/state directory but does **not** review or sandbox plugin behavior — vetting is on you.

**Marketplace** — an automatic, unreviewed index of public GitHub repos tagged `herdr-plugin` (browse at herdr.dev/plugins; refreshes every ~30 min). Getting listed = tag your public repo with the `herdr-plugin` topic; nothing else. Forks/archived repos excluded. The index doesn't parse the manifest (no `id`/`platforms`/`min_herdr_version` shown yet) — same trust guidance as direct install applies.

### B5. Auto-provisioning agents when opening a project

**No built-in support**: herdr has no per-project config file (no `.herdr.toml` or similar read from a project directory) and no "start these agents when this workspace opens" setting. The only config file is the single global `~/.config/herdr/config.toml` (A4) — confirmed against `src/config.rs`: there is no project-local config discovery in the codebase.

**How to build it yourself** — two composable primitives, no core changes needed:
1. **Plugin event hook on `workspace.created`** — confirmed in `PLUGIN_HOOK_EVENT_KINDS` (`src/api/schema/events.rs`), a valid hookable event name (`[[events]] on = "workspace.created"`). herdr auto-creates a workspace when you run `herdr` in a directory with no workspace yet (§0), which fires this event; your hook script gets `HERDR_PLUGIN_EVENT_JSON` (workspace/cwd info) and can call `$HERDR_BIN_PATH agent start <name> -- <agent>` for whichever agents that project needs. The hook fires for *every* new workspace — your script must match cwd/project itself before deciding what (if anything) to start.
2. **`layout.export`/`layout.apply`** to make the bootstrap repeatable/declarative: export a tab you've set up once (panes whose argv is `claude`/`codex`/...), then `layout.apply` recreates structure/labels/cwd/env/**argv** on a fresh tab — i.e. it re-launches those same agent commands (not a live-process snapshot, a fresh re-invoke).

**Cookbook precedent — read carefully, it is not a ready answer**: the official examples repo (`ogulcancelik/herdr-plugin-examples`, `dev-layout-bootstrap/`) sounds like exactly this use case but, verified by reading its source directly (cloned and inspected, not assumed from the README alone):
- It's a **manual `[[actions]]` invoke** (`herdr plugin action invoke setup`, optionally bound to a key) — **no `[[events]]` hook at all**, so it does **not** trigger automatically on workspace/project open.
- The 3 panes it creates run generic dev tooling (`nvim .`, `ls -la`, `git status --short`) — **not coding agents**; `claude`/`codex`/etc never appear in it.
- It builds the layout imperatively via `pane split`/`pane rename`/`pane run` calls in Lua — it does **not** use `layout.export`/`layout.apply`.

So it demonstrates the *scripted pane-bootstrap technique* (a useful Lua/CLI-calling-convention reference), not a working "open project → auto-run agents" implementation. Getting that actual behavior means forking the pattern: add `[[events]] on = "workspace.created"` to the manifest, and swap its `pane run "nvim ."`-style calls for `agent start <name> -- <agent>` calls gated on the new workspace's cwd.

---

## Part C — Limits, gotchas, and requirements

**Platform support**: stable releases = Linux + macOS (x86_64/aarch64) + **Windows x86_64 (generally available at `fc0f99a`; ARM64 runs the x64 build under emulation, best-effort)**. Windows is ConPTY-based, not the Unix PTY model, and keeps documented limitations (`windows-beta.mdx`, now titled "Windows support"). *(Re-read: the first writing called it preview-only beta; the two Windows paragraphs below are kept as history and were **not** re-checked line by line — read the live `windows-beta.mdx` before relying on a specific Windows limit. Known to have changed: `herdr --remote` and saved machines now support Windows; direct terminal attach is still Linux/macOS only.)*

**Windows (first-writing list, partly superseded — see above)**: direct terminal attach, live server handoff, Unix fd handoff, Unix foreground process groups, remote clipboard image bridge, prefix input-source switching, signed-binary/SmartScreen avoidance.

**Windows — partial/unverified (first-writing list)**: live cwd after shell `cd` (process field doesn't reliably track later `cd`s — use integrations/shell OSC7 for live cwd), clipboard image paste to agents (unverified), Kitty graphics rendering (unverified — leave `kitty_graphics = false`), host cursor rendering (`host_cursor = "auto"` draws herdr's own cursor on native Windows/WSL by default; set `native` to opt back into the terminal's blinking cursor).

**What does/doesn't survive restart** (recap from A3's table): only detach/reattach preserves *running processes*; a full server restart always loses processes — layout returns from `session.json`, recent screen only returns with opt-in `pane_history`, and agent conversations only resume via native session restore (current-enough integration + not disabled).

**Non-sandboxed plugins**: no runtime isolation, full CLI + your environment — see B4 trust model. There is no Herdr-managed plugin storage API in v1; plugins own their own files/schema/migrations/cleanup.

**Things I could not verify from the read docs/code** (flag honestly, not fabricated):
- No dedicated top-level `herdr layout export|apply|set-split-ratio` CLI subcommand was found in `src/cli/*.rs` or `src/cli.rs` — only the raw socket methods `layout.export`/`layout.apply`/`layout.set_split_ratio` are documented (socket-api.mdx). If you need this from a shell script rather than a socket client, you likely have to hit the socket directly or via a plugin.
- Exact list of built-in `[theme].name` values (e.g. `catppuccin`, `tokyo-night`, `gruvbox`, …) is generated into the config reference component at doc-build time and wasn't directly enumerable from the source files read; use `herdr --default-config` or the live config reference for the authoritative list.
- `agent.explain`/`server.agent_manifests` require a server that already supports the method — after upgrading the herdr binary, restart or live-handoff before relying on newly added explain/manifest fields (stated directly in socket-api.mdx).

---

## Appendix — complete command reference

### CLI subcommands (grouped by area, from `src/cli/*.rs` + `src/cli.rs`)

**Top-level**: `herdr [--session NAME] [--machine LABEL|ID] [--remote TARGET [--remote-keybindings local|server]] [--handoff] [--default-config] [--skill] [-V|--version] [-h|--help]` (`--no-session` no longer documented)

**machine** (new) — `list` · `add <ssh-host> [--label T] [--remote-session N]` · `rename <id> --label T` · `enable|disable|remove <id>` · `status [<label-or-id>] [--json]` · `reconnect <label-or-id>`

**Launch/update/status**:
```
herdr update [--handoff]
herdr channel show
herdr channel set stable|preview
herdr config check
herdr config reset-keys
herdr status [--json]
herdr status server [--json]
herdr status client [--json]
```

**completion** — `herdr completion|completions <bash|elvish|fish|powershell|zsh>`

**api** — `herdr api snapshot` · `herdr api schema [--json | --output PATH]`

**server** — `herdr server` (run headless) · `stop` · `reload-config` · `agent-manifests [--json]` · `update-agent-manifests [--json]` · `reload-agent-manifests` · `live-handoff [--import-exe PATH] [--expected-protocol N] [--expected-version V]`

**session** — `herdr session list [--json]` · `attach <name>` · `stop <name> [--json]` · `delete <name> [--json]`

**workspace** — `list` · `create [--cwd PATH] [--label TEXT] [--env K=V] [--focus|--no-focus]` · `get <id>` · `focus <id>` · `rename <id> <label>` · `report-metadata <id> --source ID [--token N=V] [--clear-token N] [--seq N] [--ttl-ms N]` · `close <id>`

**worktree** — `list [--workspace ID|--cwd PATH] [--json]` · `create [...] [--branch NAME] [--base REF] [--path PATH] [--label TEXT] [--focus|--no-focus] [--json]` · `open [...] (--path PATH|--branch NAME) [...] [--json]` · `remove --workspace ID [--force] [--json]`

**tab** — `list [--workspace ID]` · `create [--workspace ID] [--cwd PATH] [--label TEXT] [--env K=V] [--focus|--no-focus]` · `get <id>` · `focus <id>` · `rename <id> <label>` · `close <id>`

**pane** — `list [--workspace ID]` · `current [--pane ID|--current]` · `get <id>` · `layout [...]` · `process-info [...]` · `neighbor --direction D [...]` · `edges [...]` · `focus --direction D [...]` · `resize --direction D [--amount F] [...]` · `zoom [<id>|...] [--toggle|--on|--off]` · `rename <id> <label>|--clear` · `read <id> [--source S] [--lines N] [--format text|ansi] [--ansi]` · `split [<id>|...] --direction right|down [--ratio F] [--cwd PATH] [--env K=V] [--focus|--no-focus]` · `swap --direction D [...] | --source-pane ID --target-pane ID` · `move <id> --tab ID --split D [--target-pane ID] [--ratio F] [...] | --new-tab [...] | --new-workspace [...]` · `close <id>` · `send-text <id> <text>` · `send-keys <id> <key...>` · `run <id> <command>` · `report-agent <id> --source ID --agent L --state S [...]` · `report-agent-session <id> --source ID --agent L [...]` · `release-agent <id> --source ID --agent L [--seq N]` · `report-metadata <id> --source ID [...]`

**agent** — `list` · `get <target>` · `read <target> [--source S] [--lines N] [--format text|ansi] [--ansi]` · `send-keys <target> <key>…` · `prompt <target> <text> [--wait] [--until STATUS]… [--timeout MS]` · `rename <target> <name>|--clear` · `focus <target>` · `wait <target> [--until STATUS]… [--timeout MS]` · `attach <target> [--takeover]` · `start <name> --kind KIND --pane ID [--timeout MS] [-- <agent-args...>]` · `explain <target>|--file PATH --agent LABEL [--json|--verbose]`

**wait-output** — now `pane wait-output <pane_id> (--match TEXT | --regex PATTERN) [--source S] [--lines N] [--timeout MS] [--raw]`; the top-level `wait output|agent-status` group was removed (agent waits are `agent wait`, above). Also new on `pane`: `input --right-click herdr|pane`; `workspace close [--group]`; `worktree … [--trust-repository]`.

**terminal** — `attach <terminal_id> [--takeover]` · `session observe <target> [--cols N] [--rows N]` · `session control <target> [--takeover] [--cols N] [--rows N]` · `title set <title>` · `title clear`

**notification** — `show <title> [--body TEXT] [--position top-left|top-right|bottom-left|bottom-right] [--sound none|done|request]`

**integration** — `install <pi|omp|claude|codex|copilot|devin|droid|kimi|opencode|kilo|hermes|qodercli|qwen|letta|cursor|mastracode|antigravity-cli|grok>` · `uninstall <same>` · `status [--outdated-only]`

**plugin** — `install <owner>/<repo>[/subdir...] [--ref REF] [--yes]` · `update [ids…] [--yes]` · `uninstall <plugin_id|owner/repo[/subdir...]>` · `link <path> [--disabled]` · `unlink <plugin_id>` · `enable <plugin_id>` · `disable <plugin_id>` · `list [--plugin ID] [--json]` · `config-dir <plugin_id>` · `action list [--plugin ID]` · `action invoke <action_id> [--plugin ID]` · `log list [--plugin ID] [--limit N]` · `pane open --plugin ID --entrypoint ID [--placement P] [--width S] [--height S] [--workspace ID] [--target-pane ID] [--direction D] [--cwd PATH] [--env K=V] [--focus|--no-focus]` · `pane focus <pane_id>` · `pane close <pane_id>`

### Socket API methods (by area, from `docs/next/website/src/content/docs/socket-api.mdx` + `src/api/schema/*.rs`)

| Area | Methods |
| --- | --- |
| Server | `ping`, `server.stop`, `server.reload_config`, `server.agent_manifests`, `server.reload_agent_manifests` |
| Notification | `notification.show` |
| Client | `client.window_title.set`, `client.window_title.clear` |
| Session | `session.snapshot` |
| Workspace | `workspace.create`, `.list`, `.get`, `.focus`, `.rename`, `.move`, `.move_block`, `.report_metadata`, `.close` |
| Worktree | `worktree.list`, `.create`, `.open`, `.remove` |
| Tab | `tab.create`, `.list`, `.get`, `.focus`, `.rename`, `.move`, `.close` |
| Pane | (same as the B2 table; graphics methods removed) |
| Popup | `popup.close` |
| Layout | `layout.export`, `.apply`, `.set_split_ratio` |
| Agent | `agent.list`, `.get`, `.read`, `.explain`, `.send_keys`, `.prompt`, `.wait`, `.rename`, `.focus`, `.start`, `.view.set`, `.view.clear` |
| Events | `events.subscribe`, `.wait` |
| Integrations | `integration.install`, `.uninstall` |
| Plugins | `plugin.link`, `.list`, `.unlink`, `.enable`, `.disable`, `.action.list`, `.action.invoke`, `.log.list`, `.pane.open`, `.pane.focus`, `.pane.close` |

Event names (subscribable via `events.subscribe`): `workspace.{created,updated,metadata_updated,renamed,moved,closed,focused}`, `tab.{created,closed,focused,renamed,moved}`, `pane.{created,updated,closed,focused,moved,exited,agent_detected,output_matched,agent_status_changed,scroll_changed}`, `layout.updated`, `worktree.{created,opened,removed}`.

Environment variables (CLI + pane context; `HERDR_PROCESS_DETECTION=child-groups` is a new opt-in for restricted Linux runtimes): `HERDR_CONFIG_PATH`, `HERDR_SESSION`, `HERDR_SOCKET_PATH`, `HERDR_ENV`, `HERDR_PANE_ID`, `HERDR_TAB_ID`, `HERDR_WORKSPACE_ID`, `HERDR_LOG`, `HERDR_DISABLE_SOUND`, `HERDR_AGENT` (sandbox detection hint), `HERDR_BIN_PATH` (plugin CLI-as-API), `HERDR_REMOTE_BINARY` (custom remote-attach binary), `HERDR_ACTIVE_WORKSPACE_ID`/`HERDR_ACTIVE_TAB_ID`/`HERDR_ACTIVE_PANE_ID`/`HERDR_ACTIVE_PANE_CWD` (custom command keybindings), `HERDR_PLUGIN_ID`/`HERDR_PLUGIN_ROOT`/`HERDR_PLUGIN_CONFIG_DIR`/`HERDR_PLUGIN_STATE_DIR`/`HERDR_PLUGIN_CONTEXT_JSON`/`HERDR_PLUGIN_ACTION_ID`/`HERDR_PLUGIN_EVENT(_JSON)`/`HERDR_PLUGIN_ENTRYPOINT_ID`/`HERDR_PLUGIN_CLICKED_URL`/`HERDR_PLUGIN_LINK_HANDLER_ID` (plugin runtime).

---

## Coverage notes

**Read in full (first writing, at `a0678a3`)**: `README.md`, `SKILL.md`, `AGENTS.md` (repo root); all 18 requested English `docs/next/website/src/content/docs/*.mdx` files (quick-start, concepts, cli-reference, keyboard, configuration, config-reference, persistence-remote, how-to-work, session-state, agents, integrations, agent-skill, socket-api, plugins, marketplace, install, troubleshooting, windows-beta, index). All `src/cli/*.rs` files (pane, agent, workspace, tab, worktree, server, plugin, integration, api, spec, status, notification, runtime, completion) plus the CLI top-level dispatcher (`src/cli.rs`, for `session`/`channel`/`config`/`update`, since there's no `src/cli/mod.rs`). `src/api/mod.rs`, `src/api/wait.rs`. Cross-checked the socket method-name list in `socket-api.mdx` directly against `Method::` enum usage in `src/api/mod.rs::request_changes_ui` and the CLI's `Method::*` construction — matched, no discrepancies found.

**Skimmed, not fully read**: `src/api/schema/*.rs` individual files (agents.rs, common.rs, events.rs, integrations.rs, panes.rs, plugins.rs, response.rs, server.rs, session.rs, tabs.rs, tests.rs, workspaces.rs, worktrees.rs) — relied on the mdx docs (which are doc-comment-derived) plus targeted greps rather than reading every struct definition; `src/detect/mod.rs` and `src/agent_resume.rs` doc-comment headers only, not the full detection/resume implementation; `docs/distillery/reports/distill-herdr-inventory-2026-07-15.md` and `docs/distillery/sources/herdr.md` (pre-existing inventory) for orientation only.

**Re-read at `fc0f99a`**: diffed the pinned docs and read in full `cli-reference.mdx`, `agent-automation.mdx`, `agents.mdx`, the integrations resume line, `skills/herdr/SKILL.md` (head), and spot-checked `src/cli.rs`, `src/api/schema/events.rs`, `src/api/wait.rs`, `src/detect/manifest.rs`, `src/main.rs`. Parts A and C and the appendix were corrected where the changed docs say so, not re-derived from code.

**Gaps / unverified** (see Part C for detail): no CLI subcommand found for `layout.export`/`layout.apply`/`layout.set_split_ratio` — socket-only as far as the read code/docs show; exact built-in theme name list is doc-build-generated and wasn't in the raw mdx; did not fetch any herdr.dev page externally — everything above is sourced from the local `upstreams/herdr` clone at `a0678a3`, corrected against `fc0f99a5c54e` where marked.
