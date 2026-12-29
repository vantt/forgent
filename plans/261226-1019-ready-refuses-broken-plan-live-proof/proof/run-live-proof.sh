#!/usr/bin/env bash
# Shows on the activated release that `ready` refuses a plan that breaks the plan contract and accepts one that keeps
# it. Run it from the main checkout as the secretary. It prints the evidence, exits 0 only when every step held, and
# removes the two scratch directories it made. It never touches a directory it did not make.
set -u

here=$(cd "$(dirname "$0")" && pwd) || exit 1
root=$(cd "$here/../../.." && pwd) || exit 1
cd "$root" || exit 1

carries=28d303d2ed4bc33384031ba88467d0fb5078169a
broken=scratch-live-proof-broken
valid=scratch-live-proof-valid
made_broken=no
made_valid=no
broken_open=no
valid_open=no

fail() { printf 'FAILED: %s\n' "$1"; exit 1; }

withdraw() {
  if fgos backlog set "plan:$1" --status withdrawn --reason "scratch plan of a live proof"; then
    printf 'withdrawn: plan:%s\n' "$1"
  else
    printf 'FAILED: plan:%s is still ready; run: fgos backlog set plan:%s --status withdrawn\n' "$1" "$1"
    return 1
  fi
}

drop() { rm -f "plans/$1/plan.md"; rmdir "plans/$1"; }

# Whether the door refused before it wrote anything. Any other failure (a timeout, a signal) may have been recorded.
refused_unwritten() { printf '%s' "$1" | grep -Eq 'plan-contract-failed|end-state-not-approved'; }

# The directories go first: a `fgos backlog checkpoint` lands any uncommitted plan.md of the main checkout.
cleanup() {
  code=$?
  trap - EXIT
  if [ "$made_broken" = yes ]; then drop "$broken" || code=1; fi
  if [ "$made_valid" = yes ]; then drop "$valid" || code=1; fi
  if [ "$broken_open" = yes ]; then withdraw "$broken" || code=1; fi
  if [ "$valid_open" = yes ]; then withdraw "$valid" || code=1; fi
  if [ -n "$(git log -1 --format=%h HEAD -- "plans/$broken" "plans/$valid")" ]; then
    printf 'FAILED: a checkpoint landed a scratch plan; remove it from main\n'
    code=1
  fi
  if [ "$code" -eq 0 ]; then printf 'RESULT: proven\n'; else printf 'RESULT: not proven\n'; fi
  exit "$code"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

[ "$(git rev-parse --path-format=absolute --git-dir)" = "$(git rev-parse --path-format=absolute --git-common-dir)" ] \
  || fail "not the main checkout"
[ "${FGOS_HEAD_PERSONA:-none}" = secretary ] || fail "run it as the secretary"
[ ! -e "plans/$broken" ] || fail "plans/$broken already exists"
[ ! -e "plans/$valid" ] || fail "plans/$valid already exists"

printf '## Release\n'
release=$(node -p 'require("./.fgos/installation/activation.json").releasePath') || fail "no activation record"
revision=$(node -p 'require(process.argv[1]).sourceRevision' "$release/manifest.json") || fail "no release manifest"
printf 'date: %s\nhost: %s\npersona: %s\nfgos: %s\nrelease: %s\nsource revision: %s\n' \
  "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$(hostname)" "${FGOS_HEAD_PERSONA:-none}" "$(command -v fgos)" "$release" "$revision"
git merge-base --is-ancestor "$carries" "$revision" || fail "the release does not carry $carries"
printf 'carries %s: yes\n' "$carries"

printf '\n## Scratch plans, judged before the door\n'
mkdir "plans/$broken" || fail "cannot make plans/$broken"
made_broken=yes
mkdir "plans/$valid" || fail "cannot make plans/$valid"
made_valid=yes
cp "$here/valid-plan.md" "plans/$valid/plan.md" || fail "cannot write the valid plan"
# The broken plan is the valid one without its blockedBy line: one fault, one named rule.
sed '/^blockedBy:/d' "$here/valid-plan.md" > "plans/$broken/plan.md" || fail "cannot write the broken plan"
fgos coding plan check "plans/$valid" --as ready || fail "the valid scratch plan does not pass the check"

printf '\n## The broken plan is refused\n'
broken_open=yes
out=$(fgos backlog set "plan:$broken" --status ready 2>&1)
rc=$?
if [ "$rc" -ne 0 ] && refused_unwritten "$out"; then broken_open=no; fi
printf '$ fgos backlog set plan:%s --status ready\n%s\nexit: %s\n' "$broken" "$out" "$rc"
[ "$rc" -ne 0 ] || fail "the broken plan was accepted"
printf '%s' "$out" | grep -q 'plan-contract-failed' || fail "refused, but not with plan-contract-failed"
printf '%s' "$out" | grep -q 'blockedBy' || fail "the refusal does not name the broken rule"

printf '\n## The valid plan goes ready\n'
valid_open=yes
out=$(fgos backlog set "plan:$valid" --status ready 2>&1)
rc=$?
if [ "$rc" -ne 0 ] && refused_unwritten "$out"; then valid_open=no; fi
printf '$ fgos backlog set plan:%s --status ready\n%s\nexit: %s\n' "$valid" "$out" "$rc"
[ "$rc" -eq 0 ] || fail "the valid plan was refused"
if printf '%s' "$out" | grep -q 'planCheck'; then fail "the answer says no check was shipped"; fi

printf '\n## Cleanup\n'
