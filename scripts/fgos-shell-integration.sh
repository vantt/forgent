#!/usr/bin/env bash
# fgos-shell-integration.sh -- bash function for running fgos
# from any cwd inside a forgent checkout (main checkout or a linked git
# worktree), without hardcoding a path (STR87 first slice, D1/D4).
#
# This file is meant to be SOURCED from your own shell rc file, e.g.:
#
#   source /path/to/forgent/scripts/fgos-shell-integration.sh
#
# It is never executed directly and no install step in this repo sources it
# automatically for you -- adding it to ~/.bashrc (or similar) is your call
# to make (D3).
#
# Two-step resolution (tsk-2qc-1 D2/D4, docs/history/install-setup-
# external-project-reliability/CONTEXT.md): the release the machine store
# holds for the project's activation (the activation.json check below; a
# committed shim is never run) > the installed `fgos` (the only step needing a
# PATH lookup). The installed step reads the bin cache
# (`~/.fgos/runtime/bin-cache.json`'s `globalFgosPath`, populated by
# `fgos doctor --fix`) before ever shelling out to `command -v`, and
# self-heals: a stale/missing cached path falls straight through to the live
# PATH probe (docs/history/global-project-config-awareness/CONTEXT.md D2).
# Installs go through fgctl; a checkout's working-tree code runs through
# `npm run fgos:dev`, never through this function.
#
# Requires being inside SOME git repository: the common dir, read from the
# .git layout on disk without a git child, is how the root is found
# (worktree-aware), and every call that names no `--dir` gets that root.

_fgos_tier3_cached_bin() {
  # The installed step, cache-first (D4): extract globalFgosPath via grep/sed --
  # never spawns node just to parse a small JSON file on a hot shell path.
  local cache_file="$HOME/.fgos/runtime/bin-cache.json" cached
  [ -f "$cache_file" ] || return 1
  cached=$(grep -o '"globalFgosPath"[[:space:]]*:[[:space:]]*"[^"]*"' "$cache_file" 2>/dev/null | sed -E 's/.*:[[:space:]]*"([^"]*)"/\1/')
  [ -n "$cached" ] && [ -f "$cached" ] || return 1
  echo "$cached"
}

fgos() {
  local root real_bin common_dir dir git_dir tier3 has_dir=0 arg act act_status act_digest act_hex store release
  # The repository's common dir, read from the layout Git keeps on disk (no git
  # child; same reading as scripts/lib/git-dir-layout.mjs repositoryDirs): walk
  # up from the physical cwd to the first .git -- a directory is the common dir;
  # a file names "gitdir: <path>" (relative to its directory unless absolute),
  # whose commondir file, when present, names the common dir relative to it.
  # Inlined in each function on purpose: a sourced-shell snapshot drops
  # _-prefixed helpers (tsk-3k2).
  common_dir="" dir=$(pwd -P)
  while :; do
    if [ -d "$dir/.git" ]; then common_dir="$dir/.git"; break; fi
    if [ -f "$dir/.git" ]; then
      git_dir=$(sed -n 's/^gitdir:[[:space:]]*\(.*[^[:space:]]\)[[:space:]]*$/\1/p' "$dir/.git" 2>/dev/null | head -n 1)
      [ -n "$git_dir" ] || break
      case "$git_dir" in /*) ;; *) git_dir="$dir/$git_dir" ;; esac
      common_dir="$git_dir"
      if [ -f "$git_dir/commondir" ]; then
        common_dir=$(head -n 1 "$git_dir/commondir")
        case "$common_dir" in /*) ;; *) common_dir="$git_dir/$common_dir" ;; esac
      fi
      break
    fi
    [ "$dir" = "/" ] && break
    dir=$(dirname "$dir")
  done
  if [ -z "$common_dir" ] || [ ! -d "$common_dir" ] || ! common_dir=$(readlink -f "$common_dir" 2>/dev/null); then
    echo "fgos: not a git repository" >&2
    return 1
  fi
  root=$(dirname "$common_dir")
  for arg in "$@"; do
    case "$arg" in
      --dir) has_dir=1; break ;;
    esac
  done
  # A confined head reaches the host through its request socket and its argv
  # window refuses `--dir` (it changes the project root of the call), so inside
  # a head the function passes the call through exactly as written.
  if [ -n "${FGOS_HEAD_REQUEST_SOCKET:-}" ]; then
    has_dir=1
  fi
  # First the release this machine's store holds for the project's
  # activation (the project launcher's rule), or nothing: a shim committed
  # under .fgos/installation is never executed, and an activation that is not
  # ready or whose release is missing from the store falls through.
  act="$root/.fgos/installation/activation.json"
  if [ -f "$act" ]; then
    act_status=$(grep -o '"status"[[:space:]]*:[[:space:]]*"[^"]*"' "$act" 2>/dev/null | head -n 1 | sed -E 's/.*:[[:space:]]*"([^"]*)"/\1/')
    act_digest=$(grep -o '"artifactDigest"[[:space:]]*:[[:space:]]*"[^"]*"' "$act" 2>/dev/null | head -n 1 | sed -E 's/.*:[[:space:]]*"([^"]*)"/\1/')
    act_hex=${act_digest#sha256:}
    case "$act_digest" in sha256:*) ;; *) act_hex="" ;; esac
    case "$act_hex" in *[!0-9a-f]*) act_hex="" ;; esac
    if [ "$act_status" = "ready" ] && [ "${#act_hex}" -eq 64 ]; then
      if [ -n "${FGOS_STATE_ROOT:-}" ]; then store="$FGOS_STATE_ROOT"
      elif [ -n "${FGOS_STATE_HOME:-}" ]; then store="$FGOS_STATE_HOME"
      elif [ -n "${XDG_STATE_HOME:-}" ]; then store="$XDG_STATE_HOME/fgos"
      elif [ -n "${HOME:-}" ]; then store="$HOME/.local/state/fgos"
      else store=""
      fi
      case "$store" in /*) ;; *) store="" ;; esac
      release=""
      if [ -n "$store" ]; then
        release="$store/releases/$act_digest"
        [ -d "$release" ] || release="$store/releases/sha256-$act_hex"
      fi
      if [ -n "$release" ] && [ -x "$release/bin/fgos" ]; then
        if [ "$has_dir" -eq 0 ]; then
          "$release/bin/fgos" "$@" --dir "$root"
        else
          "$release/bin/fgos" "$@"
        fi
        return $?
      fi
    fi
  fi
  if tier3=$(_fgos_tier3_cached_bin); then
    if [ "$has_dir" -eq 0 ]; then
      "$tier3" "$@" --dir "$root"
    else
      "$tier3" "$@"
    fi
    return $?
  fi
  # `type -P` is bash-only and silently fails under zsh, which always trips
  # this "no PATH install" branch even when one exists. `unset -f` inside
  # the command substitution only affects that subshell, so it un-shadows
  # this very function just long enough for `command -v` to do a plain
  # PATH lookup -- portable across bash and zsh alike.
  real_bin=$(unset -f fgos 2>/dev/null; command -v fgos)
  if [ -z "$real_bin" ]; then
    echo "fgos: no activated release for $root and no fgos install on PATH (install with fgctl)" >&2
    return 1
  fi
  if [ "$has_dir" -eq 0 ]; then
    "$real_bin" "$@" --dir "$root"
  else
    "$real_bin" "$@"
  fi
}
