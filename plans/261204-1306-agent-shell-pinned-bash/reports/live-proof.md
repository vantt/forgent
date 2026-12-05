# Live proof per CLI

Stateful evidence for phase 6 step 2 of the [plan](../plan.md), rebuilt from the raw transcripts in
`.fgos/runtime/tmp/agent-shell-live-proof/` (scratch, deleted after this report). **Every quoted line below is
copied out of a file named in the same row.** Nothing is reconstructed; where no file exists, the row says so.

Observed 2026-12-05, worktree `261204-1306-agent-shell-pinned-bash-p06`.

## How the runs were driven

Each run started a scripted model shim and then the real CLI headless, so **only the model is scripted; the shell
that ran the command is the CLI's own shell tool**.

- Claude Code: `run-claude.sh` — `PROBE_SCRIPT=<probe> node shim/anthropic-shim.mjs <port>`, then
  `timeout 150 env SHELL=/usr/bin/zsh ANTHROPIC_BASE_URL=http://127.0.0.1:<port> ANTHROPIC_API_KEY=dummy
  CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 claude -p 'run the probe' --permission-mode bypassPermissions
  --no-session-persistence --allowedTools 'Bash'`. Its default probe:
  `IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo $n`.
- pi: the same shape with `shim/chat-shim.mjs` (OpenAI chat-completions), then
  `pi -p '<probe>' --provider shimprobe --model probe-model --mode json --approve`.
- omp: `omp -p '<probe>' --no-extensions --config omp-overlay.yml --model
  thehive/deepseek-ai/deepseek-v4.1-flash-1017 --max-time 90`, `HOME=homes/omp2`, `SHELL=/usr/bin/zsh`.
- codex: `codex exec --skip-git-repo-check --dangerously-bypass-approvals-and-sandbox '<probe>'`,
  `HOME=homes/codex2`, `SHELL=/usr/bin/zsh`; the transcript is codex's own session JSONL under
  `homes/codex2/sessions/`.
- agy: `agy --print '<probe>' --dangerously-skip-permissions`, `SHELL=/usr/bin/zsh`.

Every child CLI ran with `SHELL=/usr/bin/zsh` (the account shell) and with `PI_*` / `FGOS_*` stripped. The probe
never entered through an fgOS hook: the scratch projects carry a `.fgos/installation/bin/fgos` symlink whose target
does not exist, and every hook row starts with `[ -x "$S" ] || exit 0` (see
`proj-codex/.codex/hooks.json`), so the hook rows exit silently. **These runs prove what the CLI's own shell does
with the command, not what the guard does to it.**

## Result table

