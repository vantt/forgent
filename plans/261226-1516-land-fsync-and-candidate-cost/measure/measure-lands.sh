#!/usr/bin/env bash
# Measures the fsync calls and the candidate cost of a paths land and a branch land, on a throwaway clone.
#
# usage: measure-lands.sh <checkout to measure> <empty work directory on a real disk, not tmpfs>
#
# Each kind of land runs three times untraced (times) and once under strace (counts), and origin is two commits ahead
# each time, as in the 2026-12-18 trace. Needs strace and python3. Writes only to the work directory and, when it is
# set, to CARGO_TARGET_DIR.
set -euo pipefail
repo=$(cd "$1" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$2"
work=$(cd "$2" && pwd)
export LC_ALL=C
if [ -n "$(ls -A "$work")" ]; then
  echo "refused: $work is not empty" >&2
  exit 1
fi
load() { cut -d' ' -f1 /proc/loadavg; }

# The probe, built from a copy. A read-only shared Cargo home is read through links, never written.
cp -r "$here/land-probe" "$work/probe"
sed -i "s|REPO|$repo|" "$work/probe/Cargo.toml"
cp "$repo/Cargo.lock" "$work/probe/Cargo.lock"
shared=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$work/cargo/registry"
ln -s "$shared/registry/index" "$work/cargo/registry/index"
ln -s "$shared/registry/cache" "$work/cargo/registry/cache"
export RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$work/build}
(cd "$work/probe" && CARGO_HOME=$work/cargo cargo build -q --release --offline -j 8)
probe=$CARGO_TARGET_DIR/release/land-probe

# The fixture: a bare origin, the main checkout, a second clone that moves origin, and topic branches.
fix=$work/fixture
mkdir -p "$fix/state"
chmod 700 "$fix" "$fix/state"
cd "$fix"
git clone -q --bare --single-branch -b main --depth 50 "file://$repo" origin.git
git -C origin.git remote remove origin
git clone -q "file://$fix/origin.git" main
git clone -q "file://$fix/origin.git" other
git -C main remote set-url origin "$fix/origin.git"
for c in main other; do
  git -C "$c" config user.name Fixture
  git -C "$c" config user.email fixture@example.invalid
done
mkdir -p main/.fgos/locks/activation.lock seed
printf '{"lock":"activation","by":"fgos git","at":"fixture"}' > main/.fgos/locks/activation.lock/TOMBSTONE
# As many loose objects as the live main checkout holds, so every object directory exists.
for i in $(seq 1 2600); do echo "seed $i" > "seed/$i"; done
ls -d "$fix"/seed/* | git -C main hash-object -w --stdin-paths > /dev/null
for i in 1 2 3 4; do
  git -C other checkout -q -b "topic$i" origin/main
  for k in 1 2 3; do echo "topic $i $k" > "other/docs/probe-topic-$i-$k.md"; done
  git -C other add docs
  git -C other commit -qm "topic $i"
  git -C main fetch -q ../other "topic$i:topic$i"
done
git -C other checkout -q -B main origin/main

advance() {
  git -C other pull -q --ff-only origin main
  for k in 1 2; do
    echo "moved $1 $k" > "other/docs/probe-moved-$1-$k.md"
    git -C other add docs
    git -C other commit -qm "moved $1 $k"
  done
  git -C other push -q origin main
}

# one <paths|branch> <number> <plain|traced>
one() {
  local what="topic$2" out="$work/$1-$2.out" before
  advance "$1$2"
  if [ "$1" = paths ]; then
    what="docs/probe-paths-$2.md"
    echo "paths $2" > "main/$what"
  fi
  before=$(load)
  if [ "$3" = traced ]; then
    strace -f -y -ttt -T -s 400 -o "$work/$1.trace" \
      -e trace=fsync,fdatasync,syncfs,open,openat,creat,rename,renameat,renameat2,link,linkat,unlink,unlinkat,mkdir,mkdirat,rmdir \
      "$probe" "$fix" "$1" "$what" "$1$2" > "$out" 2>&1
  else
    "$probe" "$fix" "$1" "$what" "$1$2" > "$out" 2>&1
  fi
  if ! grep -q 'result=Ok' "$out"; then
    echo "the $1 land failed:" >&2
    cat "$out" >&2
    exit 1
  fi
  if [ "$3" = traced ]; then
    echo "$1 land, traced, load $before to $(load): $(python3 "$here/count-fsyncs.py" "$work/$1.trace")"
  else
    echo "$1 land $2, load $before to $(load): $(python3 "$here/read-land.py" "$out")"
  fi
}

echo "measured $(git -C "$repo" rev-parse HEAD), $(git -C main ls-files | wc -l) tracked files, $(nproc) CPUs"
for n in 1 2 3; do
  one paths "$n" plain
  one branch "$n" plain
done
one paths 4 traced
one branch 4 traced
