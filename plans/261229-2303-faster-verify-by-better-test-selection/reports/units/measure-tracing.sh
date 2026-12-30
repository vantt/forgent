#!/usr/bin/env bash
# Phase 3 measuring, run by the owner in a terminal on fg-server (question q-ufij5osvxg, option A).
# Builds the Rust test binaries of the phase 3 worktree, then measures until nothing is left. Safe to stop and start
# again: every finished measurement is kept. It deletes nothing except the raw trace logs it makes itself.
set -u -o pipefail
NEED_GIB=${NEED_GIB:-45}      # free space wanted before the build starts
FLOOR_GIB=${FLOOR_GIB:-12}    # stop between batches below this
W=${W:-/home/vantt/projects/forgent-worktrees/261229-2303-faster-verify-by-better-test-selection-p03}
T=${T:-$W/plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing}
DATA=${DATA:-$W/.fgos/runtime/tracing-measure}
POLL=${POLL:-300}
mkdir -p "$DATA" || exit 1
exec >>"$DATA/run.log" 2>&1
# A new start replaces a running one: end the older script with everything in its process group, then take the lock.
for old in $(pgrep -f 'units/measure-tracing\.sh'); do
  [ "$old" = "$$" ] && continue
  [ "$(ps -o pgid= -p "$old" | tr -d ' ')" = "$old" ] || continue
  echo "$(date '+%F %T') stopping the older run $old"
  kill -TERM -- "-$old" 2>/dev/null
done
exec 9>"$DATA/run.lock"
flock -w 660 9 || { echo "$(date '+%F %T') the older run did not end; this one stops"; exit 1; }
say() { echo "$(date '+%F %T') $*"; }
free_gib() { df -BG --output=avail "$W" | tail -1 | tr -dc '0-9'; }
finish() { say "END $1"; exit "$2"; }

cd "$W" || finish "worktree missing" 1
# A build directory of its own: every worktree builds into one shared directory, so other builds replaced the binaries
# being measured, and a trim of that directory removed some.
export CARGO_TARGET_DIR=${MEASURE_TARGET:-$DATA/cargo-target}
say "START"
while [ "$(free_gib)" -lt "$NEED_GIB" ]; do
  say "waiting for disk: $(free_gib) GiB free, $NEED_GIB wanted"
  sleep "$POLL"
done
trap 'say "stopped by a signal"; finish "signal" 1' HUP INT TERM
compile() { say "compile, $(free_gib) GiB free"; node "$T/compile.mjs" --data-dir "$DATA" 9>&-; }
compile || finish "compile failed" 1
repairs=0
n=0
while [ "$n" -lt 24 ]; do
  n=$((n + 1))
  [ "$(free_gib)" -ge "$FLOOR_GIB" ] || finish "disk low: $(free_gib) GiB free" 1
  say "batch $n, $(free_gib) GiB free"
  if node "$T/run-batch.mjs" --data-dir "$DATA" 2>&1 9>&- | tee "$DATA/last-batch.log" 9>&-; then
    grep -q ' 0 remain' "$DATA/last-batch.log" && finish "all measured" 0
  elif grep -q 'Compiled binary missing' "$DATA/last-batch.log" && [ "$repairs" -lt 8 ]; then
    # The shared build cache is trimmed when the disk is short: build what is gone and go on.
    repairs=$((repairs + 1))
    say "a built test binary is gone, repair $repairs"
    compile || finish "compile failed" 1
  else
    finish "batch $n failed" 1
  fi
done
finish "work left after $n batches" 1
