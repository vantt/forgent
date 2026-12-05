# Agent shell traps and shell-pin facts

Stateful research evidence for [phase 1](../phase-01-trap-report-and-pin-facts.md) of the [plan](../plan.md), not an evergreen product contract.

**Observed:** 2026-12-05, Linux x86_64, checkout `cff1ddf1158a2001cb2b361dbe3b86a9f1d31b43`.
**Result:** trap catalogue and source-verified CLI facts recorded; **the requested scratch-project live CLI proofs are blocked by this assignment's one-file write scope**. No project settings, trust records, runtime scratch files, or product code were written. The read-only Pi backend probe below is not a replacement for those proofs.

## Findings that change the implementation assumptions

1. **Keep phase 5.** Codex 0.166.0 exposes no project config key selecting its shell executable. agy 1.5.24's published settings schema exposes none either. Both need the approved `cannot pin` fallback, not invented settings keys.
2. **OMP's `shellPath` does not select the normal model tool's interpreter in 18.11.2.** Its versioned documentation explicitly says plain bash tool calls use embedded brush. The installed binary corroborates that execution path. Writing `shellPath: /usr/bin/bash` can select the external shell for services, terminals and `!`, but cannot be reported as pinning plain model shell calls to that binary. OMP belongs in the `cannot pin` model-tool group unless a different documented project setting is established.
3. **Claude's key exists, but project trust matters.** `env.CLAUDE_CODE_SHELL` is the candidate pin in `.claude/settings.local.json`. This installed version can withhold project/local environment values in untrusted noninteractive sessions. A file containing the key is not proof that the running tool consumed it.
4. **Pi has a real project setting.** `.pi/settings.json` → `shellPath` selects the built-in tool's executable, after project trust. Its default Unix resolution already prefers `/bin/bash`, independently of `$SHELL`; its eventual `sh` fallback still violates this plan's fail-loud requirement.
5. **Codex is not proven by changing `$SHELL`.** Version-matched upstream source selects the Unix default from the account's `pw_shell`, not `shell_environment_policy.set.SHELL`. A word-split result of `3` with `SHELL=zsh` could simply be the account's existing bash, not a working pin.

## 1. Method and host inventory

Installed versions, queried with each CLI's `--version`:

| Program | Observed version / resolution |
|---|---|
| bash | `/usr/bin/bash`; `GNU bash, version 5.3.9(1)-release (x86_64-pc-linux-gnu)` |
| zsh | `/usr/bin/zsh`; `zsh 5.9 (x86_64-ubuntu-linux-gnu)` |
| dash / sh | `/usr/bin/dash`; package `0.5.12-12ubuntu3`; `/usr/bin/sh` resolves to dash |
| bash 3.2, fish, PowerShell, Git Bash | Not installed as those runtimes here; source-backed rows below are explicitly not local executions |
| Claude Code | `2.1.337` (plan scout was 2.1.336) |
| Codex | `codex-cli 0.166.0` |
| agy | `1.5.24` |
| omp | `omp/18.11.2` |
| pi | `1.3.0` |

The local shell probes were passed as **one script argv element**, using Python `subprocess.run([shell, flag, script], ...)`, with `zsh -fc`, `bash -c`, and `dash -c`. `BASH_ENV` and `ENV` were removed and `LC_ALL=C` was set for the main probe matrix. They did not source personal rc files. zsh always reads `/etc/zsh/zshenv`; the inspected host file only adjusts a minimal PATH and sets no splitting/globbing options. No `setopt`, emulation mode, `shopt`, wrapper script, or shell configuration was used to manufacture the results. Each table shows exit status when locally measured. `\n` and `\r` in output notation denote actual bytes, not printed escape characters.

Discovery also ran each CLI's `--help`. Codex printed `WARNING: proceeding, even though we could not create PATH aliases: Read-only file system (os error 30)` but returned 0 for help/version. Help output is configuration discovery, **not** a live agent/tool proof. No model-backed CLI session was started.

### Repository evidence anchors

These are local evidence/relevance anchors, not claims that every shell has already caused a production incident:

- **R1 — observed incident:** [settled discussion §5](../../discussions/ds-4pvvm7mrig-agent-shell-traps/DISCUSSION.md#5-qa-log): the zsh ID-loop became one argument, unmatched glob aborted, array index differed, and the shaper's unquoted `--include=*.rs` failed. §3 P9 and decisions D2/D4 establish the bash 3.2 floor.
- **R2 — actual shell boundaries:** [`agent_hooks.rs`](../../../packages/distribution/rust/src/agent_hooks.rs), `wrapped_script`, `hook_rows`, `hook_file`, `extension_path` and `extension_source`; [`agent-hooks.v1.json`](../../../packages/distribution/contracts/agent-hooks.v1.json). Shell-run guards are wrapped in `/bin/sh`; that does **not** pin the model's shell tool. OMP/Pi extensions intercept `tool_call` for `bash`.
- **R3 — tracked sh consumers:** [`install.sh`](../../../install.sh):1–9, [`scripts/ci-external-consumer.sh`](../../../scripts/ci-external-consumer.sh):1, and [`launcher.sh`](../../../packages/distribution/rust/src/launcher.sh):1 name `sh`. Bash-only syntax in these files would execute under dash on this host.
- **R4 — existing cross-shell repair:** [`scripts/fgos-shell-integration.sh`](../../../scripts/fgos-shell-integration.sh):160–165 explains why `type -P` failed under zsh and uses `command -v` instead. It is a sourced library without a shebang at this checkout, not evidence that arbitrary bash syntax works under zsh.
- **R5 — PowerShell consumers:** [`scripts/ci-external-consumer.ps1`](../../../scripts/ci-external-consumer.ps1):27–41 captures `$LASTEXITCODE` after a native process and quotes paths/uses argument arrays; [`scripts/install.ps1`](../../../scripts/install.ps1):169–188 checks native tar exit codes. These require PowerShell semantics, not POSIX `$?` or bash quoting.
- **R6 — line endings and Windows paths:** [`.gitattributes`](../../../.gitattributes) requires LF for `install.sh` and `*.sh`; [`launcher.rs`](../../../packages/distribution/rust/src/launcher.rs), `launcher_body`, deliberately emits CRLF for `.cmd`; [`shim.rs`](../../../packages/distribution/rust/src/shim.rs):852–883 tests carriage-return handling in activation input. Windows native launchers are not shell scripts.
- **R7 — inventory:** `git ls-files '*.sh' '*.ps1'` returned 49 paths at this checkout (not the discussion's earlier 47). The live list contains the two sourced libraries `scripts/fgos-shell-integration.sh` and `plugins/fgOS/skills/terminal/terminal-port.sh` without shebangs. Inspected live `.sh` files contained no CRLF. No tracked fish/zsh file was found by this inventory; fish/3.2 rows use R1's compatibility requirement and R2/R3's consumer boundary, not a fabricated fish incident. Phase 2 owns repairs, not this report.

## 2. Trap catalogue

### zsh 5.9 — measured with `zsh -fc '…'`

| Trap | Repro command | Output here | Repo evidence |
|---|---|---|---|
| Unquoted scalar does not split into a list | `zsh -fc 'IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo "$n"'` | `1\n`, exit 0 | R1: wrong-ID incident |
| Unmatched glob aborts before the program runs | `zsh -fc 'printf "%s\n" *.fgos_nomatchxyz'` | stderr `zsh:1: no matches found: *.fgos_nomatchxyz`, exit 1; no stdout | R1 |
| Option operands are still subject to globbing | `zsh -fc 'printf "%s\n" --include=*.fgos_nomatchxyz'` | stderr `zsh:1: no matches found: --include=*.fgos_nomatchxyz`, exit 1 | R1: actual `--include=*.rs` failure |
| Quoting a glob passes the pattern to its intended consumer | `zsh -fc 'printf "%s\n" "--include=*.rs"'` | `--include=*.rs\n`, exit 0 | R1; the shell must not expand grep's include pattern |
| Ordinary arrays start at 1, not 0 | `zsh -fc 'a=(x y z); printf "a[0]=<%s> a[1]=<%s>\n" "${a[0]}" "${a[1]}"'` | `a[0]=<> a[1]=<x>\n`, exit 0 | R1; R4 documents a separate real bash/zsh mismatch |
| Bash lowercase expansion is not zsh syntax | `zsh -fc 'v=ABC; printf "%s\n" "${v,,}"'` | stderr `zsh:1: bad substitution`, exit 1 | R1 P9; one shell's extension is not portable syntax |

The default is the point: enabling `SH_WORD_SPLIT`, `NULL_GLOB`, or `KSH_ARRAYS` would test a different contract. This plan pins the interpreter rather than mutating a person's zsh configuration.

### bash 5.3.9 — measured with `bash -c '…'`

| Trap | Repro command | Output here | Repo evidence |
|---|---|---|---|
| Unquoted scalar splits on IFS; names containing spaces are corrupted | `bash -c 'IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo "$n"'` | `3\n`, exit 0 | R1: contrasts with zsh, but is not a safe general list encoding |
| Quoting the scalar preserves one value, not three list entries | `bash -c 'IDS="a b c"; n=0; for i in "$IDS"; do n=$((n+1)); done; echo "$n"'` | `1\n`, exit 0 | R1; phase 4 must say arrays/lines, not just “quote the string” |
| No-match glob normally remains literal | `bash -c 'printf "%s\n" *.fgos_nomatchxyz'` | `*.fgos_nomatchxyz\n`, exit 0 | R1: unlike zsh; still quote globs meant for another program |
| Arrays start at 0 | `bash -c 'a=(x y z); printf "a[0]=<%s> a[1]=<%s>\n" "${a[0]}" "${a[1]}"'` | `a[0]=<x> a[1]=<y>\n`, exit 0 | R1 |
| A quoted array preserves element boundaries | `bash -c 'a=("a b" c); for i in "${a[@]}"; do printf "<%s>\n" "$i"; done'` | `<a b>\n<c>\n`, exit 0 (same in zsh for this expression) | R1, D4: the recommended list representation |
| Newer features passing here do not establish 3.2 compatibility | `bash -c 'declare -A a; a[key]=value; printf "%s\n" "${a[key]}"'`; `bash -c 'v=ABC; printf "%s\n" "${v,,}"'` | `value\n` and `abc\n`, each exit 0 | R1 P9/D4; see next table |

### bash 3.2 — source-backed, **not installed here**

Source **B32**: Apple's [bash 3.2 man page](https://raw.githubusercontent.com/apple-oss-distributions/bash/main/bash-3.2/doc/bash.1), retrieved successfully; header `.TH BASH ... "GNU Bash-3.2"`. Relevant sections: Arrays, Word Splitting, Pathname Expansion, Parameter Expansion, Shell Builtin Commands. “Not supported” below is a source finding, not a locally captured diagnostic. Bash 5's compatibility modes do not remove modern builtins and are not a 3.2 proof.

| Trap | Repro command on a 3.2 host | Output here (or cited source) | Repo evidence |
|---|---|---|---|
| Scalar splitting remains bash semantics | `bash -c 'IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo "$n"'` | Not run; B32 Word Splitting defines IFS splitting, so the default-IFS result is `3`, unlike zsh | R1 |
| Ordinary indexed arrays are available, zero-based | `bash -c 'a=(x y z); printf "%s\n" "${a[0]}" "${a[1]}"'` | Not run; B32 Arrays explicitly defines zero-based integer indices: `x`, then `y` | R1/D4; arrays are within the selected floor |
| Unmatched glob remains literal with default options | `bash -c 'printf "%s\n" *.fgos_nomatchxyz'` | Not run; B32 Pathname Expansion says unchanged when no matches and `nullglob` is disabled | R1 |
| `mapfile` / `readarray` are unavailable | `bash -c 'type mapfile; type readarray'` | Not run; neither builtin exists in B32's builtin reference; do not infer availability from this host's bash 5 | R1 P9 explicitly excludes them |
| Associative arrays are unavailable | `bash -c 'declare -A ids'` | Not run; B32 documents `declare -a` indexed arrays and no `-A` option | R1 P9/D4 |
| `${v,,}` lowercase conversion is unavailable | `bash -c 'v=ABC; printf "%s\n" "${v,,}"'` | Not run; B32 Parameter Expansion has no comma case-conversion operator | R1 P9/D4 |

The same portable line loop was actually checked on bash 5, zsh and dash:

```sh
printf "%s\n" "a b" c | while IFS= read -r i; do printf "<%s>\n" "$i"; done
```

All three printed `<a b>\n<c>\n`, exit 0. B32 documents `read -r` and supports this syntax. The loop's body can run in a subshell under bash/dash; do not rely on its variable updates surviving after the pipeline. This is a list-processing example, not a new persistence convention.

### sh/dash — measured with `dash -c '…'`

`sh` is an interface name, not a guarantee of bash features. Here it resolves to dash; a bash-backed `/bin/sh` on another platform is not a reason to put bash-only syntax into an `#!/bin/sh` script.

| Trap | Repro command | Output here | Repo evidence |
|---|---|---|---|
| Unquoted scalar splits by default | `dash -c 'IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo "$n"'` | `3\n`, exit 0 | R1; R3 |
| No-match glob stays literal | `dash -c 'printf "%s\n" *.fgos_nomatchxyz'` | `*.fgos_nomatchxyz\n`, exit 0 | R1; R3 |
| `[[ … ]]` is not the POSIX test command | `dash -c '[[ x = x ]]'` | stderr `dash: 1: [[: not found`, exit 127 | R3; phase 2's planted `#!/bin/sh` / `[[` case |
| Bash array assignment is a parse error | `dash -c 'a=(x y z); printf "%s\n" "${a[1]}"'` | stderr `dash: 1: Syntax error: "(" unexpected`, exit 2 | R3; do not copy the agent bash-array rule into sh scripts |
| Bash parameter case conversion is unavailable | `dash -c 'v=ABC; printf "%s\n" "${v,,}"'` | stderr `dash: 1: Bad substitution`, exit 2 | R1 P9; R3 |

### fish — source-backed, **not installed here**

Sources **F33/F34**: [fish 3.3 language reference](https://fishshell.com/docs/3.3/language.html#variable-expansion), including command substitution, variables and wildcards; [fish 3.4 release notes](https://fishshell.com/docs/3.4/relnotes.html#fish-3-4-0-released-march-12-2022). Both retrieved successfully. F34 explicitly says `$(cmd)` was added in 3.4.0; it is incorrect to say all current fish versions reject it.

| Trap | Repro command on a fish host | Output here (or cited source) | Repo evidence |
|---|---|---|---|
| Scalars are not word-split | `fish -c 'set IDS "a b c"; count $IDS'` | Not run; F33: no word splitting, elements stay intact even with spaces: one element | R1's same-text/different-shell problem; R2 |
| Lists use `set`, not standalone POSIX assignment | `fish -c 'set IDS a b c; count $IDS'` versus `fish -c 'IDS="a b c"'` | Not run; F33 defines `set` and list values; first script has three elements, standalone assignment is not fish variable-setting syntax | R1/D2; no fish script is proposed for the tracked live scripts (R7) |
| Indexing starts at 1 | `fish -c 'set a x y z; printf "%s\n" $a[1]'` | Not run; F33 Index Range Expansion uses 1-based lists: first element `x` | R1 array-base trap; R2 |
| Old fish does not accept `$(…)` | `fish -c 'echo $(printf x)'` versus `fish -c 'echo (printf x)'` | Not run; F34: first syntax added in 3.4.0; F33 documents `(…)` | R2's sh hook scripts contain `$(…)`; they must keep their explicit interpreter |
| Unmatched wildcard is not bash's literal passthrough | `fish -c 'printf "%s\n" *.fgos_nomatchxyz'` | Not run; F33 Wildcards: unmatched expansions fail most commands; special exceptions such as `set`, `count` and `for` do not establish a general rule | R1 nomatch concern; R2/R3 |

### PowerShell — source-backed, **neither `pwsh` nor `powershell` installed here**

Pass each script below as one argv value after `pwsh -NoProfile -NonInteractive -Command`. They are PowerShell scripts, not snippets to interpolate into a POSIX double-quoted command. Sources: **PSQ**, [about_Quoting_Rules](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_quoting_rules?view=powershell-7.5); **PSE**, [about_Automatic_Variables — LASTEXITCODE](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_automatic_variables?view=powershell-7.5#lastexitcode); **PSA**, [about_Arrays](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_arrays?view=powershell-7.5). Retrieved successfully.

| Trap | Repro script (`-Command` argv) | Output here (or cited source) | Repo evidence |
|---|---|---|---|
| No POSIX scalar word-splitting; arrays are explicit | `$v = "a b c"; @($v).Count; @("a", "b", "c").Count` | Not run; PSA Array Subexpression Operator documents one versus multiple elements: counts `1` and `3`; not bash's `for … in $v` syntax | R1 boundary; R5 uses `[string[]]$Arguments` and splatting |
| Single quotes are literal; double quotes interpolate | `$v = 'world'; '$v'; "$v"` | Not run; PSQ defines verbatim versus expandable strings: literal `$v`, then `world` | R5; copying a POSIX escape recipe is not safe |
| Escape character is backtick, not POSIX backslash | ``$v = 'world'; "`$v"; "\$v"`` | Not run; PSQ: first string is literal `$v`; second contains a backslash followed by expanded `world` | R5's ``"`n"`` and quoted native arguments |
| Native exit code is `$LASTEXITCODE`, not `$?` | `& cmd.exe /c exit 7; $code = $LASTEXITCODE; Write-Output $code; exit $code` | Not run (Windows repro); PSE defines last native exit code; expected printed `7` and process exit 7. `$?` is a Boolean and can change after later commands | R5 captures the native code explicitly |
| Running a native command does not automatically propagate its code from every script | `& cmd.exe /c exit 7; Write-Output 'continued'; exit $LASTEXITCODE` | Not run; PSE documents how script invocation/`exit` affects exit-code propagation. Preserve/check native failure explicitly; do not equate `$ErrorActionPreference='Stop'` with checking every native exit | R5; installer checks tar's status |

These are language/documentation findings, not a promise that PowerShell-only agent seats are supported. Native argument forwarding also varies across Windows PowerShell 5.1 and PowerShell 7; this report does not certify a quoting scheme across all versions.

### Git Bash on Windows — source-backed, **not a Windows run**

Git Bash has bash language semantics plus a Windows/MSYS boundary. Sources **GB**: [Git for Windows FAQ](https://gitforwindows.org/faq.html); **MP**, [MSYS2 filesystem paths](https://www.msys2.org/docs/filesystem-paths/); **GE**, [Git gitattributes source, End-of-line conversion](https://raw.githubusercontent.com/git/git/master/Documentation/gitattributes.adoc). Retrieved successfully. MP describes the shared MSYS-style path boundary, not an installed Git Bash version certification.

| Trap | Repro command on Git Bash | Output here (or cited source) | Repo evidence |
|---|---|---|---|
| Shell paths and Windows native paths are different spellings | `bash -c 'cygpath -u "C:\foo"; cygpath -m /c/foo'` | Not run; MP demonstrates `C:\foo` → `/c/foo`; reverse mixed form is `C:/foo` | R6; project-local pin values are machine/platform-specific |
| MSYS may rewrite argv sent to native `.exe` programs, even when shell-quoted | `bash -c 'python.exe -c "import sys; print(sys.argv[1:])" --dir=/foo'` | Not run; MP's native Python example rewrites `/foo` into a Windows path. It documents `MSYS2_ARG_CONV_EXCL=--dir=` for deliberate exclusion; quoting alone does not turn off that conversion | R6; no Linux result is claimed as Windows argv proof |
| CRLF can break shell syntax, not merely display | `bash -c $'if true; then\r\necho ok\r\nfi\r\n'` | No Git Bash execution; GE explains CRLF checkout conversion. Same exact CRLF script argv measured under local bash 5: exit 2, `syntax error: unexpected end of file from 'if' command on line 1` | R6: `*.sh text eol=lf` already prevents this class in tracked shell files |
| A successful command can still carry a CR byte in an argument | `bash -c $'echo ok\r\n'` | No Git Bash execution; local bash/dash/zsh each returned bytes `ok\r\n`, exit 0. This is Linux corroboration of the CR byte hazard, not a Windows transcript | R6; don't strip all CR bytes indiscriminately from generated `.cmd` files |

The `$'…'` in these two CRLF repros is an outer bash convenience to build one argv element containing real carriage returns. The local measurement used Python strings with actual `\r\n` bytes directly, not a temporary file. With the CRLF control-flow script, zsh returned exit 1 (`parse error near '\n'`), dash exit 2 (`end of file unexpected (expecting "then")`). The byte effect is not fixed by pinning to bash.

## 3. Per-CLI shell-pin facts

**Interpretation:** `cannot pin` means no verified **project-file setting that pins normal model shell tool execution to an external bash executable** in the inspected version. It does not mean the CLI cannot ever run `bash -c` explicitly. Tool arguments, global configuration, interactive `!`, a hook's own `/bin/sh`, and an LLM promising to use bash are not project-level pins.

| CLI | Shell its tool uses by default | Project-level setting that pins it (file, key, accepted value) | Machine-local variant | Verified how |
|---|---|---|---|---|
| Claude Code 2.1.337 | Unix candidate selection prefers a valid bash/zsh override, then valid `$SHELL`, then detected bash/zsh paths. Windows has separate Git Bash/PowerShell handling. | **Candidate supported:** `.claude/settings.json` → `env.CLAUDE_CODE_SHELL`, a string naming a valid bash/zsh executable. fgOS's intended value is the absolute resolved bash path, `/usr/bin/bash` here; use the local file next column. Not a flags string or prefix. | `.claude/settings.local.json` → `env.CLAUDE_CODE_SHELL`. This is the plan's preferred machine-local location. | Installed binary's `N9t`, shell-candidate generator and `p()` consume the env key and probe `--version`; help exposes project/local setting sources. **No project-file/live tool proof here.** Trust restriction below must be handled before claiming success. |
| Codex 0.166.0 | Version-matched source: Unix account `pw_shell` → supported shell detection, then platform fallback; Windows prefers PowerShell. The model may select a per-call shell for `exec_command`. | **Cannot pin.** `.codex/config.toml` has `allow_login_shell` and `shell_environment_policy`; neither selects the interpreter. No `shellPath`, `shell_path`, or default-shell executable setting in the versioned schema. `.codex/hooks.json` controls hooks, not tool interpreter selection. | No discovered machine-local project shell-pin setting. `~/.codex/config.toml` is global and does not add the missing key. | `codex --help`, installed binary field scan, complete 0.166.0 config schema and shell selection/`unified_exec` source. `set.SHELL` is a child-env value, not a selection pin. **No live tool run.** Phase 5 target. |
| agy 1.5.24 | **Current POSIX tool default not established by a live run or authoritative public default statement.** Binary contains `/bin/bash`, `/bin/zsh`, terminal `shell_name`/`shell_path` protocol fields and Windows PowerShell references. Those strings are not proof of selection order. | **Cannot pin through the documented settings contract.** Published settings schema has no shell executable/path/env selection key. fgOS writes `.agents/hooks.json`, whose hook commands do not set the model tool's interpreter. | No discovered in-repository local shell-pin file. Documented CLI settings are `~/.gemini/antigravity-cli/settings.json`; project permission state may live under the home directory, not an eligible project pin. | `agy --help`, its embedded reference, published full reference/settings schema, and bounded binary inspection. `--settings` is session-only and accepts documented settings, not a hidden shell pin. **No live tool run; POSIX default remains a named gap.** Phase 5 target. |
| omp 18.11.2 | Plain model `bash` calls: embedded brush `Shell`, not the external `$SHELL` interpreter. External services/terminals/`!` use resolved shell config; Unix resolver honors executable bash/zsh `$SHELL` and then finds bash/sh. | **Cannot pin plain model calls via the found key.** `.omp/config.yml` → `shellPath: /usr/bin/bash` is a real project setting, accepted as an existing executable path string, but selects the **external** shell only. `.omp/settings.json` is legacy project input, not a new recommended write target. | No `config.local.yml`/`settings.local.json` variant established. `.omp/config.yml` itself may be kept local by the project. That does not change the key's scope. | Versioned 18.11.2 docs explicitly distinguish external shell/embedded brush; installed `getShellConfig`, `_b`/`executeBash`, and `BashTool` caller corroborate it. Plain tool caller does not pass `useUserShell: true`; `_b` sends the command to native `Shell.run`. **No live tool run.** Phase 5 target unless a genuine setting is found. |
| pi 1.3.0 | Unix built-in `bash`: `/bin/bash`, then bash on PATH, then `sh`; does not choose zsh because `$SHELL` says zsh. Extensions can replace tool operations. | **Supported:** `.pi/settings.json` → `shellPath`, string path to executable (leading `~` supported by settings normalization); write the absolute resolved bash path. | No documented `.pi/settings.local.json`. The one project file is the available project-local surface. | Installed complete settings/configuration/shell/Windows docs, `dist/utils/shell.js`, `core/tools/bash.js`, and read-only backend executions below. **No project-file loading or model-backed CLI proof.** Remains debt-ok per plan. |

### Claude: important trust and failure qualifications

The installed binary includes both `.claude/settings.json` and `.claude/settings.local.json` setting sources. Its shell selector calls `N9t("CLAUDE_CODE_SHELL")` before considering `$SHELL`; candidates must be bash/zsh paths and pass a version probe. An invalid override logs that it is falling back to detection. Therefore the plan's doctor must verify executable bash identity, not trust the mere presence of an env string.

Separately, the binary's project-env filter warns that in a folder whose trust has not been established, a session unable to show a trust dialog can use only a short list of environment variables/values from project/local settings. Do **not** assume `-p` makes the proposed pin effective in a fresh scratch folder. The live proof needs an explicitly established, authorized project-trust posture. No global trust or config was changed in this assignment. Neither `CLAUDE_CODE_SHELL_PREFIX` nor `CLAUDE_CODE_GIT_BASH_PATH` is the Unix project pin: the former is a command prefix; the latter is the Windows Git Bash path.

### Codex: why the tempting environment setting is not the answer

The versioned schema defines `shell_environment_policy` as the policy for building a spawned process's environment, and `allow_login_shell` as whether the model can request login mode. The source `get_user_shell_path` calls `getpwuid_r` and reads `pw_shell`. `unified_exec` separately accepts `args.shell` per tool call and otherwise uses the session shell. None is a project-file mandate to use the absolute bash selected by fgOS.

This corrects the discussion's provisional inference from binary strings. A child with `SHELL=/usr/bin/bash` can still be running zsh; printing `$SHELL` alone proves nothing. Conversely, this account's bash can print `3` under an inherited `SHELL=/usr/bin/zsh` without any pin. No account/login-shell mutation is authorized or proposed.

### OMP: avoid a false positive in phase 3

18.11.2's documented setting description is: “External shell for services, terminals, and `!`; plain bash tool calls use embedded brush.” The installed executor obtains shell config, but normal noninteractive tool calls instantiate a native `Shell` with `sessionEnv`, `snapshotPath`, and minimizer, then invoke `run({ command, ... })`; they do not spawn the configured executable as the command interpreter. The `useUserShell` path is separate, and the normal `BashTool` does not request it. Its ACP terminal and explicit interactive paths are also separate.

Thus neither an effective `shellPath` config read nor an embedded engine returning `3` proves external-bash pinning. Do not report the process's `SHELL` env or an embedded engine's bash-compatible version variable as OS interpreter identity. A fallback must be calibrated to the actual engine; do not assert that its default has zsh's scalar-splitting behavior. No extra prefix, extension replacement, or global override was designed here to force a pin outside D1.

### Pi: actual installed backend probe, without filesystem writes

With `SHELL=/usr/bin/zsh`, Node imported the installed `getShellConfig` and `createLocalBashOperations` and executed their real child-process backend. Script:

```sh
printf "BASH=<%s> ZSH=<%s>\n" "$BASH_VERSION" "$ZSH_VERSION"
IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done
printf "iterations=%s\n" "$n"
```

| Supplied backend option | Resolved argv | Observed output | Exit |
|---|---|---|---|
| `shellPath` unset | `/bin/bash -c <script>` | `BASH=<5.3.9(1)-release> ZSH=<>\niterations=3\n` | 0 |
| `shellPath: "/usr/bin/bash"` | `/usr/bin/bash -c <script>` | `BASH=<5.3.9(1)-release> ZSH=<>\niterations=3\n` | 0 |
| Negative control: `shellPath: "/usr/bin/zsh"` | `/usr/bin/zsh -c <script>` | `BASH=<> ZSH=<5.9>\niterations=1\n` | 0 |

This directly verifies that the installed backend honors its option; it does not establish `.pi/settings.json` loading/trust, fgOS installation wiring, extension compatibility, or a model-backed CLI session. Pi's settings manager passes its normalized `shellPath` to built-in bash construction; project config loads only after trust. Its docs say print/JSON/RPC without a trust decision skips protected project settings by default; `--approve` is a one-run trust decision, not permission to modify the global trust file.

## 4. Windows facts — all runtime behavior unverified on Windows

| CLI | Source-backed Windows note | What is not established |
|---|---|---|
| Claude Code | Installed binary checks `CLAUDE_CODE_GIT_BASH_PATH`, expects an absolute bash/sh executable path, searches standard Git for Windows locations, and exposes separate PowerShell availability logic. | No Windows project-local pin, Git Bash tool transcript, or PowerShell-only seat proof. This version's message says Git for Windows **or** PowerShell can satisfy startup; don't generalize older “Git Bash always required” wording. |
| Codex | 0.166.0 shell detection prefers PowerShell, with ultimate `cmd.exe` fallback; `powershell_shell_version` appears as a feature flag, not an absolute bash pin. | No project config forcing Git Bash or validated bash pin on native Windows. WSL is a separate Unix environment. |
| agy | Installed binary has `powershell.exe` and a historical 1.0.10 release-note entry saying shell resolution defaulted to PowerShell. | This is not a verified 1.5.24 Windows default or a project bash pin. No current authoritative default-selection statement was found in the inspected public reference. |
| omp | Its external Windows resolver searches Git Bash locations, `bash.exe`/`sh.exe`, then `ComSpec`/`cmd.exe`; plain tool execution remains the embedded-engine distinction described above. | No live Windows result; no proof `shellPath` changes plain model-tool interpretation. |
| pi | Installed Windows docs and resolver: explicit `shellPath`, known Git Bash locations, then `bash.exe` on PATH. Optional native-Windows `powershell` tool resolves `pwsh.exe` before `powershell.exe`. Legacy WSL bash paths use stdin transport instead of `-c`. | No Windows CLI transcript; no automatic claim that a bash setting pins the separate `powershell` tool. |

PowerShell-only runtime policy remains the plan's named debt under `p-ffz65fjo6u`. This report changes no support declaration or trust boundary.

## 5. Reproducible source coordinates

External pages below were retrieved in this run. Versioned sources take precedence over mutable `main` documentation where a versioned equivalent was available.

- **Codex 0.166.0:** [config schema](https://raw.githubusercontent.com/openai/codex/rust-v0.166.0/codex-rs/core/config.schema.json), [shell detection](https://raw.githubusercontent.com/openai/codex/rust-v0.166.0/codex-rs/shell-command/src/shell_detect.rs), [unified exec handler](https://raw.githubusercontent.com/openai/codex/rust-v0.166.0/codex-rs/core/src/tools/handlers/unified_exec.rs). Inspect `get_user_shell_path`, `default_user_shell_from_path`, and the `args.shell`/`session_shell` selection. The config schema's only top-level shell keys are `allow_login_shell` and `shell_environment_policy`.
- **agy:** [full public CLI reference](https://antigravity.google/docs/cli/reference.md), [settings](https://antigravity.google/docs/settings/?tab=cli), [published JSON schema](https://antigravity.google/schemas/v1/settings.json). No shell-path or env pin key in the schema. The installed binary embeds the same reference route and home-directory settings path. Its terminal protocol fields `shell_path`/`shellPath` are not evidence those names are accepted as CLI settings.
- **OMP 18.11.2:** [settings](https://raw.githubusercontent.com/can1357/oh-my-pi/v18.11.2/docs/settings.md), [bash executor](https://raw.githubusercontent.com/can1357/oh-my-pi/v18.11.2/packages/coding-agent/src/exec/bash-executor.ts). Installed binary's embedded source paths include `packages/utils/src/procmgr.ts`, `packages/coding-agent/src/config/settings.ts`, `packages/coding-agent/src/tools/bash.ts`, and `packages/coding-agent/src/exec/bash-executor.ts`.
- **Pi 1.3.0 local package:** under `$HOME/.pi/agent/install/releases/1.3.0/node_modules/@earendil-works/pi-coding-agent/`: complete `README.md`, `docs/settings.md`, `docs/configuration.md`, `docs/shell-aliases.md`, `docs/security.md`, `docs/windows.md`; executable owners `dist/utils/shell.js:getShellConfig`, `dist/core/tools/bash.js:createLocalBashOperations`, `dist/core/settings-manager.js:getShellPath`, `dist/core/agent-session.js` built-in bash configuration. These local source files, not an unrelated Pi version, supplied the backend probe.
- **Claude local binary:** `$HOME/.local/bin/claude` resolves to `$HOME/.local/share/claude/versions/2.1.337`; inspect embedded `N9t("CLAUDE_CODE_SHELL")`, `async function p()` near the “Using shell override” message, and the “only a short list of variables” project-env warning. Public env docs returned HTTP 403 in this environment, so they are not represented as retrieved proof.

Binary identity for repeating bounded UTF-8/byte-string inspection (SHA-256; no credentials or user config contents were read):

| CLI | SHA-256 |
|---|---|
| Claude | `e102f5752019657477a0f39f9c8eed2bab7bf99e6adbbe4be10f939a8990e282` |
| Codex | `b8a11fedf24b2dfb59a70c9e52b030f9a508dcd49cd2dd0d41956f4c785156b8` |
| agy | `4ac9bb6eb4814e0e9ecaa24b0b053214274cf17913e0395b288ed787f7fb29b9` |
| omp | `d7d68a2abda24d61870ef2b1943b3fc7bda236d0b98f9eed01b48d8e4d5ffdc7` |

Useful installed-binary byte offsets for this exact digest: Claude's selector at approximately `356245022`, project-env warning at `351844879`; OMP shell resolver at `146845401`, plain executor branch at `159234001`, native `Shell` export at `166380978`; agy's embedded reference at approximately `115096000`, terminal protocol fields at `122995849`. Offsets are evidence coordinates for this snapshot, not durable APIs. String presence alone was never treated as proof of an accepted config key.

## 6. Handoff, verification and remaining blocker

### Ready facts for later phases

- Phase 3 can reuse the existing hook-table writer rather than add another installation door. Current outputs are `.claude/settings.json`, `.codex/hooks.json`, `.agents/hooks.json`, `.omp/extensions/fgos-hooks.ts`, `.pi/extensions/fgos-hooks.ts`. Only Claude/Pi have an established project pin candidate for their normal model tool. OMP's external-shell config is not equivalent.
- Preserve the intended Claude machine-local placement and fill-only semantics. Validate the actual bash executable/version and verify trust-dependent application. Do not silently replace a custom valid bash pin.
- Phase 4's rule can name bash 3.2 as the intended pinned floor, but must retain its approved fallback qualification. It must not falsely tell Codex/agy/OMP that their unpinned tool necessarily runs that external bash.
- Phase 5 remains necessary for Codex, agy and the inspected OMP plain-tool path. Reuse the existing guard/tokenizer/prefilter; a word-split-only command contains no existing delete keywords, so the current prefilter cannot be assumed to reach a new trap check. Calibrate the fallback to each real interpreter and do not block legitimate scalar iteration merely because a bash example elsewhere splits differently.
- The tracked-script check is a separate layer: `sh` scripts remain POSIX; an agent-tool pin does not change their shebang. Existing `.gitattributes` already owns LF enforcement intent; do not broaden this phase into line-ending or Windows runtime changes.
- Prior art checked: the plan's existing fill-only hook table, wrappers and extension boundary were read; `git log -S CLAUDE_CODE_SHELL -- packages/distribution` returned no prior distribution pin. No new runtime mechanism was designed or implemented.

### Verification performed

- Read the complete plan, phase file and settled discussion before writing.
- Executed the local zsh/bash/dash repro matrix and byte-preserving CRLF probes. Every trap row above carries a command/script and measured output or an explicit source-backed finding.
- Inspected all five installed CLI help/version outputs, relevant source/binary evidence, and the tracked shell-script inventory.
- Ran the real Pi local shell backend with inherited zsh, positive bash selection, and a negative zsh control; all children exited and no background process was started.
- `test -s` passed; a report-only scan passed all 14 local path links, required shell/CLI labels, and Markdown table widths. `git diff --check` passed. No product symbols changed, so GitNexus impact/detect-changes and code test suites are not claimed as relevant proof of this research document. Nothing was staged or committed.
- The requested MDView CLI preview was attempted for this file, but returned `attempt to write a readonly database` (SQLite error 8). No preview URL was obtained; no database permission or configuration was changed to work around confinement.

### Blocked proof and required write scope

The phase explicitly requires each CLI to run in a scratch project under `.fgos/runtime/tmp/` **with project settings in place**. The assignment explicitly allows only this report file. Creating a scratch directory's settings, agent runtime files or trust state would violate that scope. No namespace trick, home-config change, or existing-project config mutation was used to evade it.

To finish that step, the runner/lead must authorize a confined scratch subtree, for example `.fgos/runtime/tmp/agent-shell-pins-producer-1/`, for per-CLI project settings and disposable runtime state. Keep any required agent state inside the same authorized scratch area through supported CLI options; if a CLI cannot run without writing outside it, stop and identify those paths rather than modifying a person's config. No such outside write was attempted here. Pi may remain facts-only as debt-ok, but the core Claude/Codex/agy/OMP live observations are still missing.

Required live records: actual interpreter identity/path plus version and the ID-loop output, setting source/trust posture, CLI version, exit status, and a control showing the probe is sensitive to shell choice. For Codex, account-based resolution and per-call shell arguments must be distinguished from the inherited `SHELL` value. For OMP, distinguish the embedded normal tool from external terminals/`!`. agy's current POSIX default remains to be observed. These gaps cannot honestly be marked green from source inspection alone.

**Phase status: blocked on scratch-project verification scope, not on an owner design decision.** The report is usable research input; it is not a claim that phase 1's live-verification step or the plan's shell pins have shipped.

### Lead disposition (2026-12-05)

Accepted as phase 1's deliverable. The phase's Verify bar is met: every trap row carries a repro and a measured output
or a cited source, and every CLI row names a file and key or says `cannot pin` with its evidence. The missing
scratch-project live observations move to phase 6, which owns the live per-CLI proofs of criteria 2 and 6 and runs
them in a scratch subtree the lead widens for it. Consequences for later phases: phase 5 stays (codex, agy and the omp
plain-tool path cannot pin); phase 3 pins Claude Code, and pi as debt-ok; phase 5 must make the word-split case reach
the guard, because the current delete-keyword prefilter does not.