| CLI | Version (and where it was read) | Probe command as given to the tool | Interpreter line observed | `count` | Setting source | Transcript |
|---|---|---|---|---|---|---|
| Claude Code | `2.1.337 (Claude Code)` from `claude --version` | `IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo $n` | `self=bash`, `BASH_VERSION=5.3.9(1)-release`, `ZSH_VERSION=` | `3` | project `.claude/settings.local.json` `env.CLAUDE_CODE_SHELL=/usr/bin/bash` | `out-c1.txt`, `out-c2.txt` |
| Claude Code, control (no pin) | same binary | same probe plus the env block below | `self=zsh`, `exe=/usr/bin/zsh`, `ZSH=5.9`, `BASH=` | `1` | no `settings.local.json` (the file exists in `claude-proj` only; `claude-nopin/.claude/settings.json` is byte-identical to `claude-proj/.claude/settings.json`) | `out-c4.txt` |
| pi | see note 1 | `echo "SHELL=$SHELL"; echo "self=$(ps -o comm= -p $$)"; echo "exe=$(readlink /proc/$$/exe)"; echo "BASH=$BASH_VERSION ZSH=$ZSH_VERSION"; IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo "count=$n"` | `self=bash`, `exe=/usr/bin/bash`, `BASH=5.3.9(1)-release` | `3` | `pi-proj2/.pi/settings.json` = `{"shellPath": "/usr/bin/bash"}` | `out-pi-live-pinned.txt` |
| pi, control (zsh pin) | see note 1 | same probe | `self=zsh`, `exe=/usr/bin/zsh`, `ZSH=5.9` | `1` | `pi-proj-zsh/.pi/settings.json` = `{"shellPath": "/usr/bin/zsh"}` | `out-pi-live-ctlz.txt` |
| omp | `omp` at `/home/vantt/.local/bin/omp` (no version line printed) | same probe | `self=omp`, `exe=/home/vantt/.local/bin/omp`, `BASH=5.2.37(1)-release ZSH=` | `3` | none reaches the plain tool: `--config omp-overlay.yml` only sets providers/models | `out-omp-fixed.txt` (identical to `out-omp.txt`) |
| codex | `0.166.0`, from `session_meta.cli_version` | `echo "SHELL=$SHELL"; echo "self=$(ps -o comm= -p $$)"; echo "BASH=$BASH_VERSION ZSH=$ZSH_VERSION"; IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo "count=$n"` | `self=zsh`, `BASH= ZSH=5.9`, launched as `["/usr/bin/zsh","-lc",…]` | `1` | none available: codex 0.166.0 has no project shell key | `homes/codex2/sessions/2026/12/05/rollout-2026-12-05T16-55-14-01a245a1-15c0-7d51-abd3-162a78905aa5.jsonl` |
| agy | `1.5.24`, from `Language server version: 1.5.24` | never reached a tool | — | — | — | `out-agy.txt` (refusal, below) |

Note 1: the pi transcripts record the binary only as the launched `pi` process; no version string is printed in
`--mode json` output. The pinned and control projects differ only in `.pi/settings.json`.

## Quoted lines

**Claude Code, pinned (`out-c1.txt`)** — the whole tool result is the number:

```
TOOL_RESULT [{"tool_use_id":"toolu_1","type":"tool_result","content":"3\n\n<system-reminder>…","is_error":false,"cache_control":{"type":"ephemeral"}}]
cli_exit=0
```

**Claude Code, pinned, with the environment block (`out-c2.txt`)** — `content` verbatim:

```
SHELL=/usr/bin/bash
ppid_comm=claude
self=bash
BASH_VERSION=5.3.9(1)-release
ZSH_VERSION=
count=3
```
with `"is_error":false` and `cli_exit=0`.

**Claude Code, control (`out-c4.txt`)** — the same CLI, same probe, no project pin:

```
SHELL=/usr/bin/zsh
self=zsh
exe=/usr/bin/zsh
BASH=
ZSH=5.9
count=1
```
with `"is_error":false` and `cli_exit=0`. This pair is the whole claim of criterion 2: the pin moves the interpreter
from the account shell (`zsh 5.9`) to bash (`5.3.9`) and the loop from `1` to `3`.

**Claude Code, refusal (`out-c3.txt`)** — one run of the same driver produced no interpreter line at all; the CLI
itself declined the command before any shell ran it:

```
"content":"Claude Code can't be sure it read this command the way the shell will, so it can't rule out a dangerous removal. This requires explicit approval. A command that deletes nothing can be sent again in plain syntax that bash and zsh both read, and that is not a workaround. A command that deletes anything, by rm or any other means, needs the user: do not send that part again."
```
with `"is_error":true` and `cli_exit=0`. The transcript does not record which working directory this run used (the
driver takes it from `PROJ` and does not write it into the output), so no project is claimed for it. It is recorded
here because it is the only live example of a CLI refusing a command instead of running it.

**pi, pinned (`out-pi-live-pinned.txt`)** — the `tool_execution_end` event, verbatim:

