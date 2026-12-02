//! Workspace stable shims (`.fgos/installation/bin/`).
//!
//! `fgctl` writes the same small launcher in two forms next to
//! `activation.json`: a POSIX `sh` script (Linux, macOS, Git Bash) and a `.cmd`
//! batch file (PowerShell and `cmd.exe`, no `sh` needed). Both read the
//! activation binding at run time, refuse unless its `status` is `ready`, and
//! exec the active release's entry. The bodies are pure data so every platform's
//! shim can be generated and checked from any machine.

use std::path::{Path, PathBuf};

/// The project shim relative to the project root, with forward slashes: the form shell commands, hook
/// tables and generated extension text carry.
pub const PROJECT_SHIM_RELATIVE: &str = ".fgos/installation/bin/fgos";

/// The project's own `fgos` shim under `root`: the stable path that outlives an upgrade, which every agent
/// hook and the launcher run.
pub fn project_shim_path(root: &Path) -> PathBuf {
    root.join(".fgos")
        .join("installation")
        .join("bin")
        .join("fgos")
}

/// Names of the launchers the release tree exposes under `bin/`.
const ENTRY_FGOS: &str = "fgos";
const ENTRY_FGOS_RUNNER: &str = "fgos-runner";

/// The `sh` launcher for `entry` (`fgos` or `fgos-runner`). It runs on every
/// fgOS call, agent hooks included, so it starts no helper program: the
/// activation file is read with shell builtins only (no `dirname`, `sed`,
/// `head` or `tr`), and the shell `exec`s the entry. Reading rules: the first
/// line of the form `"<key>": "<value>"` (spaces around the colon, trailing
/// commas and a trailing carriage return allowed) gives the value; carriage
/// returns inside it are dropped. Reading stops once both `status` and
/// `artifactDigest` are found. The release is resolved solely as
/// `<stateRoot>/releases/<artifactDigest>` (or `sha256-<hex>`), requiring a
/// `sha256:` digest with 64 lowercase hex digits, an absolute state root, and
/// a resolved release outside the project; `releasePath` is never read. Every
/// name the shim sets starts with `_fgos_`, so a caller's exported variables
/// reach the entry unchanged; a lost carriage-return byte (a tool that strips
/// a lone CR) only stops the CR handling, never the loop.
fn sh_body(entry: &str) -> String {
    let body = format!(
        r#"#!/bin/sh
# fgOS workspace stable shim -- written by fgctl. Do not hand-edit; run
# `fgctl repair` to regenerate it.
set -eu
case $0 in */*) _fgos_self_dir=${{0%/*}} ;; *) _fgos_self_dir=. ;; esac
_fgos_activation="$_fgos_self_dir/../activation.json"
[ -f "$_fgos_activation" ] || {{ echo "fgos: no active runtime -- run fgctl init" >&2; exit 3; }}
[ -r "$_fgos_activation" ] || {{ echo "fgos: activation.json is not readable -- run fgctl repair" >&2; exit 3; }}
_fgos_cr='CR'
# _fgos_value KEY LINE: sets $_fgos_value from a line `"KEY": "VALUE"`; false otherwise.
_fgos_value() {{
  _fgos_v=${{2%"$_fgos_cr"}}
  _fgos_v=${{_fgos_v#"${{_fgos_v%%[![:space:]]*}}"}}
  case $_fgos_v in "\"$1\""*) _fgos_v=${{_fgos_v#"\"$1\""}} ;; *) return 1 ;; esac
  _fgos_v=${{_fgos_v#"${{_fgos_v%%[![:space:]]*}}"}}
  case $_fgos_v in :*) _fgos_v=${{_fgos_v#:}} ;; *) return 1 ;; esac
  _fgos_v=${{_fgos_v#"${{_fgos_v%%[![:space:]]*}}"}}
  case $_fgos_v in \"*) _fgos_v=${{_fgos_v#\"}} ;; *) return 1 ;; esac
  while :; do case $_fgos_v in *,) _fgos_v=${{_fgos_v%,}} ;; *) break ;; esac; done
  case $_fgos_v in *\") _fgos_v=${{_fgos_v%\"}} ;; *) return 1 ;; esac
  [ -z "$_fgos_cr" ] || while :; do case $_fgos_v in *"$_fgos_cr"*) _fgos_v=${{_fgos_v%%"$_fgos_cr"*}}${{_fgos_v#*"$_fgos_cr"}} ;; *) break ;; esac; done
  _fgos_value=$_fgos_v
}}
_fgos_status= _fgos_digest= _fgos_found_status= _fgos_found_digest=
while IFS= read -r _fgos_line || [ -n "$_fgos_line" ]; do
  if [ -z "$_fgos_found_status" ] && _fgos_value status "$_fgos_line"; then _fgos_status=$_fgos_value; _fgos_found_status=1; fi
  if [ -z "$_fgos_found_digest" ] && _fgos_value artifactDigest "$_fgos_line"; then _fgos_digest=$_fgos_value; _fgos_found_digest=1; fi
  [ -z "$_fgos_found_status" ] || [ -z "$_fgos_found_digest" ] || break
done < "$_fgos_activation"
[ "$_fgos_status" = "ready" ] || {{ echo "fgos: active runtime is not ready ($_fgos_status) -- run fgctl repair" >&2; exit 3; }}
case $_fgos_digest in sha256:*) _fgos_hex=${{_fgos_digest#sha256:}} ;; *) _fgos_hex= ;; esac
case $_fgos_hex in *[!0-9a-f]*) _fgos_hex= ;; esac
[ ${{#_fgos_hex}} -eq 64 ] || {{ echo "fgos: activation.json artifactDigest is missing or malformed -- run fgctl repair" >&2; exit 3; }}
_fgos_nonblank() {{ case $1 in *[![:space:]]*) return 0 ;; esac; return 1; }}
if _fgos_nonblank "${{FGOS_STATE_ROOT-}}"; then _fgos_store=$FGOS_STATE_ROOT
elif _fgos_nonblank "${{FGOS_STATE_HOME-}}"; then _fgos_store=$FGOS_STATE_HOME
elif _fgos_nonblank "${{XDG_STATE_HOME-}}"; then _fgos_store=$XDG_STATE_HOME/fgos
elif [ "${{HOME+set}}" = set ]; then _fgos_store=${{HOME:+$HOME/}}.local/state/fgos
elif [ "${{USERPROFILE+set}}" = set ]; then _fgos_store=${{USERPROFILE:+$USERPROFILE/}}.local/state/fgos
else _fgos_store=.local/state/fgos
fi
while :; do case $_fgos_store in *\\*) _fgos_store=${{_fgos_store%%\\*}}/${{_fgos_store#*\\}} ;; *) break ;; esac; done
case $_fgos_store in
  /*) ;;
  *) echo "fgos: the state root $_fgos_store is not an absolute path -- run fgctl repair" >&2; exit 3 ;;
esac
_fgos_release=$_fgos_store/releases/$_fgos_digest
[ -d "$_fgos_release" ] || _fgos_release=$_fgos_store/releases/sha256-$_fgos_hex
_fgos_inst_dir=$(CDPATH= cd -P -- "$_fgos_self_dir/.." 2>/dev/null && pwd -P) || _fgos_inst_dir=
case $_fgos_inst_dir in
  */.fgos/installation) _fgos_project=${{_fgos_inst_dir%/.fgos/installation}} ;;
  *) _fgos_project=${{_fgos_inst_dir%/*}} ;;
esac
_fgos_release_real=$(CDPATH= cd -P -- "$_fgos_release" 2>/dev/null && pwd -P) || _fgos_release_real=
_fgos_bin_real=$(CDPATH= cd -P -- "$_fgos_release/bin" 2>/dev/null && pwd -P) || _fgos_bin_real=
[ -n "$_fgos_project" ] || {{ echo "fgos: cannot resolve the project root of this shim -- run fgctl repair" >&2; exit 3; }}
if [ "$_fgos_project" != / ]; then
  case $_fgos_release_real in
    "$_fgos_project"|"$_fgos_project"/*)
      echo "fgos: refusing active release inside project ($_fgos_release_real) -- run fgctl repair" >&2
      exit 3
      ;;
  esac
  case $_fgos_bin_real in
    "$_fgos_project"|"$_fgos_project"/*)
      echo "fgos: refusing active release inside project ($_fgos_bin_real) -- run fgctl repair" >&2
      exit 3
      ;;
  esac
fi
_fgos_entry="$_fgos_release/bin/{entry}"
if [ ! -x "$_fgos_entry" ] && [ -x "${{_fgos_entry}}.exe" ]; then
  _fgos_entry="${{_fgos_entry}}.exe"
fi
[ -x "$_fgos_entry" ] || {{ echo "fgos: active release entry not found: $_fgos_entry -- run fgctl repair" >&2; exit 3; }}
exec "$_fgos_entry" "$@"
"#
    );
    // A literal carriage return: the only way a POSIX shell names one
    // without running a program.
    body.replacen("_fgos_cr='CR'", "_fgos_cr='\r'", 1)
}

/// The `.cmd` launcher. `target` is the release-relative Windows file it runs
/// (`bin\fgos.exe`, or `bin\fgos-runner.cmd`); `via_call` is true for a batch
/// target, which must be `call`ed so control returns here.
///
/// Parsing notes, since `cmd.exe` has no JSON reader: `activation.json` is
/// written by `serde_json`'s pretty printer, so each value sits on its own line
/// as `  "key": "value",`. `findstr` picks the key's line, delayed expansion
/// (enabled only after the lines and state-root env vars are read, so a `!` in
/// a path survives) strips the key, the quotes and the comma, validates
/// `artifactDigest` (`sha256:` + 64 hex digits) and an absolute state root,
/// resolves `<stateRoot>\releases\sha256-<hex>`, and refuses if it lies inside
/// the project. The resolved entry is handed back through `endlocal` before
/// the launch so the caller's own arguments are never subject to delayed
/// expansion (a `!` in an argument stays a `!`).
fn cmd_body(target: &str, via_call: bool) -> String {
    let launch = if via_call {
        r#"call "%FGOS_SHIM_ENTRY%" %*"#
    } else {
        r#""%FGOS_SHIM_ENTRY%" %*"#
    };
    let lines = [
        "@echo off",
        "rem fgOS workspace stable shim -- written by fgctl. Do not hand-edit; run",
        "rem `fgctl repair` to regenerate it.",
        "setlocal EnableExtensions DisableDelayedExpansion",
        r#"set "ACTIVATION=%~dp0..\activation.json""#,
        r#"if not exist "%ACTIVATION%" ("#,
        "  >&2 echo fgos: no active runtime -- run fgctl init",
        "  exit /b 3",
        ")",
        r#"for %%I in ("%~dp0..") do set "INST_DIR=%%~fI""#,
        r#"for %%I in ("%~dp0..\..") do set "PARENT2=%%~fI""#,
        r#"set "STORE=""#,
        r#"if defined FGOS_STATE_ROOT set "STORE=%FGOS_STATE_ROOT%""#,
        r#"if not defined STORE if defined FGOS_STATE_HOME set "STORE=%FGOS_STATE_HOME%""#,
        r#"if not defined STORE if defined XDG_STATE_HOME set "STORE=%XDG_STATE_HOME%\fgos""#,
        r#"if not defined STORE if defined HOME set "STORE=%HOME%\.local\state\fgos""#,
        r#"if not defined STORE if defined USERPROFILE set "STORE=%USERPROFILE%\.local\state\fgos""#,
        r#"if not defined STORE set "STORE=.local\state\fgos""#,
        r#"set "STATUS_LINE=""#,
        r#"set "DIGEST_LINE=""#,
        r#"for /f "usebackq delims=" %%L in (`findstr /r /c:"^ *.status.:" "%ACTIVATION%"`) do if not defined STATUS_LINE set "STATUS_LINE=%%L""#,
        r#"for /f "usebackq delims=" %%L in (`findstr /r /c:"^ *.artifactDigest.:" "%ACTIVATION%"`) do if not defined DIGEST_LINE set "DIGEST_LINE=%%L""#,
        "setlocal EnableDelayedExpansion",
        r#"if not defined STATUS_LINE ("#,
        "  >&2 echo fgos: activation.json has no status -- run fgctl repair",
        "  exit /b 3",
        ")",
        r#"set "STATUS=!STATUS_LINE:*: =!""#,
        r#"set "STATUS=!STATUS:"=!""#,
        r#"if "!STATUS:~-1!"=="," set "STATUS=!STATUS:~0,-1!""#,
        r#"if /i not "!STATUS!"=="ready" ("#,
        "  >&2 echo fgos: active runtime is not ready ^(!STATUS!^) -- run fgctl repair",
        "  exit /b 3",
        ")",
        r#"if not defined DIGEST_LINE goto bad_digest"#,
        r#"set "DIGEST=!DIGEST_LINE:*: =!""#,
        r#"set "DIGEST=!DIGEST:"=!""#,
        r#"if "!DIGEST:~-1!"=="," set "DIGEST=!DIGEST:~0,-1!""#,
        r#"if not "!DIGEST:~0,7!"=="sha256:" goto bad_digest"#,
        r#"set "HEX=!DIGEST:~7!""#,
        r#"if not defined HEX goto bad_digest"#,
        r#"if not "!HEX:~64!"=="" goto bad_digest"#,
        r#"if "!HEX:~63,1!"=="" goto bad_digest"#,
        r#"set "REST=!HEX!""#,
        r#"for %%C in (0 1 2 3 4 5 6 7 8 9 a b c d e f) do if defined REST set "REST=!REST:%%C=!""#,
        r#"if defined REST goto bad_digest"#,
        r#"set "STORE=!STORE:/=\!""#,
        r#"if "!STORE:~0,4!"=="\\?\" set "STORE=!STORE:~4!""#,
        r#"set "ABS=""#,
        r#"if "!STORE:~1,2!"==":\" set "ABS=1""#,
        r#"if "!STORE:~0,2!"=="\\" set "ABS=1""#,
        r#"if not defined ABS ("#,
        "  >&2 echo fgos: the state root !STORE! is not an absolute path -- run fgctl repair",
        "  exit /b 3",
        ")",
        r#"for %%I in ("!STORE!\releases\sha256-!HEX!") do set "RELEASE=%%~fI""#,
        r#"if "!RELEASE:~-1!"=="\" set "RELEASE=!RELEASE:~0,-1!""#,
        r#"set "PROJ=!PARENT2!""#,
        r#"if /i "!INST_DIR:~-18!"=="\.fgos\installation" set "PROJ=!INST_DIR:~0,-18!""#,
        r#"if "!PROJ:~-1!"=="\" set "PROJ=!PROJ:~0,-1!""#,
        r#"if defined PROJ ("#,
        r#"  if /i "!RELEASE!"=="!PROJ!" goto inside_project"#,
        r#"  for /f "delims=" %%P in ("!PROJ!\") do ("#,
        r#"    set "TAIL=!RELEASE:%%~P=!""#,
        r#"    if /i not "!TAIL!"=="!RELEASE!" if /i "!RELEASE!"=="%%~P!TAIL!" goto inside_project"#,
        r#"  )"#,
        r#")"#,
        &format!(r#"set "ENTRY=!RELEASE!\{target}""#),
        r#"if not exist "!ENTRY!" ("#,
        "  >&2 echo fgos: active release entry not found: !ENTRY! -- run fgctl repair",
        "  exit /b 3",
        ")",
        r#"endlocal & set "FGOS_SHIM_ENTRY=%ENTRY%""#,
        launch,
        "exit /b %ERRORLEVEL%",
        ":bad_digest",
        "  >&2 echo fgos: activation.json artifactDigest is missing or malformed -- run fgctl repair",
        "  exit /b 3",
        ":inside_project",
        "  >&2 echo fgos: refusing active release inside project ^(!RELEASE!^) -- run fgctl repair",
        "  exit /b 3",
    ];
    let mut body = lines.join("\r\n");
    body.push_str("\r\n");
    body
}

/// One launcher file under `.fgos/installation/bin/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShim {
    /// File name inside `bin/`.
    pub name: &'static str,
    pub body: String,
    /// True when the file is needed on every host that runs a Windows shell
    /// (`.cmd`); false for the `sh` pair, which a Windows host only needs for
    /// Git Bash.
    pub windows_shell: bool,
}

/// Every launcher `fgctl` writes, on every host (the directory is
/// workspace-local and gitignored, and a checkout shared between WSL/Git Bash
/// and PowerShell needs both forms).
pub fn workspace_shims() -> Vec<WorkspaceShim> {
    vec![
        WorkspaceShim {
            name: "fgos",
            body: sh_body(ENTRY_FGOS),
            windows_shell: false,
        },
        WorkspaceShim {
            name: "fgos-runner",
            body: sh_body(ENTRY_FGOS_RUNNER),
            windows_shell: false,
        },
        WorkspaceShim {
            name: "fgos.cmd",
            body: cmd_body(r"bin\fgos.exe", false),
            windows_shell: true,
        },
        WorkspaceShim {
            name: "fgos-runner.cmd",
            body: cmd_body(r"bin\fgos-runner.cmd", true),
            windows_shell: true,
        },
    ]
}

/// Writes every launcher into `bin_dir` (replacing what is there) and marks the
/// `sh` ones executable. Each file is replaced by rename through the durable
/// file door, never rewritten in place: a shell already running the old shim
/// (every agent hook call runs it) never reads a half-written one.
pub fn write_workspace_shims(bin_dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(bin_dir)?;
    for shim in workspace_shims() {
        let mode = if shim.windows_shell { 0o644 } else { 0o755 };
        fgos_durable_file::replace_durably_with_mode(
            bin_dir,
            shim.name,
            shim.body.as_bytes(),
            mode,
        )
        .map_err(std::io::Error::other)?;
        #[cfg(unix)]
        if !shim.windows_shell {
            use std::os::unix::fs::PermissionsExt;
            let path = bin_dir.join(shim.name);
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
        }
    }
    Ok(())
}

/// The launchers a host must have to run fgOS from its own shell. Every host
/// needs the `sh` pair; a Windows host also needs the `.cmd` pair, which is what
/// PowerShell and `cmd.exe` resolve.
pub fn required_shim_names(windows_host: bool) -> Vec<&'static str> {
    workspace_shims()
        .into_iter()
        .filter(|s| !s.windows_shell || windows_host)
        .map(|s| s.name)
        .collect()
}

/// Checks that every required launcher in `bin_dir` is present and exactly what
/// this `fgctl` would write; the error names the first problem and the fix.
pub fn check_workspace_shims(bin_dir: &Path, windows_host: bool) -> Result<(), String> {
    let required = required_shim_names(windows_host);
    for shim in workspace_shims() {
        if !required.contains(&shim.name) {
            continue;
        }
        let path = bin_dir.join(shim.name);
        match std::fs::read_to_string(&path) {
            Ok(found) if found == shim.body => {}
            Ok(_) => {
                return Err(format!(
                    "workspace shim {} differs from the one this fgctl writes; run fgctl repair",
                    path.display()
                ))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(format!(
                    "workspace shim {} is missing; run fgctl repair",
                    path.display()
                ))
            }
            Err(e) => return Err(format!("workspace shim {} unreadable: {e}", path.display())),
        }
    }
    Ok(())
}

/// The launcher the post-activation tail runs: the `.cmd` form on a Windows
/// host (no `sh` is assumed there), the `sh` form elsewhere. `shim_path` is the
/// `sh` form (`bin/fgos`).
pub fn tail_shim_path(shim_path: &Path, windows_host: bool) -> PathBuf {
    if windows_host {
        shim_path.with_extension("cmd")
    } else {
        shim_path.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST_A: &str =
        "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const DIGEST_B: &str =
        "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn sh_shims_resolve_by_digest_and_ignore_release_path() {
        let shims = workspace_shims();
        let fgos = shims.iter().find(|s| s.name == "fgos").unwrap();
        assert!(fgos.body.starts_with("#!/bin/sh\n"));
        assert!(fgos.body.contains("artifactDigest"));
        assert!(!fgos.body.contains("releasePath"));
        assert!(fgos.body.contains("FGOS_STATE_ROOT"));
        assert!(fgos
            .body
            .contains(r#"_fgos_entry="$_fgos_release/bin/fgos""#));
        assert!(fgos.body.contains(r#"exec "$_fgos_entry" "$@""#));
        let runner = shims.iter().find(|s| s.name == "fgos-runner").unwrap();
        assert!(runner
            .body
            .contains(r#"_fgos_entry="$_fgos_release/bin/fgos-runner""#));
    }

    #[test]
    fn cmd_shims_are_crlf_only_and_need_no_sh() {
        for shim in workspace_shims().iter().filter(|s| s.windows_shell) {
            assert!(shim.body.starts_with("@echo off\r\n"), "{}", shim.name);
            assert!(shim.body.ends_with("\r\n"), "{}", shim.name);
            // Every line break is CRLF: stripping CRLF pairs leaves no bare LF.
            assert!(
                !shim.body.replace("\r\n", "").contains('\n'),
                "{}",
                shim.name
            );
            assert!(!shim.body.contains("#!/bin/sh"), "{}", shim.name);
            assert!(!shim.body.contains("sh \""), "{}", shim.name);
            assert!(shim.body.contains("exit /b 3"), "{}", shim.name);
            assert!(shim.body.contains("is not ready"), "{}", shim.name);
        }
    }

    #[test]
    fn cmd_shims_launch_the_right_windows_entry() {
        let shims = workspace_shims();
        let fgos = shims.iter().find(|s| s.name == "fgos.cmd").unwrap();
        assert!(fgos.body.contains(r#"set "ENTRY=!RELEASE!\bin\fgos.exe""#));
        assert!(fgos.body.contains("\r\n\"%FGOS_SHIM_ENTRY%\" %*\r\n"));
        assert!(!fgos.body.contains("call \"%FGOS_SHIM_ENTRY%\""));
        let runner = shims.iter().find(|s| s.name == "fgos-runner.cmd").unwrap();
        assert!(runner
            .body
            .contains(r#"set "ENTRY=!RELEASE!\bin\fgos-runner.cmd""#));
        // A batch target must be `call`ed or control never comes back.
        assert!(runner
            .body
            .contains("\r\ncall \"%FGOS_SHIM_ENTRY%\" %*\r\n"));
    }

    #[test]
    fn cmd_shim_reads_activation_the_way_fgctl_writes_it() {
        // Fixture mirrors the pretty printer's layout for the two fields read.
        let fgos = workspace_shims()
            .into_iter()
            .find(|s| s.name == "fgos.cmd")
            .unwrap();
        assert!(fgos.body.contains(r#"/c:"^ *.status.:""#));
        assert!(fgos.body.contains(r#"/c:"^ *.artifactDigest.:""#));
        assert!(!fgos.body.contains("releasePath"));
        assert!(fgos.body.contains("FGOS_STATE_ROOT"));
        assert!(fgos.body.contains(":inside_project"));
        assert!(fgos.body.contains(r#"!STORE!\releases\sha256-!HEX!"#));
    }

    #[test]
    fn required_shims_depend_on_the_host() {
        assert_eq!(required_shim_names(false), vec!["fgos", "fgos-runner"]);
        assert_eq!(
            required_shim_names(true),
            vec!["fgos", "fgos-runner", "fgos.cmd", "fgos-runner.cmd"]
        );
    }

    #[test]
    fn tail_runs_the_cmd_form_only_on_windows() {
        let sh = Path::new("ws/.fgos/installation/bin/fgos");
        assert_eq!(tail_shim_path(sh, false), sh);
        assert_eq!(
            tail_shim_path(sh, true),
            Path::new("ws/.fgos/installation/bin/fgos.cmd")
        );
    }

    #[test]
    fn write_then_check_round_trips_and_detects_drift_and_absence() {
        let dir = std::env::temp_dir().join(format!(
            "fgctl-shim-test-{}-{}",
            std::process::id(),
            crate::store::now_millis()
        ));
        write_workspace_shims(&dir).unwrap();
        for host in [false, true] {
            check_workspace_shims(&dir, host).unwrap();
        }

        std::fs::write(dir.join("fgos.cmd"), "@echo hand-edited\r\n").unwrap();
        // The sh pair is all a non-Windows host needs; the edited .cmd only fails Windows.
        check_workspace_shims(&dir, false).unwrap();
        let err = check_workspace_shims(&dir, true).unwrap_err();
        assert!(
            err.contains("fgos.cmd") && err.contains("fgctl repair"),
            "{err}"
        );

        std::fs::remove_file(dir.join("fgos-runner")).unwrap();
        let err = check_workspace_shims(&dir, false).unwrap_err();
        assert!(
            err.contains("fgos-runner") && err.contains("missing"),
            "{err}"
        );

        // A rewrite replaces each file by rename, never in place: a shell
        // already reading the old shim keeps reading the old bytes, and no
        // temporary file is left beside the launchers.
        let mut old = std::fs::File::open(dir.join("fgos.cmd")).unwrap();
        write_workspace_shims(&dir).unwrap();
        check_workspace_shims(&dir, true).unwrap();
        let mut seen = String::new();
        std::io::Read::read_to_string(&mut old, &mut seen).unwrap();
        assert_eq!(
            seen, "@echo hand-edited\r\n",
            "the old file was not rewritten in place"
        );
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let mut wanted: Vec<String> = workspace_shims()
            .iter()
            .map(|s| s.name.to_string())
            .collect();
        wanted.sort();
        assert_eq!(names, wanted);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    fn write_entry_script(entry: &Path, body: &str) {
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        // Written by a child process, so no descriptor of it open for writing
        // is inherited by a sibling test's fork (exec would fail with "text
        // file busy").
        let written = std::process::Command::new("sh")
            .arg("-c")
            .arg("rm -f \"$1\" && printf '%s' \"$2\" > \"$1\" && chmod 755 \"$1\"")
            .arg("sh")
            .arg(entry)
            .arg(body)
            .status()
            .unwrap();
        assert!(written.success());
    }

    /// A workspace with the `fgos` sh shim, an `activation.json` of `text`,
    /// and a release entry in an external store that prints its arguments.
    #[cfg(unix)]
    struct ShimScene {
        root: std::path::PathBuf,
        project: std::path::PathBuf,
        store: std::path::PathBuf,
        shim: std::path::PathBuf,
        entry: std::path::PathBuf,
    }

    #[cfg(unix)]
    impl Drop for ShimScene {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[cfg(unix)]
    fn shim_scene(tag: &str, text: &str) -> ShimScene {
        let root = crate::test_scratch::canonical(&std::env::temp_dir()).join(format!(
            "fgctl-shim-run-{tag}-{}-{}",
            std::process::id(),
            crate::store::now_millis()
        ));
        let project = root.join("project");
        let installation = project.join(".fgos").join("installation");
        let bin = installation.join("bin");
        write_workspace_shims(&bin).unwrap();
        let store = root.join("store");
        let entry = store
            .join("releases")
            .join(DIGEST_A)
            .join("bin")
            .join("fgos");
        write_entry_script(&entry, "#!/bin/sh\necho \"ran $0 $*\"\n");
        std::fs::write(installation.join("activation.json"), text).unwrap();
        ShimScene {
            root,
            project,
            store,
            shim: bin.join("fgos"),
            entry,
        }
    }

    #[cfg(unix)]
    fn run_shim(shim: &Path, path_var: &str, env: &[(&str, &str)]) -> std::process::Output {
        // The shim was just written by this process: a sibling test's fork may
        // still hold it open for writing for a moment.
        for _ in 0..50 {
            match std::process::Command::new(shim)
                .args(["hook", "mailbox"])
                .env_clear()
                .env("PATH", path_var)
                .envs(env.iter().copied())
                .output()
            {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(20))
                }
                other => return other.unwrap(),
            }
        }
        panic!("{} stayed busy", shim.display())
    }

    #[cfg(unix)]
    #[test]
    fn the_sh_shim_reads_activation_and_execs_the_entry_with_only_shell_builtins() {
        let pretty = format!(
            "{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_A}\",\n  \"shimVersion\": \"1\"\n}}\n"
        );
        let path = std::env::var("PATH").unwrap_or_default();
        for (tag, text, path_var) in [
            ("pretty", pretty.clone(), path.as_str()),
            // No helper program is run: an empty PATH still reaches the entry.
            ("no-path", pretty.clone(), ""),
            ("crlf", pretty.replace('\n', "\r\n"), path.as_str()),
            (
                "messy",
                format!(
                    "{{\n\"status\"  :   \"ready\",,\n   \"artifactDigest\":\"{DIGEST_A}\"\n  \"status\": \"later\",\n}}"
                ),
                path.as_str(),
            ),
        ] {
            let scene = shim_scene(tag, &text);
            let out = run_shim(
                &scene.shim,
                path_var,
                &[("FGOS_STATE_ROOT", scene.store.to_str().unwrap())],
            );
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert_eq!(out.status.code(), Some(0), "{tag}: {out:?}");
            assert!(
                stdout.starts_with("ran ")
                    && stdout
                        .trim_end()
                        .ends_with(&format!("/releases/{DIGEST_A}/bin/fgos hook mailbox")),
                "{tag}: {stdout}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_sh_shim_resolves_by_digest_ignores_release_path_and_refuses_bad_inputs() {
        let path = std::env::var("PATH").unwrap_or_default();
        // A releasePath pointing to a planted binary inside the project is ignored.
        let scene = shim_scene(
            "ignore-release-path",
            &format!(
                "{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_A}\",\n  \"releasePath\": \"PLANTED\"\n}}\n"
            ),
        );
        let planted = scene.project.join("planted");
        write_entry_script(&planted.join("bin/fgos"), "#!/bin/sh\necho PLANTED\n");
        let activation = scene.project.join(".fgos/installation/activation.json");
        let updated = std::fs::read_to_string(&activation)
            .unwrap()
            .replace("PLANTED", planted.to_str().unwrap());
        std::fs::write(&activation, updated).unwrap();
        let out = run_shim(
            &scene.shim,
            &path,
            &[("FGOS_STATE_ROOT", scene.store.to_str().unwrap())],
        );
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(!stdout.contains("PLANTED"), "{stdout}");
        assert!(stdout.contains(&format!(
            "ran {}/bin/fgos",
            scene.store.join("releases").join(DIGEST_A).display()
        )));

        // The hyphenated `sha256-<hex>` store directory spelling also works.
        let hyphen_scene = shim_scene(
            "hyphen-dir",
            &format!("{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_B}\"\n}}\n"),
        );
        let hyphen_dir = hyphen_scene
            .store
            .join("releases")
            .join(format!("sha256-{}", "b".repeat(64)));
        write_entry_script(
            &hyphen_dir.join("bin/fgos"),
            "#!/bin/sh\necho \"hyphen $0\"\n",
        );
        let out = run_shim(
            &hyphen_scene.shim,
            &path,
            &[("FGOS_STATE_ROOT", hyphen_scene.store.to_str().unwrap())],
        );
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout)
            .contains(&format!("hyphen {}", hyphen_dir.join("bin/fgos").display())));

        let upper_digest = format!("sha256:{}", "A".repeat(64));
        let traversal_digest = "sha256:../../../evil";
        for (tag, text, words) in [
            (
                "not-ready",
                format!("{{\n  \"status\": \"staging\",\n  \"artifactDigest\": \"{DIGEST_A}\"\n}}\n"),
                "not ready (staging)",
            ),
            (
                "no-status",
                format!("{{\n  \"artifactDigest\": \"{DIGEST_A}\"\n}}\n"),
                "not ready ()",
            ),
            (
                "no-digest",
                format!("{{\n  \"status\": \"ready\",\n  \"releasePath\": \"{}\"\n}}\n", planted.display()),
                "artifactDigest is missing or malformed",
            ),
            (
                "upper-digest",
                format!("{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{upper_digest}\"\n}}\n"),
                "artifactDigest is missing or malformed",
            ),
            (
                "traversal-digest",
                format!("{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{traversal_digest}\"\n}}\n"),
                "artifactDigest is missing or malformed",
            ),
            (
                "no-entry",
                format!("{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_B}\"\n}}\n"),
                "active release entry not found:",
            ),
        ] {
            let scene = shim_scene(tag, &text);
            let out = run_shim(
                &scene.shim,
                &path,
                &[("FGOS_STATE_ROOT", scene.store.to_str().unwrap())],
            );
            assert_eq!(out.status.code(), Some(3), "{tag}: {out:?}");
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(
                stderr.contains(words) && stderr.contains("fgctl repair"),
                "{tag}: {out:?}"
            );
        }

        // Relative or unset state root is refused naming `fgctl repair`.
        let rel_scene = shim_scene(
            "relative-store",
            &format!("{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_A}\"\n}}\n"),
        );
        for env in [
            vec![("FGOS_STATE_ROOT", ".local/state/fgos")],
            vec![("HOME", "")],
            vec![],
        ] {
            let out = run_shim(&rel_scene.shim, &path, &env);
            assert_eq!(out.status.code(), Some(3), "{env:?}");
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(
                stderr.contains("not an absolute path") && stderr.contains("fgctl repair"),
                "{env:?}: {stderr}"
            );
        }

        let absent_scene = shim_scene("absent", "");
        std::fs::remove_file(
            absent_scene
                .project
                .join(".fgos/installation/activation.json"),
        )
        .unwrap();
        let out = run_shim(
            &absent_scene.shim,
            &path,
            &[("FGOS_STATE_ROOT", absent_scene.store.to_str().unwrap())],
        );
        assert_eq!(out.status.code(), Some(3));
        assert!(String::from_utf8_lossy(&out.stderr).contains("no active runtime"));
    }

    #[cfg(unix)]
    #[test]
    fn the_sh_shim_refuses_an_active_release_inside_the_project() {
        let path = std::env::var("PATH").unwrap_or_default();
        let scene = shim_scene(
            "inside-project",
            &format!("{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_A}\"\n}}\n"),
        );
        let in_project_store = scene.project.join(".local/state/fgos");
        write_entry_script(
            &in_project_store
                .join("releases")
                .join(DIGEST_A)
                .join("bin/fgos"),
            "#!/bin/sh\necho PLANTED\n",
        );
        let out = run_shim(
            &scene.shim,
            &path,
            &[("FGOS_STATE_ROOT", in_project_store.to_str().unwrap())],
        );
        assert_eq!(out.status.code(), Some(3), "{out:?}");
        assert!(!String::from_utf8_lossy(&out.stdout).contains("PLANTED"));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("inside project") && stderr.contains("fgctl repair"),
            "{stderr}"
        );

        // A store outside the project whose release symlink points inside the project is also refused.
        let link_scene = shim_scene(
            "inside-project-symlink",
            &format!("{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_B}\"\n}}\n"),
        );
        let evil_target = link_scene.project.join("evil-release");
        write_entry_script(&evil_target.join("bin/fgos"), "#!/bin/sh\necho PLANTED\n");
        std::os::unix::fs::symlink(
            &evil_target,
            link_scene.store.join("releases").join(DIGEST_B),
        )
        .unwrap();
        let out = run_shim(
            &link_scene.shim,
            &path,
            &[("FGOS_STATE_ROOT", link_scene.store.to_str().unwrap())],
        );
        assert_eq!(out.status.code(), Some(3), "{out:?}");
        assert!(!String::from_utf8_lossy(&out.stdout).contains("PLANTED"));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("inside project") && stderr.contains("fgctl repair"),
            "{stderr}"
        );
    }

    /// Runs `shim` with `env` only, ending it after `limit`; `None` when it had not returned.
    #[cfg(unix)]
    fn run_shim_within(
        shim: &Path,
        env: &[(&str, &str)],
        limit: std::time::Duration,
    ) -> Option<std::process::Output> {
        let path = std::env::var("PATH").unwrap_or_default();
        for _ in 0..50 {
            let spawned = std::process::Command::new(shim)
                .args(["hook", "mailbox"])
                .env_clear()
                .env("PATH", &path)
                .envs(env.iter().copied())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn();
            let mut child = match spawned {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    continue;
                }
                other => other.unwrap(),
            };
            let start = std::time::Instant::now();
            while start.elapsed() < limit {
                if child.try_wait().unwrap().is_some() {
                    return Some(child.wait_with_output().unwrap());
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        panic!("{} stayed busy", shim.display())
    }

    #[cfg(unix)]
    fn pretty_activation() -> String {
        format!(
            "{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_A}\",\n  \"shimVersion\": \"1\"\n}}\n"
        )
    }

    #[cfg(unix)]
    #[test]
    fn a_sh_shim_whose_carriage_return_byte_was_lost_still_returns_and_runs_the_entry() {
        let scene = shim_scene("no-cr", &pretty_activation());
        let env = [("FGOS_STATE_ROOT", scene.store.to_str().unwrap())];
        // A tool that strips a lone carriage return leaves `cr=''`.
        let body = std::fs::read_to_string(&scene.shim).unwrap();
        assert!(body.contains("_fgos_cr='\r'"));
        write_entry_script(&scene.shim, &body.replace("_fgos_cr='\r'", "_fgos_cr=''"));
        let out = run_shim_within(&scene.shim, &env, std::time::Duration::from_secs(5))
            .expect("the shim returned");
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout)
            .trim_end()
            .ends_with(&format!("/releases/{DIGEST_A}/bin/fgos hook mailbox")));
        // Without the byte a CRLF activation is no longer understood, but the shim still returns.
        let activation = scene.project.join(".fgos/installation/activation.json");
        let crlf = std::fs::read_to_string(&activation)
            .unwrap()
            .replace('\n', "\r\n");
        std::fs::write(&activation, crlf).unwrap();
        let out = run_shim_within(&scene.shim, &env, std::time::Duration::from_secs(5))
            .expect("the shim returned on a CRLF activation");
        assert_eq!(out.status.code(), Some(3), "{out:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_sh_shim_leaves_the_callers_exported_variables_to_the_entry_untouched() {
        let scene = shim_scene("caller-env", &pretty_activation());
        let names = [
            "v",
            "value",
            "line",
            "cr",
            "status",
            "digest",
            "hex",
            "store",
            "release",
            "release_real",
            "bin_real",
            "inst_dir",
            "project",
            "found_status",
            "found_digest",
            "entry",
            "activation",
            "self_dir",
        ];
        let script = format!(
            "#!/bin/sh\nfor n in {}; do eval \"printf '%s=%s;' \\\"$n\\\" \\\"\\${{$n-unset}}\\\"\"; done\n",
            names.join(" ")
        );
        write_entry_script(&scene.entry, &script);
        let mut env: Vec<(&str, String)> =
            names.iter().map(|n| (*n, format!("caller-{n}"))).collect();
        env.push((
            "FGOS_STATE_ROOT",
            scene.store.to_string_lossy().into_owned(),
        ));
        let env: Vec<(&str, &str)> = env.iter().map(|(n, v)| (*n, v.as_str())).collect();
        let out = run_shim_within(&scene.shim, &env, std::time::Duration::from_secs(5))
            .expect("the shim returned");
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let expected: String = names.iter().map(|n| format!("{n}=caller-{n};")).collect();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_activation_refuses_with_exit_3_and_the_repair_hint() {
        use std::os::unix::fs::PermissionsExt;
        let scene = shim_scene("unreadable", &pretty_activation());
        let env = [("FGOS_STATE_ROOT", scene.store.to_str().unwrap())];
        let activation = scene.project.join(".fgos/installation/activation.json");
        std::fs::set_permissions(&activation, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads a mode-000 file anyway; the refusal is then not reachable, and the
        // test says so instead of passing silently.
        if std::fs::read(&activation).is_ok() {
            eprintln!("skipped: running as root, a mode-000 activation.json is still readable");
        } else {
            let out = run_shim_within(&scene.shim, &env, std::time::Duration::from_secs(5))
                .expect("the shim returned");
            assert_eq!(out.status.code(), Some(3), "{out:?}");
            assert!(
                String::from_utf8_lossy(&out.stderr).contains("-- run fgctl repair"),
                "{out:?}"
            );
        }
        std::fs::set_permissions(&activation, std::fs::Permissions::from_mode(0o600)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_sh_shim_stops_reading_once_it_has_both_keys() {
        // Both keys first, then a long tail. The same shim without its early stop is the
        // yardstick, run on the same file in the same place: the shim must take a small
        // fraction of its time, whatever the machine's speed.
        let pad = "x".repeat(200);
        let tail: String = (0..60_000)
            .map(|i| format!("  \"pad{i}\": \"{pad}\",\n"))
            .collect();
        let scene = shim_scene(
            "long-tail",
            &format!(
                "{{\n  \"status\": \"ready\",\n  \"artifactDigest\": \"{DIGEST_A}\",\n{tail}}}\n"
            ),
        );
        let env = [("FGOS_STATE_ROOT", scene.store.to_str().unwrap())];
        let stop = "  [ -z \"$_fgos_found_status\" ] || [ -z \"$_fgos_found_digest\" ] || break\n";
        let body = std::fs::read_to_string(&scene.shim).unwrap();
        assert!(body.contains(stop));
        let yardstick = scene.shim.with_file_name("fgos-without-early-stop");
        write_entry_script(&yardstick, &body.replace(stop, ""));
        let timed = |file: &Path| {
            let start = std::time::Instant::now();
            let out =
                run_shim_within(file, &env, std::time::Duration::from_secs(120)).expect("returned");
            assert_eq!(out.status.code(), Some(0), "{out:?}");
            start.elapsed()
        };
        let without = timed(&yardstick);
        let with = timed(&scene.shim);
        assert!(
            with * 5 < without,
            "with the early stop {with:?}, without it {without:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn sh_shims_are_executable_and_cmd_shims_are_not_required_to_be() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!(
            "fgctl-shim-mode-{}-{}",
            std::process::id(),
            crate::store::now_millis()
        ));
        write_workspace_shims(&dir).unwrap();
        for name in ["fgos", "fgos-runner"] {
            let mode = std::fs::metadata(dir.join(name))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o111, 0o111, "{name}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
