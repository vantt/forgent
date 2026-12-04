# Phase 3: The plan contract check reads owner questions within the head's reply limit

Capability: `code:implement`. Row: `p-6haw7lnd3t` (its `--acked` half was fixed in `91bd1b2948`; what remains is this).

## Facts

The check now reads `questions list --all --json` (`scripts/plan-contract-check.mjs:286-303`). From a confined head
that reply is about 171 KB and the head's request window refuses it `reply-too-large` (`ANSWER_MAX_BYTES` 60000,
`packages/session-host/rust/src/forwarder.rs:21`), so every ready plan with an acked beyond-the-rule question is refused
in a head (2026-12-04, plan `261204-1134`). `questions list --answered --json` is about 5.6 KB but omits acked
questions; `questions show <id> --json` returns one question with its `state` (`apps/fgos/src/wiring/questions.rs:767`).

## Steps

1. The check reads `--answered` once, then `questions show <id> --json` for each cited question id the answered map
   lacks (only ids a ready plan's Beyond the rule cites, normally none or one). No new host flag and no change to the
   reply limit.
2. Extend the owning test `test/scripts/plan-contract-check.test.mjs`: an acked question absent from `--answered` passes
   through `show`; a `show` that fails is reported, not swallowed.

## Verify

`node --test test/scripts/plan-contract-check.test.mjs` passes; in a confined head, `node scripts/plan-contract-check.mjs
--plan plans/261204-1134-tiers-0-8-late-rows` passes while `q-bazhsottln` is acked (recorded in the report).
