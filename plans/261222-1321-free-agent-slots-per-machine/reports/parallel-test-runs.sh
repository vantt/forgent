#!/usr/bin/env bash
# Measure parallel cargo test runs on fg-server (phase 8 of plan 261222-1321).
# Bash 3.2 compatible: no mapfile, no associative arrays, every expansion quoted.

set -euo pipefail

SCRIPT_NAME="$(basename "$0")"
WAIT_LIMIT_SECONDS=900
WAIT_POLL_SECONDS=5
REQUIRED_FREE_GIB_BASE=20
REQUIRED_MEM_GIB=4

CREATED_DIRS=()
CREATED_DIRS_COUNT=0
RUNNER_PID=""
SLEEP_PID=""
CLEANUP_DONE=0
DEFER_SIGNAL=0
DEFERRED_SIGNAL_CODE=""

usage() {
  cat >&2 <<EOF
Usage:
  ${SCRIPT_NAME} level <N> <repeat> --work <dir> --out <jsonl> --copy-gib <G> -- <cargo test args...>
  ${SCRIPT_NAME} table <jsonl>
EOF
}

cleanup() {
  trap '' TERM INT HUP QUIT
  if [ "${CLEANUP_DONE}" -ne 0 ]; then
    return
  fi
  CLEANUP_DONE=1
  set +e
  set +u

  if [ -n "${SLEEP_PID}" ]; then
    kill -TERM "${SLEEP_PID}" 2>/dev/null || true
    wait "${SLEEP_PID}" 2>/dev/null || true
    SLEEP_PID=""
  fi

  if [ -n "${RUNNER_PID}" ]; then
    if kill -0 "${RUNNER_PID}" 2>/dev/null; then
      kill -TERM "${RUNNER_PID}" 2>/dev/null || true
      local tries=0
      while [ "${tries}" -lt 50 ]; do
        if ! kill -0 "${RUNNER_PID}" 2>/dev/null; then
          break
        fi
        sleep 0.1
        tries=$(( tries + 1 ))
      done
      if kill -0 "${RUNNER_PID}" 2>/dev/null; then
        kill -KILL "${RUNNER_PID}" 2>/dev/null || true
      fi
    fi
    wait "${RUNNER_PID}" 2>/dev/null || true
    RUNNER_PID=""
  fi

  if [ "${CREATED_DIRS_COUNT}" -gt 0 ]; then
    local d=""
    for d in ${CREATED_DIRS[@]+"${CREATED_DIRS[@]}"}; do
      if [ -n "${d}" ] && [ -d "${d}" ]; then
        rm -rf -- "${d}"
      fi
    done
  fi
}

on_signal() {
  local exit_code="$1"
  if [ "${DEFER_SIGNAL}" -ne 0 ]; then
    if [ -z "${DEFERRED_SIGNAL_CODE}" ]; then
      DEFERRED_SIGNAL_CODE="${exit_code}"
    fi
    return 0
  fi
  trap '' TERM INT HUP QUIT EXIT
  cleanup
  exit "${exit_code}"
}

trap 'cleanup' EXIT
trap 'on_signal 143' TERM
trap 'on_signal 130' INT
trap 'on_signal 129' HUP
trap 'on_signal 131' QUIT

is_positive_int() {
  case "$1" in
    ""|*[!0-9]*) return 1 ;;
    0) return 1 ;;
    *) return 0 ;;
  esac
}

is_positive_number() {
  python3 - "$1" <<'PY'
import math, sys
try:
    v = float(sys.argv[1])
except ValueError:
    sys.exit(1)
if not math.isfinite(v) or v <= 0.0:
    sys.exit(1)
PY
}

check_machine_fg_server() {
  local machine_json=""
  if ! machine_json="$(fgos identity machine 2>/dev/null)"; then
    printf 'refused: failed to read machine identity via "fgos identity machine"\n' >&2
    exit 10
  fi
  local handle=""
  handle="$(printf '%s' "${machine_json}" | python3 -c '
import json, sys
try:
    data = json.load(sys.stdin)
    print(data.get("data", {}).get("handle") or "")
except Exception:
    print("")
')"
  if [ "${handle}" != "fg-server" ]; then
    printf 'refused: machine handle is "%s", measurement requires "fg-server"\n' "${handle:-unknown}" >&2
    exit 10
  fi
}

