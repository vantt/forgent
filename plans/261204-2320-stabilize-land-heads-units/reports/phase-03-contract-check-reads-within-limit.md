# Phase 3 report: contract check reads owner questions within the head's reply limit

## Change

`scripts/plan-contract-check.mjs`: `QUESTIONS.read()` now runs `fgos questions list --answered --json` (about 5.6 KB, under the head's 60000-byte reply cap) instead of `--all` (about 171 KB). A cited question id the answered map lacks is read with `QUESTIONS.show(id)`, which runs `fgos questions show <id> --json` and takes the `state` (`shownStateOf`). `QUESTIONS.stateOf(id)` is the single door the Beyond-the-rule check uses. Both reads are cached per process, failures included. A failed `show` is reported as `cannot read the question store: cannot read owner question <id> ...` and is never read as unanswered or answered. No host flag and no reply-limit change.

`test/scripts/plan-contract-check.test.mjs` (the owning test, extended):
- An acked question absent from `--answered` passes through `show`.
- An open one is refused.
- A failing `show` is reported with its cause.
- `show` is not called when the answered map already has the id.
- `shownStateOf` accepts the bare and enveloped shapes and rejects a stateless one.
- The real `show` failure names the question and is cached.
- The existing failed-read test now names the `--answered` command.

## Verify

- `node --test test/scripts/plan-contract-check.test.mjs`: 53 pass, 0 fail.
- `node scripts/plan-contract-check.mjs --plan plans/261204-1134-tiers-0-8-late-rows`, run from this producer session: `ok 261204-1134-tiers-0-8-late-rows` (only footprint-overlap WARN lines). Caveat: that plan is already `done`, so the check does not consult the question store for it. This run proves the command runs and exits ok, not the `show` path against `q-bazhsottln`. The `show` path is proven by the unit tests; a live run against a ready plan with an acked question was not done here.
