# Phase 10: The host keeps one door for confined calls and for moving main

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-8 phases 6, 7 and 10 (`261204-0825`) have landed; tier-8 phases 1 and 7 write `apps/fgos/src/wiring/supervision.rs` and `apps/fgos/tests/supervision_verbs.rs`, phase 6 writes `core/skills/fgos-supervisor/SKILL.md` and phase 10 writes `docs/platform/supervision/spec.md`.

Capability: `code:implement`. Wave 3, after phases 7 and 14 (all three write `command-registry.mjs` and the generated manifest).
The lead lifts it, with a land that sets the row to `ready`, once tier-8 phases 6, 7 and 10 have landed. Rows: `p-fllz2aajji`
(handed up by tier 3), `p-qyngb673pm` (handed up by tier 2; owner decision 2026-11-23 opened it).

## Inputs

- `plan.md` Outcome 10, criterion 11.
- `apps/fgos/src/wiring/questions.rs` near 837-960 (`HEAD_SOCKET_ENV`, `through_socket`, the `run` branch that uses
  them); the host's confined arm in `apps/fgos/src/wiring/supervision.rs` near 4056-4130 (`request_head` for verbs in
  `head-request.v1.json`); `apps/fgos/src/main.rs` near 381.
- `packages/supervision/rust/src/land.rs` near 476-490 (`catch_up`: under the target's merge slot, fetch and
  fast-forward the main checkout; nothing committed or pushed); its existing composition in
  `apps/fgos/src/wiring/session_write_publish.rs` near 440-470; the land verb's wiring in `supervision.rs` and
  `apps/fgos/src/routing.rs`; the flag's source in `src/cli/command-registry.mjs`.
- `core/skills/fgos-supervisor/SKILL.md` (where a session moves main by hand); `docs/platform/supervision/spec.md` (the
  land door section).
- Tests: `apps/fgos/tests/questions_head.rs`, `apps/fgos/tests/supervision_verbs.rs`.

## Files it may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/questions.rs`, `apps/fgos/src/main.rs`,
`apps/fgos/tests/questions_head.rs`, `apps/fgos/tests/supervision_verbs.rs`, `src/cli/command-registry.mjs`,
`packages/host-runtime/contracts/command-manifest.json` (regenerated), `core/skills/fgos-supervisor/SKILL.md`,
`docs/platform/supervision/spec.md`, its report. The skill's render surfaces are rebuilt by `npm run build:skills` at land.

## Steps

1. Route a confined `questions` write through the host's one confined arm; delete the second routing in
   `questions.rs` and move its callers. `questions_head.rs` passes unchanged in what it asserts.
2. Add `--catch-up` to `fgos land`: it runs `land::catch_up` for the checked-out branch, the way
   `session_write_publish.rs` composes it, and answers `land-target-ahead` or the land's own refusals by name. Reuse
   that composition; do not copy it.
3. Test: a `land --catch-up` running while a paths land is in flight; neither fails with a ref-write error (one waits on
   the merge slot or refuses by name).
4. The supervisor skill names `fgos land --catch-up` for fast-forwarding the main checkout, in place of a raw
   `git merge --ff-only`; the supervision spec names `land --catch-up` and the one confined arm.

## Verify

`cargo test -p fgos --test questions_head --test supervision_verbs`; `rg -n 'HEAD_SOCKET_ENV|fn through_socket'
apps/fgos/src/wiring/questions.rs` finds nothing; the manifest drift check in `npm test`. Pass condition: criterion 11.

## Rollback

Revert the phase's merge commit.
