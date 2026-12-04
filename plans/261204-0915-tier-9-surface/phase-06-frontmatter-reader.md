# Phase 6: One frontmatter reader for skill stamps

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Row: `p-33ldeduuhm`.

## Inputs

- `plan.md` Outcome 6, criterion 7.
- `packages/distribution/rust/src/skill_stamp.rs` near 69 (`cut_frontmatter_body`); `apps/fgos/src/wiring/uninstall.rs`
  near 220 (`frontmatter_source`).
- `packages/component-authority/model/doors/read-a-yaml-frontmatter-block.yaml` (the door and its callers).

## Files it may write

`packages/distribution/rust/src/skill_stamp.rs`, `apps/fgos/src/wiring/uninstall.rs`,
`packages/component-authority/model/doors/read-a-yaml-frontmatter-block.yaml`, its report.

## Steps

1. Replace both hand-written readers with the frontmatter door; delete them.
2. List both callers in the door row so a third private reader fails the door check.
3. Keep the `skill-stamp.v1.json` vectors green unchanged.

## Verify

`cargo test -p fgos-distribution skill_stamp`, `cargo test -p fgos uninstall`, `node --test
test/architecture.test.mjs`. Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
