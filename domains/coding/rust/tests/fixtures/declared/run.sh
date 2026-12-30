#!/bin/sh
# usage: run.sh <report> <parallel> [test...]
# Writes a JUnit report of the named tests, or of all of them; exits 1 when one of them fails.
report=$1
parallel=$2
shift 2
printf '%s\n' "parallel=$parallel tests=$*" >>runner.log
if [ "$#" -eq 0 ]; then
  set -- adds_numbers rejects_empty_input needs_network
fi
status=0
{
  printf '<testsuites><testsuite name="shell">\n'
  for test in "$@"; do
    case $test in
      rejects_empty_input)
        printf '<testcase classname="input" name="%s"><failure>empty input was accepted</failure></testcase>\n' "$test"
        status=1
        ;;
      needs_network)
        printf '<testcase classname="net" name="%s"><skipped/></testcase>\n' "$test"
        ;;
      *)
        printf '<testcase classname="math" name="%s"/>\n' "$test"
        ;;
    esac
  done
  printf '</testsuite></testsuites>\n'
} >"$report"
exit "$status"