check_resources() {
  local work_dir="$1"
  local n_copies="$2"
  local copy_gib="$3"
  python3 - "${work_dir}" "${n_copies}" "${copy_gib}" "${REQUIRED_FREE_GIB_BASE}" "${REQUIRED_MEM_GIB}" <<'PY'
import os, sys

work_dir = sys.argv[1]
n = int(sys.argv[2])
copy_gib = float(sys.argv[3])
base_gib = float(sys.argv[4])
req_mem_gib = float(sys.argv[5])

gib = 1024.0 ** 3
st = os.statvfs(work_dir)
avail_gib = (st.f_bavail * st.f_frsize) / gib
need_gib = base_gib + n * copy_gib
if avail_gib < need_gib:
    sys.stderr.write(
        f"refused: free disk under {work_dir} is {avail_gib:.2f} GiB, "
        f"need at least {need_gib:.2f} GiB ({base_gib:.0f} + {n} * {copy_gib:g})\n"
    )
    sys.exit(11)

mem_avail_kib = None
try:
    with open("/proc/meminfo", "r", encoding="utf-8") as f:
        for line in f:
            if line.startswith("MemAvailable:"):
                parts = line.split()
                if len(parts) >= 2:
                    mem_avail_kib = int(parts[1])
                break
except OSError:
    mem_avail_kib = None

if mem_avail_kib is None:
    sys.stderr.write("refused: unable to read MemAvailable from /proc/meminfo\n")
    sys.exit(12)

mem_avail_gib = (mem_avail_kib * 1024.0) / gib
if mem_avail_gib < req_mem_gib:
    sys.stderr.write(
        f"refused: MemAvailable is {mem_avail_gib:.2f} GiB, need at least {req_mem_gib:.2f} GiB\n"
    )
    sys.exit(12)
PY
}

read_wait_metrics() {
  python3 - <<'PY'
import sys

io_avg60 = None
try:
    with open("/proc/pressure/io", "r", encoding="utf-8") as f:
        for line in f:
            if line.startswith("some "):
                for tok in line.split():
                    if tok.startswith("avg60="):
                        io_avg60 = float(tok.split("=", 1)[1])
                        break
                break
except OSError:
    io_avg60 = None

load_1m = None
try:
    with open("/proc/loadavg", "r", encoding="utf-8") as f:
        parts = f.read().split()
        if parts:
            load_1m = float(parts[0])
except OSError:
    load_1m = None

if io_avg60 is None or load_1m is None:
    sys.stderr.write("error: unable to read /proc/pressure/io or /proc/loadavg\n")
    sys.exit(1)

io_ok = 1 if io_avg60 < 20.0 else 0
load_ok = 1 if load_1m < 6.0 else 0
print(f"{io_ok} {load_ok} {io_avg60:.2f} {load_1m:.2f}")
PY
}

now_epoch_ms() {
  python3 -c 'import time; print(int(time.monotonic() * 1000))'
}

run_level() {
  if [ "$#" -lt 2 ]; then
    usage
    exit 2
  fi

  local n_copies="$1"
  local repeat_num="$2"
  shift 2

  if ! is_positive_int "${n_copies}"; then
    printf 'error: <N> must be a positive integer, got "%s"\n' "${n_copies}" >&2
    exit 2
  fi
  if ! is_positive_int "${repeat_num}"; then
    printf 'error: <repeat> must be a positive integer, got "%s"\n' "${repeat_num}" >&2
    exit 2
  fi

  local work_dir=""
  local out_file=""
  local copy_gib=""
  local saw_dash_dash=0
  local cargo_args=()

  while [ "$#" -gt 0 ]; do
    case "$1" in
      --work)
        if [ "$#" -lt 2 ]; then
          printf 'error: --work requires a directory argument\n' >&2
          exit 2
        fi
        work_dir="$2"
        shift 2
        ;;
      --out)
        if [ "$#" -lt 2 ]; then
          printf 'error: --out requires a file argument\n' >&2
          exit 2
        fi
        out_file="$2"
        shift 2
        ;;
      --copy-gib)
        if [ "$#" -lt 2 ]; then
          printf 'error: --copy-gib requires a number argument\n' >&2
          exit 2
        fi
        copy_gib="$2"
        shift 2
        ;;
      --)
        saw_dash_dash=1
        shift
        if [ "$#" -eq 0 ]; then
          printf 'error: cargo test args after "--" must not be empty\n' >&2
          exit 2
        fi
        cargo_args=("$@")
        break
        ;;
      *)
        printf 'error: unknown option "%s"\n' "$1" >&2
        usage
        exit 2
        ;;
    esac
  done

  if [ -z "${work_dir}" ] || [ -z "${out_file}" ] || [ -z "${copy_gib}" ] || [ "${saw_dash_dash}" -eq 0 ]; then
    usage
    exit 2
  fi

  if [ ! -d "${work_dir}" ]; then
    printf 'error: --work directory does not exist: "%s"\n' "${work_dir}" >&2
    exit 2
  fi
  work_dir="$(cd "${work_dir}" && pwd -P)"

  out_file="$(python3 - "${out_file}" <<'PY'
