#!/usr/bin/env bash
# Proves reports/config-after-activation.yaml in a throwaway project whose main checkout holds it: a unit in a linked
# worktree with a read-only main checkout, a phase, a land, and a release with a red test check that must fail.
# `fgos`, `cargo` and `node` are stand-ins that log what a check asked for; `coding verify` is the built pack.
#   usage: prove-config-after-activation.sh <path of the built fgos-coding>
set -euo pipefail
pack=$1
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/prove-config-XXXXXX")
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
export PROOF_LOG="$work/log" PROOF_PACK="$pack" HOME="$work/home" FGOS_STATE_HOME="$work/state" FGOS_STATE_ROOT="$work/state"
unset FGOS_VERIFY_BASE FGOS_RELEASE_BASE FGOS_CODING_VERIFY_DEPTH FGOS_VERIFY_SCOPE FGOS_CONFINED
mkdir -p "$work/bin" "$HOME" "$work/main/.fgos"

cat >"$work/bin/fgos" <<'SHIM'
#!/bin/sh
echo "fgos $*" >>"$PROOF_LOG"
case "$*" in *"test run --scope all"*) exit "${PROOF_TESTS_EXIT:-0}" ;; esac
exit 0
SHIM
for tool in cargo node; do
  printf '#!/bin/sh\ncase "$1" in metadata | --version) exec "$REAL_%s" "$@" ;; esac\necho "%s $*" >>"$PROOF_LOG"\nexit 0\n' "$tool" "$tool" >"$work/bin/$tool"
done
chmod +x "$work/bin/"*
REAL_cargo=$(command -v cargo)
REAL_node=$(command -v node)
export REAL_cargo REAL_node

main="$work/main"
git() { command git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false "$@"; }
{
  printf '# @fgos:v1\nstartContext:\n  languages: [rust, node]\n'
  sed -n '/^verify:/,/^release:/p' "$here/../config-after-activation.yaml" | sed '$d'
} >"$main/.fgos/config.yaml"
printf '.fgos/runtime/\n' >"$main/.gitignore"
printf 'base\n' >"$main/file.txt"
git -C "$main" init -q -b main
git -C "$main" add -A
git -C "$main" commit -q -m base
git -C "$main" worktree add -q -b work "$work/tree"
export PATH="$work/bin:$PATH"

asked() { # <moment> <wanted exit> <flags...>
  local moment=$1 wanted=$2 got=0
  shift 2
  : >"$PROOF_LOG"
  "$pack" verify --moment "$moment" "$@" >"$work/out" 2>&1 || got=$?
  echo "== $moment: exit $got (wanted $wanted)"
  sed 's/^/   /' "$PROOF_LOG"
  [ "$got" -eq "$wanted" ] || { cat "$work/out"; exit 1; }
}

cd "$work/tree"
printf 'changed\n' >file.txt
chmod -R a-w "$main/.fgos"
asked after-unit 0 --dirty --base main
grep -i 'evidence' "$work/out" | sed 's/^/   /'
chmod -R u+w "$main/.fgos"
git commit -q -am work
asked after-phase 0 --base main
asked before-land 0 --base main
git -C "$main" merge -q --ff-only work
cd "$main"
asked before-release 0 --base HEAD
PROOF_TESTS_EXIT=1 asked before-release 1 --base HEAD
grep -E 'counts against|not compared|failed' "$work/out" | sed 's/^/   /'
echo "PROVEN"
