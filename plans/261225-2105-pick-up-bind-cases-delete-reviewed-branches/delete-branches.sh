#!/usr/bin/env bash
# Deletes the 41 local branches reviewed in plans/discussions/ds-q6kga54hr6-discover-p-ze62ygxmgw/DISCUSSION.md.
# Run on fg-server2, in the main checkout:
#   bash delete-branches.sh            reports the state of each branch and changes nothing
#   bash delete-branches.sh --delete   deletes each branch whose tip is still the reviewed one
# A branch that fails a check is skipped and named. A second run is harmless.
set -u

mode=check
case "${1:-}" in
  '') ;;
  --delete) mode=delete ;;
  *) echo "usage: delete-branches.sh [--delete]" >&2; exit 2 ;;
esac

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
if [ "$(git rev-parse --absolute-git-dir)" != "$root/.git" ]; then
  echo "run this in the main checkout, not in a linked worktree" >&2
  exit 2
fi

# Elsewhere every branch would look gone.
if [ "$(uname -n)" != fg-server2 ] || ! git rev-parse --verify --quiet refs/heads/main >/dev/null; then
  echo "these branches are on fg-server2 only; nothing was checked" >&2
  exit 2
fi

# The one branch whose test cases must be on main before it goes.
holds_cases='execution-read-door/parity-runner'
results='plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/bind-case-results.tsv'

log=/dev/null
if [ "$mode" = delete ]; then
  mkdir -p .fgos/runtime/tmp || exit 2
  log=.fgos/runtime/tmp/delete-reviewed-branches.log
  # Kept from the first run, so a second run does not lose the list from before any delete.
  before=.fgos/runtime/tmp/reviewed-branches-before.txt
  if [ ! -s "$before" ]; then
    git for-each-ref --format='%(refname) %(objectname)' refs/heads >"$before" || exit 2
  fi
  echo "run $(date '+%Y-%m-%dT%H:%M:%S%z')" >>"$log" || exit 2
fi
say() { printf '%s\n' "$1" | tee -a "$log"; }

gone=0 ready=0 deleted=0 skipped=0
while read -r branch tip <&3; do
  now=$(git rev-parse --verify --quiet "refs/heads/$branch")
  if [ -z "$now" ]; then
    gone=$((gone + 1)); say "gone     $branch"; continue
  fi
  if [ "$now" != "$tip" ]; then
    skipped=$((skipped + 1)); say "skip     $branch: tip is $now, reviewed at $tip"; continue
  fi
  if [ "$branch" = "$holds_cases" ] && ! git cat-file -e "refs/remotes/origin/main:$results" 2>/dev/null; then
    skipped=$((skipped + 1)); say "skip     $branch: its test cases are not on origin/main yet"; continue
  fi
  if [ "$mode" = check ]; then
    ready=$((ready + 1)); say "ready    $branch $tip"; continue
  fi
  if answer=$(fgos worktree remove --branch "$branch" --delivered-to "$tip" 2>&1 </dev/null); then
    deleted=$((deleted + 1)); say "deleted  $branch $tip"
  else
    skipped=$((skipped + 1)); say "skip     $branch: $(printf '%s' "$answer" | tr '\n' ' ')"
  fi
done 3<<'BRANCHES'
fix/codex-hook-trust b88ef47767ce33cdabc211379eb0f2e9ab61475e
harden/ci-gc-control 89230ebac720e48133cc689695fe25ab9f56b3db
harden/t8-p05-source-doctrine d0d5a42a167152ed34481f2a42b32c82a23e42c7
harden/t8-p09-distill bf2ba97cce08852cc0cbb06ff5d9d328e4253896
mail/v9-accept-row 8fd4bc3ae62a94af2bc00ab73e70fcd911b7e8d6
s6/fix-refresh-live-token 8d43087f49f5610c40a6c268179aa332edfebca4
s6/p06b 3f21f1624a45698110f8736964da0bb586436fee
s6/p11b 0363a11fc9191c9a8d81c3921552ab31cbd321df
shape/secretary-supervisor-powers 7d526691979058bd237be04534f0b7b6bed68736
shape/supervisor-review-2 0eeba41e52e57639b44bdbbb96a717a0084392e7
shape/work-data-model 67e6e32397deca0d0a665f3346943cf2dcbc1597
sv/fix-dead-writer-recover 179643919cc643e9009bdcc3156112838d6601f2
sv/fix-land-dirty 74922c0e7af8cb06d6bdd570df1fab6cf367008a
sv/fix-lead-worktree 19a938e5016d12368525d9436c97dc05c30d4fd0
sv/fix-retained-chains 2d98c4b0843e242ad40d9f913831947b7f0b832c
sv/fix-ticket-detail 93fbb506a71b4b441d90ea00d048bcfc7eab6d89
sv/p03 48daba0e9a72a8b2841bcbfa69dfcfe6e513a4bf
sv/p04 848622d33643ce77490609fc7080a780e884da7a
sv/p05 fdcd844bc108f681c9c9549f9a8e4689f8e6339a
sv/p06 7c1635dc0bb8cf45e7ce2a27d5cfb62ed3352e45
sv/p06b 0b037983847c1d8c37c3ca28bf70a0ff9cc56e7d
sv/p07a c09846f366c76bd3278cd87d0f1f56adf04c5878
sv/p07a2 9b2473accd31d64423d90e5b0c8037357b997052
sv/p10 26f1f1b3620b4f92103566fd663dcc685cfaf8d4
sv/p14a 48d3ed4c8068d89a4445c02d52afe965764d2abc
sv/p15 0f6275ec9d395aadb3db6e76e11186ad4350c552
trial/shaper-workfree 2792f524fb09b83ebe37f36ae02e76e0005590a9
v7-invocation-names-fix 72bde6597f52ba4fee0b9633e38039e542538808
backup/main-checkout-20261118 1ba5ecbd3ce59ad64bebdd34d380bd1aee0f8297
cook/zombie-land 3dcebbccc4b63a79635ae21f1bf6926c7e857088
execution-read-door/parity-runner ea9b79ea77faf931557da84651b94af3fbd9d184
opc/scan-lows d184840f7f5c876786b539c353e0791018a89e92
work/es-ab-head 9c376bffc24881b5585a7f492268aa41acf61f7f
mail/frame-reword-remeasure-plan 7b335fc67f2f1023d8cdd6cbaa445f2c9a7bfe91
mail/live-confined-zombie 063ec3059b1300adc17fa7841c5f65d516826e56
research/rust-verb-migration 442388dc9a5bf7e1b82dd1f64a4f9e11a43a8b58
research/three-layer-vision-gap 68551ddc19f2d88eb79e12861e9750b7fb3f0f76
harden/t2-p08-census-slices 984847d5c24718e3e3f12a5bfbbd7bb5210d8f9a
s6/p19c-run 93798db0607d8c178a4fba13296b15a8f3aca2ad
s6/p19c-win c0314e1e7523d570368a66e2ef6b64dd88825f47
work-data-model/p03b 2123353c1e4de8f8bcb3e2ee76db4d4db6a636f6
BRANCHES

if [ "$mode" = delete ]; then
  git for-each-ref --format='%(refname) %(objectname)' refs/heads >.fgos/runtime/tmp/reviewed-branches-after.txt
  say "$deleted deleted, $gone already gone, $skipped skipped"
  echo "log: $root/$log"
else
  say "$gone gone, $ready ready, $skipped skipped"
fi
[ "$skipped" -eq 0 ]