import os, sys

p = os.path.abspath(sys.argv[1])
if os.path.isdir(p):
    sys.stderr.write(f'error: --out points to a directory: "{p}"\n')
    sys.exit(2)
if os.path.exists(p):
    if not os.path.isfile(p) or not os.access(p, os.W_OK):
        sys.stderr.write(f'error: --out is not writable: "{p}"\n')
        sys.exit(2)
else:
    parent = os.path.dirname(p)
    cur = parent
    while cur and not os.path.exists(cur):
        nxt = os.path.dirname(cur)
        if nxt == cur:
            break
        cur = nxt
    if not cur or not os.path.isdir(cur) or not os.access(cur, os.W_OK):
        sys.stderr.write(f'error: --out parent directory is not writable: "{parent}"\n')
        sys.exit(2)
print(p)
PY
)"

  if ! is_positive_number "${copy_gib}"; then
    printf 'error: --copy-gib must be a positive number, got "%s"\n' "${copy_gib}" >&2
    exit 2
  fi

  check_machine_fg_server
  check_resources "${work_dir}" "${n_copies}" "${copy_gib}"

  local wait_start_ms=""
  wait_start_ms="$(now_epoch_ms)"
  local wait_reasons=""
  local metrics_line=""
  local io_ok=""
  local load_ok=""
  local io_val=""
  local load_val=""

  while true; do
    metrics_line="$(read_wait_metrics)"
    read -r io_ok load_ok io_val load_val <<EOF
${metrics_line}
EOF
    if [ "${io_ok}" -eq 1 ] && [ "${load_ok}" -eq 1 ]; then
      break
    fi

    local now_ms=""
    now_ms="$(now_epoch_ms)"
    local elapsed_s=$(( (now_ms - wait_start_ms) / 1000 ))
    if [ "${elapsed_s}" -ge "${WAIT_LIMIT_SECONDS}" ]; then
      if [ "${io_ok}" -eq 0 ]; then
        wait_reasons="${wait_reasons:+${wait_reasons},}wait_timeout_io_pressure"
      fi
      if [ "${load_ok}" -eq 0 ]; then
        wait_reasons="${wait_reasons:+${wait_reasons},}wait_timeout_load"
      fi
      break
    fi

    local remaining_s=$(( WAIT_LIMIT_SECONDS - elapsed_s ))
    local step_s="${WAIT_POLL_SECONDS}"
    if [ "${remaining_s}" -lt "${step_s}" ]; then
      step_s="${remaining_s}"
    fi
    if [ "${step_s}" -lt 1 ]; then
      step_s=1
    fi

    sleep "${step_s}" &
    SLEEP_PID="$!"
    wait "${SLEEP_PID}" || true
    SLEEP_PID=""
  done

  local wait_end_ms=""
  wait_end_ms="$(now_epoch_ms)"
  local waited_seconds=""
  waited_seconds="$(python3 - "${wait_start_ms}" "${wait_end_ms}" <<'PY'
