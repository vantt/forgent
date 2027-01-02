#!/usr/bin/env bash
# Cargo target `runner` of a fgOS test run: runs a test binary under strace, one log per process.
# Beside the logs: `<prefix>.meta` (mode, binary, working directory) and `<prefix>.done` (the binary's exit code).
# Runs the binary plain when FGOS_STRACE_PLAIN=1, when its package or target is in FGOS_STRACE_UNTRACED or its
# sha256 in the file FGOS_STRACE_UNTRACED_BUILDS names, for a
# doctest program, with FGOS_STRACE_TRACE=0 (a run that records nothing), and when something already traces it (TracerPid != 0; nothing is written then).
# With FGOS_STRACE_CAPTURE=1 what the binary prints is also kept, one file per run, under `out/` beside the logs.
# When the test process ends it detaches from processes left behind instead of waiting for them.
set -u

[ "$#" -ge 1 ] || { echo "usage: $0 <binary> [args...]" >&2; exit 2; }

tracer_pid=0
if [ -r /proc/self/status ]; then
  while IFS=: read -r k v; do
    if [ "$k" = "TracerPid" ]; then
      for w in $v; do tracer_pid="$w"; break; done
      break
    fi
  done < /proc/self/status
fi
[ "$tracer_pid" = "0" ] || exec "$@"

log_dir="${FGOS_STRACE_LOG_DIR:-}"
bin_base=${1##*/}
[ -n "$log_dir" ] && [ -d "$log_dir" ] && [ "$bin_base" != "rust_out" ] || exec "$@"
prefix="$log_dir/${bin_base}.$$.$RANDOM"

# Whether the list names this binary: `pkg`, `pkg::target`, `pkg::bin/target` or `pkg::kind::target`.
listed_untraced() {
  local stem=${bin_base%-*} pkg=${CARGO_PKG_NAME:-} entry target
  [ -n "$pkg" ] || return 1
  while IFS= read -r entry; do
    case "$entry" in
      "$pkg") target=$pkg ;;
      "$pkg::"*) target=${entry##*::}; target=${target##*/} ;;
      *) continue ;;
    esac
    [ "${target//-/_}" = "${stem//-/_}" ] && return 0
  done <<< "${FGOS_STRACE_UNTRACED:-}"
  return 1
}

# Whether this compiled binary is one that was red traced and green plain: a rebuilt one has another sum.
built_untraced() {
  local sum="" kept
  [ -s "${FGOS_STRACE_UNTRACED_BUILDS:-}" ] || return 1
  # nextest starts a binary once for every test in it: one sum a run.
  kept="$log_dir/$bin_base.sum"
  [ -r "$kept" ] && IFS= read -r sum < "$kept"
  if [ -z "$sum" ]; then
    sum=$(sha256sum < "$1" 2>/dev/null) || return 1
    sum=${sum%% *}
    [ -n "$sum" ] || return 1
    printf '%s\n' "$sum" > "$kept.$$" && mv -f "$kept.$$" "$kept"
  fi
  grep -qxF -- "$sum" "$FGOS_STRACE_UNTRACED_BUILDS"
}

mode=traced
if [ "${FGOS_STRACE_PLAIN:-0}" = "1" ]; then
  # Before a second run nextest lists every binary of the build, in exactly these words. A listing runs no test, so
  # what the first run saw of the binary stands; anything else may run one.
  case "${*:2}" in
    "--list --format terse" | "--list --format terse --ignored") exec "$@" ;;
  esac
  mode=rerun
elif [ "${FGOS_STRACE_TRACE:-1}" = "0" ] || listed_untraced || built_untraced "$1"; then
  mode=untraced
fi
# A background job starts with SIGINT and SIGQUIT ignored, and the test would inherit that. Where `env` cannot
# restore them the binary runs plain, and its reads are unknown.
if [ "$mode" = "traced" ] && ! env --default-signal=INT,QUIT true 2>/dev/null; then
  exec "$@"
fi
printf '%s\n%s\n%s\n' "$mode" "$1" "$PWD" > "$prefix.meta"

# Where this run's output is kept; the second run of a red binary is judged by its exit alone.
capture=""
if [ "${FGOS_STRACE_CAPTURE:-0}" = "1" ] && [ "$mode" != "rerun" ] && mkdir -p "$log_dir/out" &&
  env --default-signal=INT,QUIT true 2>/dev/null && : > "$log_dir/out/${prefix##*/}"; then
  capture="$log_dir/out/${prefix##*/}"
fi
[ "$mode" = "traced" ] || [ -n "$capture" ] || exec "$@"

child=""
follower=""

find_strace_pid() {
  local f p comm
  for f in $(grep -alF -- "$prefix" /proc/[0-9]*/cmdline 2>/dev/null || true); do
    p=${f#/proc/}
    p=${p%/cmdline}
    [ "$p" != "$$" ] || continue
    comm=""
    if IFS= read -r comm 2>/dev/null < "/proc/$p/comm" && [ "$comm" = "strace" ]; then
      printf '%s\n' "$p"
      return 0
    fi
  done
  return 1
}

detach_strace() {
  local spid i
  spid=$(find_strace_pid || true)
  [ -n "$spid" ] || return 0
  # A brief window to flush and exit on its own when nothing is left behind.
  for ((i = 0; i < 100; i++)); do
    kill -0 "$spid" 2>/dev/null || return 0
    sleep 0.01
  done
  kill -TERM "$spid" 2>/dev/null || true
  for ((i = 0; i < 50; i++)); do
    kill -0 "$spid" 2>/dev/null || return 0
    sleep 0.01
  done
  kill -KILL "$spid" 2>/dev/null || true
}

on_signal() {
  if [ -n "$child" ]; then
    kill -"$1" "$child" 2>/dev/null || true
    sleep 1
    kill -KILL "$child" 2>/dev/null || true
    wait "$child" 2>/dev/null || true
  fi
  detach_strace
  [ -z "$follower" ] || wait "$follower" 2>/dev/null || true
  [ "$1" = "INT" ] && exit 130
  exit 143
}

trap 'on_signal INT' INT
trap 'on_signal TERM' TERM

# -D runs strace as a detached grandchild, so `wait` returns when the test binary exits; -I 1 lets a signal end it.
# -s keeps every word of a command line whole.
trace=()
if [ "$mode" = "traced" ]; then
  trace=(strace -D -I 1 -f --seccomp-bpf -y -s 65536 -e trace=%file,%process,getdents64 -ff -o "$prefix")
fi
if [ -n "$capture" ]; then
  env --default-signal=INT,QUIT ${trace[@]+"${trace[@]}"} "$@" >> "$capture" &
  child=$!
  # Passed on as it is written, until the binary ends: what a process it left behind writes later is not waited for.
  tail -c +1 -f -s 0.05 --pid="$child" "$capture" &
  follower=$!
else
  env --default-signal=INT,QUIT "${trace[@]}" "$@" &
  child=$!
fi

rc=0
wait "$child" || rc=$?

detach_strace
[ -z "$follower" ] || wait "$follower" || true
printf '%s\n' "$rc" > "$prefix.done"
exit "$rc"
