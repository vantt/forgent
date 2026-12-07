# Phase 9: Skill-edit release check and config render guard

Rows: p-33ekaafjer, p-hp7nru5cwz. Discussion §3 row 22. Capability: `code:implement`.

Starts after the speed plan closed (guaranteed by the plan's `blockedBy`).

## Inputs
- `packages/run-supervisor/rust/src/head_request.rs` (the release-check path), its tests.
- Ticket log `.fgos/runtime/head-tickets/lead-forgent-261205-2203-planne-4a1ca/c-298558-*.log` (skill drift failure).
- `.fgos/config.yaml` land block (`regenerate`), `core/config-standard/*.yaml`, `test/config/`,
  `test/fixtures/committed-config.yaml`, `4fee16a74e`.

## Footprint
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`.fgos/config.yaml`, `test/config/**`, `changelog.d/261207-1719-umbrella-config-guard.md`.

## Steps
1. The release check runs the project's `land.regenerate` command on its check checkout before the tests, so a tip
   whose only drift is what land would regenerate is green. Proof in `tests/head_request.rs`.
2. Regenerate `.fgos/config.yaml` from `core/config-standard` so it matches its render. Only `@fgos:doc` lines may
   change; if a key value would change, stop and raise coordination-help (non-goals: no protected key change).
3. A test under `test/config/` fails when the committed `.fgos/config.yaml` differs from its render, so a
   config-standard change landed without its regenerated file is refused by the land gate (`npm test`).
4. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-run-supervisor --test head_request release_check` and `node --test test/config/` green.

## Rollback
`git revert` the phase commit.