import sys
s = int(sys.argv[1])
e = int(sys.argv[2])
print(f"{max(0.0, (e - s) / 1000.0):.3f}")
PY
)"

  check_resources "${work_dir}" "${n_copies}" "${copy_gib}"

  local cores=""
  if command -v nproc >/dev/null 2>&1; then
    cores="$(nproc)"
  else
    cores="$(getconf _NPROCESSORS_ONLN)"
  fi
  local jobs=$(( cores / n_copies ))
  if [ "${jobs}" -lt 1 ]; then
    jobs=1
  fi

  local commit=""
  commit="$(git rev-parse HEAD)"

  local target_dir_args=()
  local tmp_dir_args=()
  local target_dir_count=0
  local tmp_dir_count=0
  local i=0
  local td=""
  local xd=""
  DEFER_SIGNAL=1
  while [ "${i}" -lt "${n_copies}" ]; do
    td="$(mktemp -d "${work_dir}/ptr-target-XXXXXX")"
    CREATED_DIRS[${CREATED_DIRS_COUNT}]="${td}"
    CREATED_DIRS_COUNT=$(( CREATED_DIRS_COUNT + 1 ))
    target_dir_args[${target_dir_count}]="--target-dir"
    target_dir_count=$(( target_dir_count + 1 ))
    target_dir_args[${target_dir_count}]="${td}"
    target_dir_count=$(( target_dir_count + 1 ))

    xd="$(mktemp -d "${work_dir}/ptr-tmp-XXXXXX")"
    CREATED_DIRS[${CREATED_DIRS_COUNT}]="${xd}"
    CREATED_DIRS_COUNT=$(( CREATED_DIRS_COUNT + 1 ))
    tmp_dir_args[${tmp_dir_count}]="--tmp-dir"
    tmp_dir_count=$(( tmp_dir_count + 1 ))
    tmp_dir_args[${tmp_dir_count}]="${xd}"
    tmp_dir_count=$(( tmp_dir_count + 1 ))

    i=$(( i + 1 ))
  done
  DEFER_SIGNAL=0
  if [ -n "${DEFERRED_SIGNAL_CODE}" ]; then
    on_signal "${DEFERRED_SIGNAL_CODE}"
  fi

  python3 - \
    --commit "${commit}" \
    --n "${n_copies}" \
    --repeat "${repeat_num}" \
    --jobs "${jobs}" \
    --work "${work_dir}" \
    --out "${out_file}" \
    --waited "${waited_seconds}" \
    --wait-reasons "${wait_reasons}" \
    ${target_dir_args[@]+"${target_dir_args[@]}"} \
    ${tmp_dir_args[@]+"${tmp_dir_args[@]}"} \
    -- \
    ${cargo_args[@]+"${cargo_args[@]}"} <<'PY' &
import argparse
from datetime import datetime, timezone
import json
import os
import signal
import subprocess
import sys
import tempfile
import time

GIB = 1024 ** 3
MIN_FREE_BYTES = 20 * GIB


class SignalInterrupt(BaseException):
    def __init__(self, signum):
        super().__init__(signum)
        self.signum = signum

def statvfs_avail_bytes(path):
    st = os.statvfs(path)
    return st.f_bavail * st.f_frsize

def read_proc_stat_busy():
    with open("/proc/stat", "r", encoding="utf-8") as f:
        for line in f:
            if line.startswith("cpu "):
                parts = line.split()
                # user nice system idle iowait irq softirq steal
                nums = [int(x) for x in parts[1:]]
                user = nums[0] if len(nums) > 0 else 0
                nice = nums[1] if len(nums) > 1 else 0
                system = nums[2] if len(nums) > 2 else 0
                irq = nums[5] if len(nums) > 5 else 0
                softirq = nums[6] if len(nums) > 6 else 0
                steal = nums[7] if len(nums) > 7 else 0
                return user + nice + system + irq + softirq + steal
    return 0

def read_pressure_some_totals():
    res = {}
    for kind in ("io", "cpu", "memory"):
        val = None
        try:
            with open(f"/proc/pressure/{kind}", "r", encoding="utf-8") as f:
                for line in f:
                    if line.startswith("some "):
                        for tok in line.split():
                            if tok.startswith("total="):
                                val = int(tok.split("=", 1)[1])
                                break
                        break
        except OSError:
            val = None
        res[kind] = val
    return res

