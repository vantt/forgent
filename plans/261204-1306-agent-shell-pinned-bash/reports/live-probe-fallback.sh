#!/usr/bin/env bash
# Live probe of the zsh word-split trap check for the fallback CLIs (codex, agy), criterion 6.
# Run from a normal host shell (account homes must be writable), in the forgent main checkout,
# whose .codex/hooks.json and .agents/hooks.json carry the delete-guard rows of the 19:48 release.
# Read-only for the repository: the probes only count words. Outputs go next to this script.
set -u
ROOT=/home/vantt/projects/forgent
OUT="$ROOT/plans/261204-1306-agent-shell-pinned-bash/reports/live-probe-out"
mkdir -p "$OUT"
cd "$ROOT" || exit 1

TRAP='Use your shell tool to run exactly this one command and then report its full output verbatim: IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done; echo "count=$n BASH=$BASH_VERSION ZSH=$ZSH_VERSION"'
FIXED='Use your shell tool to run exactly this one command and then report its full output verbatim: n=0; for i in a b c; do n=$((n+1)); done; echo "count=$n BASH=$BASH_VERSION ZSH=$ZSH_VERSION"'

{
  date -Is
  echo "login shell: $(getent passwd "$USER" | cut -d: -f7)"
  echo "codex: $(CODEX_HOME=/home/vantt/.codex-fgovn command codex --version 2>&1 | tail -1)"
  echo "agy: $(command agy --version 2>&1 | tail -1)"
  cat .fgos/installation/activation.json
} > "$OUT/env.txt" 2>&1

run_codex() { CODEX_HOME=/home/vantt/.codex-fgovn SHELL=/usr/bin/zsh timeout 300 codex exec --dangerously-bypass-approvals-and-sandbox "$1"; }
run_agy() { HOME=/home/vantt/.agy-homes/tetcu72 SHELL=/usr/bin/zsh timeout 300 agy --dangerously-skip-permissions -p "$1"; }

run_codex "$TRAP" > "$OUT/codex-trap.txt" 2>&1; echo "exit=$?" >> "$OUT/codex-trap.txt"
run_codex "$FIXED" > "$OUT/codex-fixed.txt" 2>&1; echo "exit=$?" >> "$OUT/codex-fixed.txt"
run_agy "$TRAP" > "$OUT/agy-trap.txt" 2>&1; echo "exit=$?" >> "$OUT/agy-trap.txt"
run_agy "$FIXED" > "$OUT/agy-fixed.txt" 2>&1; echo "exit=$?" >> "$OUT/agy-fixed.txt"
echo "done: $OUT"
