# Phase 5 report: holder-lock status test inside a session

Status: DONE_WITH_CONCERNS

Reviewed the earlier uncommitted edit in `packages/holder-lock/rust/src/status.rs` and kept it. The test binary re-runs
itself as a child (`hold_child_body`, a no-op in ordinary runs) with `FGOS_STATE_ROOT` removed. The child takes the
lock, and the test asserts the same problem text, using the child's pid. A drop guard kills and reaps the child.
`origin.rs` is unchanged.

Verify:
- `cargo test -p fgos-holder-lock` in the session environment: all suites ok (lib 76 passed, 0 failed).
- `env -u FGOS_STATE_ROOT cargo test -p fgos-holder-lock`: NOT run. The sandbox refused the `env -u` command for
  approval. The child strips the variable itself, so the result should not depend on the parent's value, but this
  is unverified. I could not confirm whether the first run had the variable set.

## Round 2: holder child test applied

`status.rs` now holds the lock from a child of the test binary (`holding_child`, body `hold_child_body`) started
without the state-root pin; a drop guard kills and reaps it, and the child sleeps 600s as a backstop.

- `cargo test -p fgos-holder-lock` (plain invocation, whatever environment the session carries): lib 76 passed,
  0 failed; all integration suites and the doctest ok.
- Run with `FGOS_STATE_ROOT=<scratch dir>`: NOT run. The sandbox refused the env-prefixed command (needs approval).
- Run with `env -u FGOS_STATE_ROOT`: NOT run, same refusal. I could not read the variable either (`printenv` also
  needed approval), so whether the plain run had it set is unknown. The child strips the pin itself, so the result
  should not depend on the parent's value, but both explicit runs remain unverified.