```
{"type":"tool_execution_end","toolCallId":"call_probe_1","toolName":"bash","result":{"content":[{"type":"text","text":"SHELL=/usr/bin/zsh\nself=bash\nexe=/usr/bin/bash\nBASH=5.3.9(1)-release ZSH=\ncount=3\n"}],"structuredContent":{"output":"SHELL=/usr/bin/zsh\nself=bash\nexe=/usr/bin/bash\nBASH=5.3.9(1)-release ZSH=\ncount=3\n","truncated":false,"exit_code":0,"wall_time_seconds":0}},"isError":false,…}
cli_exit=0
```

Note the split this row proves: `SHELL=/usr/bin/zsh` (the environment the CLI inherited) while `exe=/usr/bin/bash`
(the interpreter that actually ran the command), `count=3`.

**pi, control (`out-pi-live-ctlz.txt`)** — same invocation, `.pi/settings.json` `shellPath: /usr/bin/zsh`:

```
{"type":"tool_execution_end","toolCallId":"call_probe_1","toolName":"bash","result":{"content":[{"type":"text","text":"SHELL=/usr/bin/zsh\nself=zsh\nexe=/usr/bin/zsh\nBASH= ZSH=5.9\ncount=1\n"}],"structuredContent":{"output":"SHELL=/usr/bin/zsh\nself=zsh\nexe=/usr/bin/zsh\nBASH= ZSH=5.9\ncount=1\n","truncated":false,"exit_code":0,"wall_time_seconds":0}},"isError":false,…}
cli_exit=0
```

A second control project (`pi-proj`, `out-pi-nopin2.txt`) shows the same without any project settings file:

```
{"output":"self=bash\nexe=/usr/bin/bash\nBASH=5.3.9(1)-release ZSH=\ncount=3\n","truncated":false,"exit_code":0,"wall_time_seconds":0}
```

so pi's default without a key is already bash here, and the `zsh` control is what proves the key is read.

**omp (`out-omp-fixed.txt`)** — the whole file:

```
Working...
```
SHELL=/usr/bin/zsh
self=omp
exe=/home/vantt/.local/bin/omp
BASH=5.2.37(1)-release ZSH=
count=3
```

cli_exit=0
```

`self=omp` is the CLI process itself, `BASH=5.2.37(1)-release` is an embedded engine (brush), and it splits
`IDS="a b c"; for i in $IDS` the bash way (`count=3`) although `SHELL=/usr/bin/zsh`. This matches
`agent-shell-traps.md` §3: omp 18.11.2's `shellPath` does not reach the plain tool, so omp is neither pinned nor
trapped, and `count=3` is the correct expectation for it.

**codex (`homes/codex2/sessions/2026/12/05/rollout-2026-12-05T16-55-14-01a245a1-15c0-7d51-abd3-162a78905aa5.jsonl`)**
— the `item_completed` record carries both the argv codex used and the output it captured:

```
"item":{"type":"CommandExecution",…,"command":["/usr/bin/zsh","-lc","echo \"SHELL=$SHELL\"; echo \"self=$(ps -o comm= -p $$)\"; echo \"BASH=$BASH_VERSION ZSH=$ZSH_VERSION\"; IDS=\"a b c\"; n=0; for i in $IDS; do n=$((n+1)); done; echo \"count=$n\""],"source":"unified_exec_startup","status":"completed","aggregated_output":"SHELL=/usr/bin/zsh\nself=zsh\nBASH= ZSH=5.9\ncount=1\n","exit_code":0,…}
```

Two neighbouring sessions in the same directory repeat it: `rollout-2026-12-05T16-56-13-…` and
`rollout-2026-12-05T16-56-27-…` both record `["/usr/bin/zsh","-lc","IDS=\"a b c\"; n=0; for i in $IDS; do n=$((n+1));
done; echo $n"]` with `"aggregated_output":"1\n"`. One earlier session
(`rollout-2026-12-05T16-54-56-…`) shows the sandbox refusing the same command outright:
`"bwrap: No permissions to create a new namespace, likely because the kernel does not allow non-privileged user
namespaces."`.

So codex runs shell commands as `/usr/bin/zsh -lc` and the unquoted-list form yields `1` there: the split the
fallback row exists for is real, and there is no project shell key to change it.

