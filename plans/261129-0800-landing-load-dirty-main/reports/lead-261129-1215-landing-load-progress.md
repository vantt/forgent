# Lead progress: landing-load-dirty-main

Lead: head:lead-forgent-261129-0800-landin-73b87. Wave 1 = phases 1, 4, 5, 6.

## Landed

| phase | land commit | review |
|---|---|---|
| 5 | `c147187bae` | reviewed; 3 findings fixed and rechecked (absent pin no longer created, end-to-end byte-identical test that fails on base, spec sentence). `file://` treated as URL: rejected (D5 says "not a URL"). |
| 1 | `eb83d2cb7d` | reviewed; fixed and rechecked: delivered land publishes even when the push-record close fails (both lands, tests), descends/unknown-object tests, recover named, spec says publish-after-push stays unsettled by choice, `pushRecordWarning` in land JSON. Deferred: process-wide PATH shim in tests (git driver caches `git` in a OnceLock in `packages/git/rust/src/driver.rs`, outside footprint; shim set under Once before any driver). |

## In flight

- Phase 4: implemented, reviewed and rechecked on `landing-load-dirty-main/p04-r2` (F11 test failed on base with `checkout-recovery-required`, passes after). Land refused `land-conflict-aborted` on `docs/platform/git/spec.md` (main moved). `fgos run --sync` cannot catch it up (see Findings), so the diff is carried into `p04-r3` on current main.
- Phase 6: reworked to per-run directories removed at run end, no lock (the full-suite queue lock failed in CI and linked worktrees and would block `npm test` ~1h). One follow-up (tests off the real repository; drop the old warm-checkout default) has failed twice on worker SIGTERM with empty output.

## Findings for the supervisor / later items

- Provider: gemini quota exhausted (429, resets in ~101h); deepseek fallback stops on `output-limit` for these phases. Units ran on claude by soft preference.
- Runner: files dirty before launch are excluded from attribution, so a unit cannot commit edits a stopped run left; carried by patch into a fresh worktree.
- Request door: serves one request per role at a time (`busy`); `fgos request result` without an id fails `verb-failed` ("the route ended with exit 0") once the list is long.
- `fgos run --sync main` through the request route: with a prompt the unit records `syncBase: null` (sync dropped); without a prompt it refuses `bad-args: run takes one prompt`.
- Lead shell is read-only outside the plan directory, so `fgos run` prompts that reference files must be inline.
- Release recipe `apply` is bare `fgctl upgrade` (`.fgos/config.yaml` release.apply): it writes a tagged pin, so a release can still move `.fgos/distribution.json` to a new tag; phase 5 stops only the local-build path (today's dirty pin is digest-only, `releaseVersion: null`, so it came from a local source). Doctor fix text in `packages/distribution/rust/src/release_rows.rs:734` still says "commit the moved pin"; outside footprint.
- Old worktree `forgent-worktrees/261129-0800-landing-load-dirty-main-p04` holds uncommitted superseded edits; hand to supervisor at close.