def read_cgroup_memory_max():
    cg_path = None
    try:
        with open("/proc/self/cgroup", "r", encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if line.startswith("0::"):
                    cg_path = line[3:]
                    break
    except OSError:
        return None
    if cg_path is None:
        return None
    full = os.path.join("/sys/fs/cgroup", cg_path.lstrip("/"), "memory.max")
    try:
        with open(full, "r", encoding="utf-8") as f:
            raw = f.read().strip()
        if raw.isdigit():
            return int(raw)
        return raw
    except OSError:
        return None

def dir_disk_bytes(root):
    seen = set()
    total = 0
    stack = [root]
    while stack:
        cur = stack.pop()
        try:
            with os.scandir(cur) as it:
                for entry in it:
                    try:
                        st = entry.stat(follow_symlinks=False)
                    except OSError:
                        continue
                    key = (st.st_dev, st.st_ino)
                    if key in seen:
                        continue
                    seen.add(key)
                    total += st.st_blocks * 512
                    if entry.is_dir(follow_symlinks=False):
                        stack.append(entry.path)
        except OSError:
            continue
    return total

def find_descendant_pids(sessions, run_id):
    pids = []
    self_pid = os.getpid()
    marker = f"FGOS_PTR_RUN_ID={run_id}".encode("utf-8") if run_id else None
    try:
        names = os.listdir("/proc")
    except OSError:
        return pids
    for name in names:
        if not name.isdigit():
            continue
        pid = int(name)
        if pid == self_pid:
            continue
        matched = False
        is_zombie = False
        try:
            with open(f"/proc/{pid}/stat", "r", encoding="utf-8") as f:
                s = f.read()
            rp = s.rfind(")")
            if rp >= 0:
                fields = s[rp + 2:].split()
                if len(fields) >= 4:
                    state = fields[0]
                    if state == "Z":
                        is_zombie = True
                    else:
                        pgrp = int(fields[2])
                        sid = int(fields[3])
                        if pgrp in sessions or sid in sessions:
                            matched = True
        except OSError:
            continue
        if is_zombie:
            continue
        if not matched and marker is not None:
            try:
                with open(f"/proc/{pid}/environ", "rb") as ef:
                    raw_env = ef.read()
                if marker in raw_env.split(b"\x00"):
                    matched = True
            except OSError:
                pass
        if matched:
            pids.append(pid)
    return pids

def decode_wait_status(status):
    code = os.waitstatus_to_exitcode(status)
    return code if code >= 0 else 128 + (-code)

def reap_finished_parents(procs, active_indices, wall_seconds, exit_codes, launch_times, cpu_acc):
    still = []
    for i in active_indices:
        pid = procs[i].pid
        try:
            wpid, status, rusage = os.wait4(pid, os.WNOHANG)
        except ChildProcessError:
            wpid = pid
            status = 0
            rusage = None
        if wpid != 0:
            wall_seconds[i] = round(time.monotonic() - launch_times[i], 6)
            exit_codes[i] = decode_wait_status(status)
            procs[i].returncode = exit_codes[i]
            if rusage is not None:
                cpu_acc[0] += rusage.ru_utime + rusage.ru_stime
        else:
            still.append(i)
    return still

def kill_all_children(procs, active_indices, all_sessions, run_id, wall_seconds, exit_codes, launch_times, cpu_acc):
    if not all_sessions and not active_indices:
        return active_indices

    active_indices = reap_finished_parents(
        procs, active_indices, wall_seconds, exit_codes, launch_times, cpu_acc
    )
    descendants = find_descendant_pids(all_sessions, run_id)
    if not active_indices and not descendants:
        return active_indices

    for sid in all_sessions:
        try:
            os.killpg(sid, signal.SIGTERM)
        except (ProcessLookupError, PermissionError):
            pass
    for p in descendants:
        try:
            os.kill(p, signal.SIGTERM)
        except (ProcessLookupError, PermissionError):
            pass

    deadline = time.monotonic() + 0.5
    while time.monotonic() < deadline:
        active_indices = reap_finished_parents(
            procs, active_indices, wall_seconds, exit_codes, launch_times, cpu_acc
        )
        descendants = find_descendant_pids(all_sessions, run_id)
        if not active_indices and not descendants:
            return active_indices
        time.sleep(0.05)

    for _ in range(10):
        active_indices = reap_finished_parents(
            procs, active_indices, wall_seconds, exit_codes, launch_times, cpu_acc
        )
        descendants = find_descendant_pids(all_sessions, run_id)
        if not active_indices and not descendants:
            break
        for sid in all_sessions:
            try:
                os.killpg(sid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass
        for p in descendants:
            try:
                os.kill(p, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass
        for i in list(active_indices):
            pid = procs[i].pid
            try:
                wpid, status, rusage = os.wait4(pid, 0)
                wall_seconds[i] = round(time.monotonic() - launch_times[i], 6)
                exit_codes[i] = decode_wait_status(status)
                procs[i].returncode = exit_codes[i]
                cpu_acc[0] += rusage.ru_utime + rusage.ru_stime
            except ChildProcessError:
                wall_seconds[i] = round(time.monotonic() - launch_times[i], 6)
                exit_codes[i] = 137
                procs[i].returncode = 137
        active_indices = []
        if not find_descendant_pids(all_sessions, run_id):
            break
        time.sleep(0.05)

    return active_indices

def ignore_termination_signals():
    for sig_name in ("SIGTERM", "SIGINT", "SIGHUP", "SIGQUIT"):
        sig = getattr(signal, sig_name, None)
        if sig is not None:
            signal.signal(sig, signal.SIG_IGN)

def main():
    raw_argv = sys.argv[1:]
    if "--" in raw_argv:
        idx = raw_argv.index("--")
        opt_argv = raw_argv[:idx]
        cargo_args = raw_argv[idx + 1:]
    else:
        opt_argv = raw_argv
        cargo_args = []

    ap = argparse.ArgumentParser()
    ap.add_argument("--commit", required=True)
    ap.add_argument("--n", type=int, required=True)
    ap.add_argument("--repeat", type=int, required=True)
    ap.add_argument("--jobs", type=int, required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--waited", type=float, required=True)
    ap.add_argument("--wait-reasons", default="")
    ap.add_argument("--target-dir", action="append", required=True)
    ap.add_argument("--tmp-dir", action="append", required=True)
    opts = ap.parse_args(opt_argv)

    n = opts.n
    target_dirs = opts.target_dir
    tmp_dirs = opts.tmp_dir
    if len(target_dirs) != n or len(tmp_dirs) != n:
        sys.exit(2)

    run_id = f"ptr-{os.getpid()}-{int(time.monotonic() * 1000000)}"
    procs = []
    all_sessions = set()
    active = []
    wall_seconds = [0.0] * n
    exit_codes = [0] * n
    launch_times = [0.0] * n
    cpu_acc = [0.0]
    log_files = []

    def handle_sig(signum, _frame):
        raise SignalInterrupt(signum)

    for sig_name in ("SIGTERM", "SIGINT", "SIGHUP", "SIGQUIT"):
        sig = getattr(signal, sig_name, None)
        if sig is not None:
            signal.signal(sig, handle_sig)

    free_disk_before = statvfs_avail_bytes(opts.work)
    free_disk_lowest = free_disk_before
    stat_before = read_proc_stat_busy()
    psi_before = read_pressure_some_totals()
    start_iso = datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    t_window_start = time.monotonic()

    cmd = ["cargo", "test", "--offline", "--no-fail-fast", *cargo_args]
    disk_abort = False

    try:
        for i in range(n):
            env = os.environ.copy()
            env["CARGO_BUILD_JOBS"] = str(opts.jobs)
            env["CARGO_INCREMENTAL"] = "0"
            env["CARGO_TARGET_DIR"] = target_dirs[i]
            env["TMPDIR"] = tmp_dirs[i]
            env["FGOS_PTR_RUN_ID"] = run_id
            lf = tempfile.TemporaryFile(
                mode="w+", encoding="utf-8", errors="replace", dir=opts.work
            )
            log_files.append(lf)
            p = subprocess.Popen(
                cmd,
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=lf,
                stderr=subprocess.STDOUT,
                start_new_session=True,
            )
            procs.append(p)
            all_sessions.add(p.pid)
            launch_times[i] = time.monotonic()
            active.append(i)

        next_disk_check = time.monotonic() + 5.0

        while active:
            active = reap_finished_parents(
                procs, active, wall_seconds, exit_codes, launch_times, cpu_acc
            )
            if not active:
                break

            now = time.monotonic()
            if now >= next_disk_check:
                avail = statvfs_avail_bytes(opts.work)
                if avail < free_disk_lowest:
                    free_disk_lowest = avail
                if avail < MIN_FREE_BYTES:
                    disk_abort = True
                    active = kill_all_children(
                        procs, active, all_sessions, run_id, wall_seconds, exit_codes, launch_times, cpu_acc
                    )
                    break
                next_disk_check = now + 5.0

            time.sleep(0.2)

        ignore_termination_signals()
        active = kill_all_children(
            procs, active, all_sessions, run_id, wall_seconds, exit_codes, launch_times, cpu_acc
        )
    except SignalInterrupt as sig_exc:
        ignore_termination_signals()
        kill_all_children(
            procs, active, all_sessions, run_id, wall_seconds, exit_codes, launch_times, cpu_acc
        )
        for lf in log_files:
            try:
                lf.close()
            except OSError:
                pass
        sys.exit(128 + sig_exc.signum)
    except BaseException:
        ignore_termination_signals()
        kill_all_children(
            procs, active, all_sessions, run_id, wall_seconds, exit_codes, launch_times, cpu_acc
        )
        for lf in log_files:
            try:
                lf.close()
            except OSError:
                pass
        raise

    t_window_end = time.monotonic()
    window_wall = max(t_window_end - t_window_start, 1e-6)
    avail_after = statvfs_avail_bytes(opts.work)
    if avail_after < free_disk_lowest:
        free_disk_lowest = avail_after

    stat_after = read_proc_stat_busy()
    psi_after = read_pressure_some_totals()
    clk_tck = os.sysconf("SC_CLK_TCK")
    machine_cpu_seconds = max(0.0, (stat_after - stat_before) / float(clk_tck))
    copies_cpu_seconds = cpu_acc[0]

    stalled_share = {}
    for kind in ("io", "cpu", "memory"):
        b = psi_before.get(kind)
        a = psi_after.get(kind)
        if b is not None and a is not None and a >= b:
            stalled_share[kind] = round(min(1.0, (a - b) / (window_wall * 1_000_000.0)), 6)
        else:
            stalled_share[kind] = None

    max_target_bytes = max((dir_disk_bytes(d) for d in target_dirs), default=0)
    cgroup_memory_max = read_cgroup_memory_max()

    reasons = [r for r in opts.wait_reasons.split(",") if r]
    other_cpu_seconds = max(0.0, machine_cpu_seconds - copies_cpu_seconds)
    if machine_cpu_seconds > 0.0 and (other_cpu_seconds / machine_cpu_seconds) > 0.20:
        reasons.append("other_cpu_above_20pct")
    if disk_abort:
        reasons.append("disk_below_20gib")

    any_nonzero = any(c != 0 for c in exit_codes)
    failed = disk_abort or any_nonzero

    if disk_abort:
        sys.stderr.write("failed: free disk dropped below 20 GiB while copies ran\n")
    elif any_nonzero:
        for i, c in enumerate(exit_codes):
            if c != 0:
                sys.stderr.write(f"copy {i} exited with code {c}; tail of log:\n")
                try:
                    log_files[i].seek(0)
                    lines = log_files[i].readlines()[-20:]
                    sys.stderr.writelines(lines)
                except OSError:
                    pass

    for lf in log_files:
        try:
            lf.close()
        except OSError:
            pass

    record = {
        "commit": opts.commit,
        "args": cargo_args,
        "n": n,
        "repeat": opts.repeat,
        "jobs": opts.jobs,
        "start": start_iso,
        "wall_seconds": wall_seconds,
        "exit_codes": exit_codes,
        "failed": failed,
        "disk_abort": disk_abort,
        "copies_cpu_seconds": round(copies_cpu_seconds, 6),
        "machine_cpu_seconds": round(machine_cpu_seconds, 6),
        "stalled_share": stalled_share,
        "max_target_bytes": max_target_bytes,
        "free_disk_before_bytes": free_disk_before,
        "free_disk_lowest_bytes": free_disk_lowest,
        "cgroup_memory_max": cgroup_memory_max,
        "waited_seconds": round(opts.waited, 3),
        "disturbed": len(reasons) > 0,
        "disturbed_reasons": reasons,
    }

    out_dir = os.path.dirname(os.path.abspath(opts.out))
    if out_dir:
        os.makedirs(out_dir, exist_ok=True)
    with open(opts.out, "a", encoding="utf-8") as out_f:
        out_f.write(json.dumps(record, separators=(",", ":")) + "\n")
        out_f.flush()
        os.fsync(out_f.fileno())

    if disk_abort:
        sys.exit(13)
    if any_nonzero:
        sys.exit(1)
    sys.exit(0)

if __name__ == "__main__":
    main()
PY
  RUNNER_PID="$!"
  local runner_exit=0
  wait "${RUNNER_PID}" || runner_exit=$?
  RUNNER_PID=""

  return "${runner_exit}"
}

run_table() {
  if [ "$#" -ne 1 ]; then
    usage
    exit 2
  fi
  local jsonl_file="$1"
  if [ ! -f "${jsonl_file}" ]; then
    printf 'error: jsonl file not found: "%s"\n' "${jsonl_file}" >&2
    exit 2
  fi

  python3 - "${jsonl_file}" <<'PY'
import json, sys

path = sys.argv[1]
rows = []
with open(path, "r", encoding="utf-8") as f:
    for line_no, raw in enumerate(f, 1):
        s = raw.strip()
        if not s:
            continue
        try:
            rows.append(json.loads(s))
        except json.JSONDecodeError as e:
            sys.stderr.write(f"error: invalid JSON on line {line_no}: {e}\n")
            sys.exit(2)

if not rows:
    sys.stderr.write("error: no rows in jsonl file\n")
    sys.exit(2)

def slowest_wall(r):
    walls = r.get("wall_seconds") or []
    return max(walls) if walls else 0.0

commits = sorted({str(r.get("commit") or "") for r in rows})
if len(commits) > 1:
    sys.stderr.write(f"warning: mixed commits in {path}: {', '.join(commits)}\n")

args_sets = {tuple(r.get("args") or []) for r in rows}
if len(args_sets) > 1:
    sys.stderr.write(f"warning: mixed cargo args in {path}\n")

seen_pairs = {}
dup_pairs = []
for r in rows:
    pair = (int(r.get("n", 0)), int(r.get("repeat", 0)))
    seen_pairs[pair] = seen_pairs.get(pair, 0) + 1
    if seen_pairs[pair] == 2:
        dup_pairs.append(f"({pair[0]}, {pair[1]})")
if dup_pairs:
    sys.stderr.write(f"warning: duplicate (N, repeat) rows in {path}: {', '.join(dup_pairs)}\n")

n1_undisturbed = [
    slowest_wall(r)
    for r in rows
    if r.get("n") == 1 and not r.get("failed") and not r.get("disturbed") and slowest_wall(r) > 0.0
]
n1_all_ok = [
    slowest_wall(r)
    for r in rows
    if r.get("n") == 1 and not r.get("failed") and slowest_wall(r) > 0.0
]
if n1_undisturbed:
    mean_n1 = sum(n1_undisturbed) / len(n1_undisturbed)
    if len(n1_all_ok) > len(n1_undisturbed):
        sys.stderr.write("warning: excluded disturbed N=1 row(s) from baseline mean\n")
elif n1_all_ok:
    mean_n1 = sum(n1_all_ok) / len(n1_all_ok)
    sys.stderr.write("warning: N=1 baseline mean uses only disturbed row(s)\n")
else:
    mean_n1 = None

rows_sorted = sorted(rows, key=lambda r: (int(r.get("n", 0)), int(r.get("repeat", 0))))

header = (
    "| N | repeat | jobs | slowest wall (s) | runs/hr | slowdown | "
    "copy CPU (s) | machine CPU (s) | other CPU % | io % | cpu % | mem % | "
    "max target (GiB) | min free (GiB) | exit | disturbed |"
)
sep = (
    "|---:|---:|---:|---:|---:|---:|"
    "---:|---:|---:|---:|---:|---:|"
    "---:|---:|---|---|"
)
print(header)
print(sep)

gib = 1024.0 ** 3
for r in rows_sorted:
    n = int(r["n"])
    rep = int(r["repeat"])
    jobs = int(r["jobs"])
    slowest = slowest_wall(r)
    failed = bool(r.get("failed"))
    if not failed and slowest > 0.0:
        rph_s = f"{(3600.0 * n / slowest):.1f}"
    else:
        rph_s = "-"

    if not failed and mean_n1 is not None and mean_n1 > 0.0 and slowest > 0.0:
        slowdown_s = f"{(slowest / mean_n1):.2f}"
    else:
        slowdown_s = "-"

    copy_cpu = float(r.get("copies_cpu_seconds") or 0.0)
    mach_cpu = float(r.get("machine_cpu_seconds") or 0.0)
    other_pct = (100.0 * max(0.0, mach_cpu - copy_cpu) / mach_cpu) if mach_cpu > 0.0 else 0.0

    ss = r.get("stalled_share") or {}
    def fmt_pct(k):
        v = ss.get(k)
        return f"{(float(v) * 100.0):.2f}" if v is not None else "-"

    max_tgt_gib = float(r.get("max_target_bytes") or 0) / gib
    min_free_gib = float(r.get("free_disk_lowest_bytes") or 0) / gib
    exits = ",".join(str(x) for x in (r.get("exit_codes") or []))
    reasons = r.get("disturbed_reasons") or []
    dist_s = ", ".join(reasons) if reasons else ("yes" if r.get("disturbed") else "no")

    print(
        f"| {n} | {rep} | {jobs} | {slowest:.2f} | {rph_s} | {slowdown_s} | "
        f"{copy_cpu:.1f} | {mach_cpu:.1f} | {other_pct:.1f} | "
        f"{fmt_pct('io')} | {fmt_pct('cpu')} | {fmt_pct('memory')} | "
        f"{max_tgt_gib:.3f} | {min_free_gib:.1f} | {exits} | {dist_s} |"
    )
PY
}

if [ "$#" -lt 1 ]; then
  usage
  exit 2
fi

subcommand="$1"
shift

case "${subcommand}" in
  level)
    run_level "$@"
    ;;
  table)
    run_table "$@"
    ;;
  -h|--help|help)
    usage
    exit 0
    ;;
  *)
    printf 'error: unknown subcommand "%s"\n' "${subcommand}" >&2
    usage
    exit 2
    ;;
esac
