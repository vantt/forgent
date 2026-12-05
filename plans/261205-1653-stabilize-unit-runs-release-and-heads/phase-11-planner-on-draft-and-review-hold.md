# Phase 11: A planner can finish a draft plan; the review stops flooding the queue

Capability: `code:implement`. Rows: `p-ufv3u65p3s`, `p-vxklimatrs`.

## Facts

- p-ufv3u65p3s: `taskOfHead` (`src/session-host/head-plan.mjs`, about :287) binds a planner head only to a
  discussion, so no head can take an existing draft plan to ready; `planOfHead` in the same file already resolves a
  plan. The supervisor holds `session start` (`packages/session-host/contracts/head-permissions.v1.json`), and the
  planner persona writes `plans`. Node, and staying Node: see the plan's "Node to Rust" note.
- p-vxklimatrs: the hourly independent review (`Review` in `packages/supervision/rust/src/watcher.rs`,
  `core/watcher/definitions/review-due.query.json`) starts although no executor in its pool can bind (142 of 150
  gemini failures were quarantined-account lease conflicts and 7 an invalid model id, per the late-rows phase 16
  report), and each failure raises `session-no-result`.

## Files

`src/session-host/head-plan.mjs`, `test/session-host/head-plan.test.mjs`, `core/skills/fgos-supervisor/SKILL.md` and
its rendered copies `.agents/skills/fgos-supervisor/SKILL.md`, `plugins/fgOS/skills/fgos-supervisor/SKILL.md`
(regenerated with `npm run build:skills`), `packages/supervision/rust/src/watcher.rs`,
`packages/supervision/rust/tests/watcher.rs`.

## Steps

1. In `taskOfHead`, a planner name that matches no discussion and matches a `draft` plan binds to that plan; any other
   status or no match keeps today's refusal. Tests in `head-plan.test.mjs`.
2. The supervisor skill names how to start a planner on a draft plan.
3. The watcher asks bind (through the existing decide door) before starting a review; when nothing in the pool can
   bind it starts none and raises one event per cause, not one per hour. Tests in `watcher.rs`. If the start lives in
   `apps/fgos/src/wiring/supervision.rs`, widen through `fgos supervisor widen` after phase 10 lands.

## Verify

`node --test test/session-host/head-plan.test.mjs` and `cargo test -p fgos-supervision --test watcher` pass; the skill
regeneration leaves no diff.

## Rollback

Revert the phase commit.
