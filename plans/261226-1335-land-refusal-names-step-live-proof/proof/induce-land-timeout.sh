#!/usr/bin/env bash
# Makes one `fgos land` of the activated release run out of time in Git, in a throwaway project, and shows where the
# refusal names its step and Git command: the answer, the friction record and the metric.
# Usage: induce-land-timeout.sh <main checkout>. Prints the evidence; the last line is `RESULT: proven` or
# `RESULT: not proven: <why>`. It writes only under its own temporary directory, which it removes.
# Exit: 0 proven, 1 not proven, 3 cannot run from here.
set -u

main=${1:?usage: induce-land-timeout.sh <main checkout>}
here=$(cd "$(dirname "$0")" && pwd)
since=8cbcd567ea   # the commit that made a refusal name its step and Git command

cannot() { printf 'RESULT: not proven: cannot run here: %s\n' "$1"; exit 3; }
fail() { printf 'RESULT: not proven: %s\n' "$1"; exit 1; }

# A lead, a planner or a worker lives in a PID namespace whose pid 1 is the fgOS gate: there every land goes to the
# host's request window, which would judge it for the real project. Nothing is sent from such a session.
if tr '\0' ' ' < /proc/1/cmdline 2>/dev/null | grep -q ' internal gate '; then
  cannot 'this session runs under the fgOS gate; a supervisor or secretary head, or a plain terminal, can'
fi

field() { python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))[sys.argv[2]])' "$1" "$2"; }
release=$(field "$main/.fgos/installation/activation.json" releasePath) || cannot 'no activation record'
revision=$(field "$release/manifest.json" sourceRevision) || cannot 'no release manifest'
git -C "$main" merge-base --is-ancestor "$since" "$revision" ||
  cannot "the active release $revision does not contain $since"

echo "== Release"
echo "machine:  $(uname -n)"
echo "run at:   $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "release:  ${release##*/}"
echo "revision: $revision (contains $since)"

work=$(mktemp -d "${TMPDIR:-/tmp}/fgos-land-timeout.XXXXXX") || cannot 'no temporary directory'
trap 'rm -rf -- "$work"' EXIT
trap 'exit 130' INT TERM
mkdir "$work/home" "$work/state" "$work/shim"
chmod 700 "$work/state"
real_git=$(command -v git) || cannot 'no git'

# The stand-in passes every call to the real Git. While `stall` exists it lets the first ancestry read through and
# stalls the next one: the first decides whether main is behind and its refusal carries no sub-step, the second belongs
# to the fast-forward of main and its refusal does.
cat > "$work/shim/git" <<SHIM
#!/bin/sh
if [ -e "$work/stall" ]; then
  for a in "\$@"; do
    if [ "\$a" = merge-base ] && ! mkdir "$work/first-read" 2>/dev/null; then exec sleep 90; fi
  done
fi
exec "$real_git" "\$@"
SHIM
chmod 755 "$work/shim/git"

# Every call below starts from an empty environment: no head's request socket, role or state directory reaches it. It
# works on the throwaway project; the one thing it asks outside is the account's message-bus lock, after a land.
g() {
  env -i PATH="$PATH" HOME="$work/home" GIT_CONFIG_NOSYSTEM=1 \
    "$real_git" -c user.name=proof -c user.email=proof@example.invalid "$@"
}
p() { g -C "$work/project" "$@"; }
land() {
  (cd "$work/project" && env -i PATH="$work/shim:$PATH" HOME="$work/home" FGOS_STATE_ROOT="$work/state" \
    FGOS_SESSION_ID=land-timeout-proof FGOS_ACTIVE_RELEASE_PATH="$release" \
    FGOS_ACTIVE_MANIFEST_PATH="$release/manifest.json" timeout 300 "$release/bin/fgos" land "$1" 2>&1)
}
topic() {
  p checkout -q -b "$1" main && echo "$1" > "$work/project/$1.txt" && p add "$1.txt" &&
    p commit -qm "$1" && p checkout -q main
}

# What an initialised project holds before its first land, as the repository's own land scene writes it
# (`land_scene` in apps/fgos/tests/pack_release.rs).
initialised() {
  local fgos="$work/project/.fgos" events="$work/project/.git/fgos"
  mkdir -p "$fgos/locks/activation.lock" "$events/events/locks" &&
    chmod 700 "$events" "$events/events/locks" &&
    echo '{"at":"fixture","v":1,"lock":"activation","by":"fgos git"}' > "$fgos/locks/activation.lock/TOMBSTONE" &&
    echo '{"v":1,"projectId":"0123456789abcdef0123456789abcdef","handle":"demo","createdAt":"2026-01-01T00:00:00Z"}' \
      > "$fgos/project.json" &&
    echo '# @fgos:v1' > "$fgos/config.yaml" &&
    echo 'proof-abcdef' > "$work/state/machine-id" && chmod 600 "$work/state/machine-id" &&
    echo '.fgos/' >> "$work/project/.git/info/exclude"
}

{
  g init -q --bare -b main "$work/remote.git" &&
    g init -q -b main "$work/project" &&
    p remote add origin "$work/remote.git" &&
    p config user.name proof && p config user.email proof@example.invalid &&
    initialised &&
    echo base > "$work/project/base.txt" && p add base.txt && p commit -qm init &&
    p push -q -u origin main && p remote set-head origin main &&
    topic control && topic timed-out
} || fail 'the throwaway project could not be made'

# Without the stall the same project must land, or a refusal below would prove nothing.
echo; echo "== Control: a land with Git answering"
answer=$(land control); code=$?
printf '%s\nexit %s\n' "$answer" "$code"
[ "$code" -eq 0 ] || fail 'the control land did not land'

# Another clone moves the remote, so the next land has a catch-up to do.
{
  g clone -q "$work/remote.git" "$work/other" && echo moved > "$work/other/moved.txt" &&
    g -C "$work/other" add moved.txt && g -C "$work/other" commit -qm moved &&
    g -C "$work/other" push -q origin main
} || fail 'the remote could not be moved'
tip=$(g -C "$work/remote.git" rev-parse main)

echo; echo "== Answer of the land whose Git call does not return"
: > "$work/stall"
answer=$(land timed-out); code=$?
rm -f "$work/stall"
printf '%s\nexit %s\n' "$answer" "$code"
[ "$code" -ne 0 ] || fail 'the stalled land was not refused'
[ "$(g -C "$work/remote.git" rev-parse main)" = "$tip" ] || fail 'the refused land moved the remote'

echo
python3 "$here/check-refusal-evidence.py" "$work/project/.fgos/observe" "$answer"