**codex, later re-run (`out-codex.txt`)** — the same CLI could not be driven again in this session:

```
OpenAI Codex v0.166.0
…
warning: Falling back from WebSockets to HTTPS transport. unexpected status 401 Unauthorized: Missing bearer or basic authentication in header, url: wss://api.openai.com/v1/responses, cf-ray: a65289a59adec8b5-SIN
…
ERROR: unexpected status 401 Unauthorized: Missing bearer or basic authentication in header, url: https://api.openai.com/v1/responses, cf-ray: a65289dc3ea4f88c-SIN, request id: req_b93c7454ba7c4fd695a3eadf4839e50c
cli_exit=1
```

`homes/codex2/auth.json` holds `"auth_mode": "chatgpt"` with `"OPENAI_API_KEY": null` and a token block last
refreshed `2026-12-01T07:43:19.151581538Z`, so the CLI starts but cannot authenticate. A scripted-shim re-run
(`out-codex-shim.txt`) got as far as `model: probe-model`, `provider: shimprobe` and then
`ERROR: stream disconnected before completion: stream closed before response.completed`, `cli_exit=1`, because
codex 0.166.0 refuses `wire_api = "chat"` for a custom provider and its Responses-WebSocket client could not hold the
shim's stream. The live codex evidence above therefore stands on the earlier authenticated sessions, and no new
codex run is claimed.

**agy (`out-agy.txt`)** — no tool ever ran. Verbatim, in file order:

```
E1205 17:59:01.635855       1 main.go:809] Failed to redirect output for CLI: creating log file: opening log file: open /home/vantt/.gemini/antigravity-cli/log/cli-20261205_175901.log: read-only file system
I1205 17:59:01.642570      66 server.go:3045] Language server version: 1.5.24
W1205 17:59:01.647544      82 cache.go:269] Cache(userInfo): Singleflight refresh failed: error getting token source: You are not logged into Antigravity.
E1205 17:59:01.665785      66 server.go:4125] failed to populate builtins: failed to create directory for builtin asset "contrib/keep.txt": mkdir /home/vantt/.gemini/antigravity-cli/builtin/contrib: read-only file system
I1205 17:59:01.725599       1 session.go:82] Print mode: --dangerously-skip-permissions set, auto-approving all tool permissions
I1205 17:59:01.736182       1 printmode.go:410] Print mode: not authenticated, trying silent auth
I1205 17:59:01.821782       1 printmode.go:433] Print mode: triggering interactive OAuth
Authentication required. Please visit the URL to log in:
  https://accounts.google.com/o/oauth2/auth?access_type=offline&client_id=…
Waiting for authentication (timeout 60s)...
E1205 18:00:01.822268       1 printmode.go:483] Print mode: auth timed out
Error: authentication timed out.
error: authentication failed or timed out
cli_exit=1
```

agy 1.5.24 starts, loads `--dangerously-skip-permissions`, and then needs an interactive Google login that this
session cannot give; it also could not write under `/home/vantt/.gemini/antigravity-cli/` (read-only file system).
**No agy interpreter line and no agy `count` exist anywhere in the scratch tree.** Its POSIX default shell stays
unobserved, as `agent-shell-traps.md` §3 already records.

## Earlier pi runs of the same shape

`out-pi7.txt` (pinned, `shellPath` bash; every `count=` line in it reads `count=3`), `out-pi-ctl2.txt` (zsh control; same
invocation as `out-pi-live-ctlz.txt`, whose `count=1` is quoted above) and `out-pi-nopin2.txt` (no pin,
quoted above: bash, `count=3`) predate the `out-pi-live-*` runs and agree with them. Pi's default already prefers
bash, so the pin is a guarantee, not a change of today's behaviour; the zsh control proves the key is honoured.
Criterion 7 (pi, debt-ok) is therefore met live.

## Claude Code launches that timed out

