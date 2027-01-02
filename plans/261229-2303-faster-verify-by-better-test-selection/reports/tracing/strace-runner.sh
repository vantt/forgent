#!/usr/bin/env bash
# Cargo target runner wrapper that traces test processes with strace.
# - Writes one log per process named by binary and pid under FGOS_STRACE_LOG_DIR.
# - Runs the binary plain when FGOS_STRACE_PLAIN=1 or when already traced (TracerPid != 0).
# - Detaches strace from any leftover child/grandchild processes as soon as the test process ends.
set -u

if [ "$#" -lt 1 ]; then
  echo "usage: $0 <binary> [args...]" >&2
  exit 2
fi

if [ "${FGOS_STRACE_PLAIN:-0}" = "1" ]; then
  exec "$@"
fi

# Check /proc/self/status TracerPid: if non-zero, this process is already being traced.
tracer_pid=0
if [ -r /proc/self/status ]; then
  while IFS=: read -r k v; do
    case "$k" in
      TracerPid)
        for w in $v; do
          tracer_pid="$w"
          break
        done
        break
        ;;
    esac
  done < /proc/self/status
fi

if [ "$tracer_pid" != "0" ] && [ -n "$tracer_pid" ]; then
  exec "$@"
fi

if ! command -v strace >/dev/null 2>&1; then
  echo "strace-runner: strace not found on PATH" >&2
  exit 127
fi

log_dir="${FGOS_STRACE_LOG_DIR:-${TMPDIR:-/tmp}/fgos-strace-logs}"
mkdir -p "$log_dir" || exit 1

bin_base=$(basename -- "$1")
prefix="$log_dir/${bin_base}.$$"
child=""

find_strace_pid() {
  for f in $(grep -alF -- "$prefix" /proc/[0-9]*/cmdline 2>/dev/null || true); do
    p=${f#/proc/}
    p=${p%/cmdline}
    if [ "$p" != "$$" ]; then
      comm=""
      if IFS= read -r comm 2>/dev/null < "/proc/$p/comm"; then
        if [ "$comm" = "strace" ]; then
          printf '%s\n' "$p"
          return 0
        fi
      fi
    fi
  done
  return 1
}

detach_strace() {
  spid=$(find_strace_pid || true)
  if [ -z "$spid" ]; then
    return 0
  fi
  # Give strace a brief window to finish flushing and exit normally when no leftover tracees remain.
  i=0
  while [ "$i" -lt 10 ]; do
    kill -0 "$spid" 2>/dev/null || return 0
    sleep 0.01
    i=$((i + 1))
  done
  if kill -0 "$spid" 2>/dev/null; then
    kill -TERM "$spid" 2>/dev/null || true
    j=0
    while [ "$j" -lt 50 ]; do
      kill -0 "$spid" 2>/dev/null || return 0
      sleep 0.01
      j=$((j + 1))
    done
    kill -KILL "$spid" 2>/dev/null || true
  fi
}

child_alive() {
  [ -n "$1" ] || return 1
  stat_line=""
  if ! IFS= read -r stat_line 2>/dev/null < "/proc/$1/stat"; then
    return 1
  fi
  rest=${stat_line##*") "}
  case "$rest" in
    Z*|X*) return 1 ;;
    *) return 0 ;;
  esac
}

on_signal() {
  sig=$1
  if [ -n "$child" ]; then
    kill -"$sig" "$child" 2>/dev/null || true
    i=0
    while [ "$i" -lt 150 ]; do
      child_alive "$child" || break
      sleep 0.01
      i=$((i + 1))
    done
    if child_alive "$child"; then
      kill -KILL "$child" 2>/dev/null || true
    fi
    wait "$child" 2>/dev/null || true
  fi
  detach_strace
  if [ "$sig" = "INT" ]; then
    exit 130
  fi
  exit 143
}

trap 'on_signal INT' INT
trap 'on_signal TERM' TERM

# -D runs strace as a daemonized grandchild so `wait "$child"` returns immediately when the test binary exits.
# -I 1 allows SIGTERM/SIGINT to interrupt strace immediately when detaching from leftover processes.
strace -D -I 1 -f --seccomp-bpf -e trace=%file,%process,getdents64 -ff -o "$prefix" "$@" &
child=$!

rc=0
wait "$child" || rc=$?

detach_strace
exit "$rc"
