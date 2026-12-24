# Closing report: a chosen test run that stages a release builds it first

The fix is on main as `5b8ce5520d` (verified branch tip `9e514c2a8b`). Changed: `scripts/run-tests.mjs`, its owning test
`test/scripts/run-tests.test.mjs`, and the generated mutation census.

## Cause and change

A chosen run built the release binaries only when a selected file named `releaseOutputDir`. `help-routes` and
`release-targets` stage through `buildRustDistribution` and never name it, so they packaged whatever release binary was
left in the build directory. The one existing check now recognises both names.

## Criteria

1. Met. `help-routes`, selected alone in a build directory with no release binary, built the release first (4 min 57 s)
   and passed 8 of 8. The owning test covers both files, alone and with a plain file, and that the build precedes the
   run. `help-routes.test.mjs` is unchanged.
2. Met as "no new red against main", with the deviations below.

## Verification of `9e514c2a8b`

| Check | Result |
|---|---|
| Plan contract, authority, formatting, citations | pass |
| 16 Node test files that mention the runner or the release builder, or check the census | 228 pass, 4 fail |
| `run-tests.test.mjs` as on main (`c150c7d438`) | the same 4 fail with the same errors |
| `fgos-config` snapshot tests | 12 pass |
| Independent review of the code commit | no blocking finding |

The 4 failures: three signal-cleanup cases cannot write `/var/tmp` in the sandbox; "gives the suite a fixture root" gets
an undefined path. They were not run outside the sandbox.

## Deviations

- `fgos coding verify` was not run: a lead has no grant for it (plan `261223-2330-lead-verify-ticket`). Its checks were
  run one by one, and the test files were chosen by search, not by `fgos coding test run`. No evidence file exists.
- `cargo test --workspace`, run by the harness inside the sandbox, was red in every writing unit. Seats traced one
  failure to a stale shared cargo target and nine others looked confinement-related; a later one, `-p fgos --test all`,
  was not reproduced. No cause is proven on main. The branch changes no Rust file.
- Because of that red the case `wf-run-1798047424593-d5a25d3d` never reached `child-verified`, so `workflow gate` was not
  run. The case is still open.
- All three mutating dispatches were used: the change, one fix unit, and the merge of main.

## Review notes

| Note | Disposition |
|---|---|
| `release-packaging.test.mjs` now also triggers a build it does not need | accepted cost; keeps one simple rule |
| A test that only spawns the builder script by path would not be detected | deferred; none exists, limit predates this change |
| Cargo can judge another worktree's build fresh in a shared target | deferred; rows `p-7eksvudkbk` and `p-7uqio5zlge` |
| Row id in the commit subject | rejected; existing practice |