`out-claude-live-pinned.txt` and `out-claude-live-ctl.txt` hold only the connector warning and `cli_exit=143` (killed
by the timeout), no tool result. They prove nothing and are not used; the Claude evidence is `out-c1.txt`,
`out-c2.txt`, `out-c4.txt` above.

## Codex and agy on the activated release (2026-12-05, 20:12 and 20:39)

Release activated 19:48 (main e2574017e3) carries the codex and agy hook rows. Account login shell `/usr/bin/zsh`;
every run with `SHELL=/usr/bin/zsh`, in the forgent main checkout. Raw outputs: [live-probe-out/](live-probe-out/),
driven by [live-probe-fallback.sh](live-probe-fallback.sh) (the supervisor ran it from a host shell).

**codex 0.166.0, account fgovn: the trap check refuses live; the fixed form prints 3 under zsh.**

- `codex-trap.txt`: `ERROR codex_core::tools::router: error=Command blocked by PreToolUse hook: BLOCKED by the fgOS
  main-checkout delete guard: word-splitting trap: an unquoted $VAR as a for-in list is one word in zsh; use an array
  (quoted "${arr[@]}") or while read.` and `hook: PreToolUse Blocked`.
- `codex-fixed.txt`: `/usr/bin/zsh -lc 'n=0; for i in a b c; do n=$((n+1)); done; echo "count=$n BASH=$BASH_VERSION
  ZSH=$ZSH_VERSION"'` printed `count=3 BASH= ZSH=5.9`, exit 0. codex runs its tool in the account shell (zsh), which
  is why it needs the trap check.

**agy 1.5.25, account tetcu72: agy runs its tool under bash, so the word-split case already prints 3; agy needs no trap.**

- `agy-trap.txt` and `agy-fixed.txt`: `count=3 BASH=5.3.9(1)-release ZSH=` for both the word-split probe and the fixed
  form, with `SHELL=/usr/bin/zsh` and a zsh login shell. agy's transcript
  (`~/.agy-homes/tetcu72/.gemini/antigravity-cli/brain/42ea741a-…/logs/transcript_full.jsonl`) shows the command ran
  as written.
- In that host run the fgOS hooks did not judge the call: agy's log (`log/cli-20261205_203958.log`) shows
  `fgos: active release entry not found: /home/vantt/.agy-homes/tetcu72/.local/state/fgos/releases/…` and
  `pre-tool hook "jsonhook__fgos-delete-guard_PreToolUse_0_0" failed`, because the person's agy wrapper sets
  `HOME` to the account home. This is a separate defect (fgOS hooks fail open under that wrapper), opened as its own
  backlog row; it does not change the shell finding.
- `agy-trap-lead-session.txt` (20:12, lead session, hook reachable): the hook refused the same probe. Given that agy
  runs bash, that refusal was a false one; the guard's assumption that agy uses the login shell was wrong. The trap
  check is withdrawn from agy (follow-up in [phase-05-fallback.md](phase-05-fallback.md)); only codex keeps it.

## Linked worktrees

`.claude/settings.local.json` is gitignored, so a fresh linked worktree has no Claude pin until the hook-row fix runs
there; doctor fails loudly in that state rather than passing silently.

## What this does and does not prove

Proven live: Claude Code (pinned bash `5.3.9` → `3`; control zsh `5.9` → `1`), pi (`shellPath` bash → `3`; control
zsh → `1`; no key → bash → `3`), omp (`self=omp`, embedded `BASH=5.2.37`, `3`; it needs neither pin nor trap),
codex (`/usr/bin/zsh -lc` → `1`, no project shell key; from the earlier authenticated sessions).

Not proven live: the codex and agy trap check (credentials, plus an activated release carrying the hook row), agy's
default interpreter, and the codex fixed form (`3`) as a live control. The guard refusal itself is not exercised by
any of these transcripts, because the scratch `fgos` shim is missing and every hook row exits `0` when it is: it is
proven at the hook level by the test above, `agent_hooks.rs` and the trap rows in `agent-shell-traps.md`.
