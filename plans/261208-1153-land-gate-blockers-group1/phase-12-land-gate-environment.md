# Phase 12: A land gate runs without the session's agent variables

Capability: `code:implement`. Row: `p-uasaspfcmd` (the land half of the environment trap). Acceptance criterion 12
([debt-ok]).

Precondition: plan `261207-1357-branch-land-gates-outside-merge-slot` phase 2 is `done` on main (it writes
`packages/supervision/rust/src/land.rs` and `tests/land.rs`). The lead does not start this phase before then; if
1357 is still not landed when the other wave-2 phases are done, the lead lands the rest and records this phase as
named debt in the closing report instead of waiting.

## Inputs

- `packages/supervision/rust/src/land.rs`: `ShellRunner` (line about 386) runs `sh -c` in the candidate with the caller's
  environment; the land process is started by a supervisor or head, so it carries that session's agent variables.
- `packages/run-supervisor/rust/src/head_request.rs` `recipe_command`: a release check clears the environment and sets
  only what a check needs; `run_verb` removes `FGOS_HEAD_REQUEST_SOCKET`, `FGOS_CONFINED`, `CLAUDE_PROJECT_DIR` for a
  bound caller. The list of names to drop is the same: reuse the constant that holds it if one exists
  (`rg 'FGOS_CONFINED' packages/`), or add one constant in the lowest crate both use; never a second copy.
- `packages/supervision/rust/tests/land.rs`: the existing runner tests.

## Footprint

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`,
`changelog.d/261208-1153-land-gate-blockers-gate-env.md`.

## Steps

1. Prior art: `git log -S'ShellRunner'`; does any gate or the regeneration rely on an inherited agent variable?
   (`rg 'CLAUDE_' scripts/ core/` for gate commands.) None may; if one does, stop and raise coordination-help.
2. `ShellRunner::run` removes the session-scoped variables from the child (`CLAUDE_CONFIG_DIR`, `CLAUDE_PROJECT_DIR`,
   `FGOS_HEAD_REQUEST_SOCKET`, `FGOS_CONFINED`) and keeps everything else (PATH, HOME, CARGO_*, TMPDIR), so a gate
   behaves the same whoever started the land.
3. Changelog fragment.

## Verify

Owning proof: `packages/supervision/rust/tests/land.rs`, a gate command that prints those variables, run by the land with
them set in the caller: it sees none of the four and still sees PATH. `cargo test -p fgos-supervision --test land
runner`.

## Rollback

Revert the commit.
