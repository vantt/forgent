# Phase 4: Refresh-ahead leaves an API-key login alone

Capability: `code:implement`. Acceptance criteria 4 and 5 of `plan.md`.

## Inputs

- `plan.md` of this plan (Outcome item 4, criterion 5 and its debt branch).
- `packages/execution/engine/src/credentials/layout.rs` `PiAuthJson` (needs an `oauth` entry with a numeric
  `expires`, else `unexpected-shape`); the codex and claude layouts beside it.
- `packages/execution/engine/src/credentials/renew.rs` `refresh_ahead` (a failed `layout.read` gives
  `("skipped", code)`).
- `packages/execution/engine/src/assignment_runner/lease.rs` (prints the refresh-ahead line; `fresh` and
  `skipped unsupported-layout` stay quiet).
- `src/runner/dispatch/provider-credential-renewal.mjs` and its test (the Node twin with the same pi rule).
- `packages/execution/engine/src/transport/provider_adapter.rs` (pi launch flags `--provider --model --tools
  --approve --mode`, effort as `--thinking`).
- Backlog rows p-n7k252st2o, p-h4iivn52op (second defect).

## Files it may write

- `packages/execution/engine/src/credentials/layout.rs`
- `packages/execution/engine/src/credentials/renew.rs`
- `packages/execution/engine/src/assignment_runner/lease.rs`
- `packages/execution/engine/tests/credentials.rs`
- `packages/execution/engine/src/transport/provider_adapter.rs`
- `packages/execution/engine/tests/transport.rs`
- `src/runner/dispatch/provider-credential-renewal.mjs`
- `test/runner/provider-credential-renewal.test.mjs`

## Steps

1. Write the failing test first in `tests/credentials.rs`: a pi `auth.json` with API-key entries only (a fake
   value) answers `skipped` / `unsupported-layout`; one with an `oauth` entry and no numeric `expires` still answers
   `unexpected-shape`.
2. In `layout.rs`, read a pi `auth.json` with no `oauth` entry as `unsupported-layout`. `lease.rs` already keeps
   that answer quiet; change it only if the test shows a line.
3. Node twin: `rg -n "provider-credential-renewal" src bin` and follow the import chain. If a live entry still
   reaches it, apply the same rule and extend its test; if not, leave it and say so in the commit summary (the
   integration phase names it in the closing report).
4. `max_tokens`: read pi's own help or docs for a launch flag that caps the output token request. If one exists,
   pass the seat's output budget through `provider_adapter.rs` with a test in `tests/transport.rs`. If none
   exists, change nothing and say so in the commit summary; the integration phase records criterion 5 as named
   debt.

## Verify

`cargo test -p fgos-execution-engine --test credentials` passes (and `--test transport` if step 4 changed it);
`node --test test/runner/provider-credential-renewal.test.mjs` passes if step 3 changed the twin.

## Rollback

`git revert <sha>` of this phase's squash commit.
