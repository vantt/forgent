# Phase 4: Session type on claude 2.1.337

Row: p-hegep72cd2. Discussion §3 row 20. Capability: `code:implement`.

## Inputs
- `packages/agent-protocol/rust/src/terminal/claude.rs` (`pinned_version: "2.1.334"`, `also_tested: ["2.1.332"]`).
- `packages/session-host/rust/src/pane_io.rs` :102-158 (an unpinned version ends in `refused("unknown")`).
- `packages/session-host/rust/tests/typed_wake.rs` :187 (owning proof, recorded frame
  `packages/agent-protocol/contracts/fixtures/terminal/claude/idle-empty-2.1.334.txt`).
- `claude --version` on this host (2.1.337).

## Footprint
`packages/agent-protocol/rust/src/terminal/claude.rs`, `packages/agent-protocol/contracts/fixtures/terminal/claude/**`,
`packages/session-host/rust/src/pane_io.rs`, `packages/session-host/rust/tests/typed_wake.rs`,
`changelog.d/261207-1719-umbrella-session-type.md`.

## Steps
1. Record a real idle frame from a 2.1.337 head (`fgos session read` of an idle head pane) into
   `idle-empty-2.1.337.txt`; never hand-draw it.
2. Pin 2.1.337; keep 2.1.334 in `also_tested`.
3. An untested version answers a named refusal (e.g. `untested-cli-version` with the seen and pinned versions), not
   `unknown`, in `pane_io.rs`.
4. Extend the existing `typed_wake.rs` proof to 2.1.337 and the named refusal (rename the test to describe both).
5. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-session-host --test typed_wake` and `cargo test -p fgos-agent-protocol` green.

## Rollback
`git revert` the phase commit.
