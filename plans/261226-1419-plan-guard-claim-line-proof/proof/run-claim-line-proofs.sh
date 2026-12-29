#!/usr/bin/env bash
# Runs the three proofs of the claim-line rule on one source tree and ends with `RESULT: proven` or
# `RESULT: not proven (<reasons>)`. Run it from the checkout to test, in a session that is not under the fgOS gate: there
# the CLI proof skips itself and still reports `ok`, which this script counts as not proven. It writes only to stdout and
# to the cargo target directory.
set -u
sources=(apps packages domains core Cargo.toml Cargo.lock)
log=$(mktemp "${TMPDIR:-/tmp}/claim-line-proofs.XXXXXX") || exit 2
trap 'rm -f "$log"' EXIT
ORT_LIB_LOCATION=$(node -e 'import("./scripts/ort-static.mjs").then((m) => console.log(m.archiveDirectory()))')
export ORT_LIB_LOCATION
why=()
echo "commit: $(git rev-parse HEAD)"
git merge-base --is-ancestor HEAD origin/main || why+=("the commit is not on origin/main")
git diff --quiet HEAD -- "${sources[@]}" || why+=("the source tree has uncommitted changes")
{
  cargo test -p fgos-supervision --test all a_branch_that_writes_a_plan_claim_line
  cargo test -p fgos --bin fgos --test supervision_verbs -- --nocapture \
    a_branch_land_that_writes_a_plan_claim_line the_plan_file_port_judges_the_plan_files
} >"$log" 2>&1
grep -E '^test |^test result|skip:|^error|undefined symbol' "$log" | cut -c1-300
if grep -q 'skip:' "$log"; then why+=("a proof skipped itself"); fi
for name in \
  a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass \
  the_plan_file_port_judges_the_plan_files_a_land_would_change_against_the_trunk_tip \
  a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves; do
  grep -q "^test .*$name" "$log" || why+=("$name did not run")
done
[ "$(grep -c '^test result: ok. 1 passed; 0 failed' "$log")" = 3 ] || why+=("not three passing results")
if [ "${#why[@]}" -eq 0 ]; then echo "RESULT: proven"; exit 0; fi
printf 'RESULT: not proven (%s)\n' "$(IFS=';'; echo "${why[*]}")"
exit 1
