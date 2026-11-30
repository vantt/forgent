# Phase 12: live proofs (not run yet, 2026-11-30 03:15 UTC)

Phase 7's dependency for phase 12 is met: the global gemini invocation list is unset, so the global inherits the standard.

No quota was spent. Two reasons the lead seat did not run steps 1-4:

- The lead seat's `~/.fgos/private` is an empty mount, so the accounts file is hidden from it. `fgos dispatch explain --for classify` from this seat shows `gemini-lite` as `pool-unusable` ("has no account"). That is the confinement's view and says nothing about mucdong. For the same reason a probe from this seat would have no credentials, and `fgos can-i dispatch probe-account …` answers `ask`. Steps 1-3 need an unconfined shell (owner or supervisor):
  - `fgos dispatch explain --for classify` (expect `gemini` then `@gemini-lite` in candidates)
  - `fgos dispatch probe-account --provider gemini --account mucdong --leg harness`
  - only if quarantined: `fgos dispatch probe-account --provider gemini --account mucdong --leg direct --record`
- At 02:28 UTC both gemini attempts of lead run `unit-run-1796005693663-943b291c` (`producer/1`, `producer/1-fb1`, agy over herdr, bwrap) ended with "The account's quota or credits are used up". A writer run (step 4) before the quota resets would spend one of the 3 approved runs on a known quota failure rather than test `--new-project`.

The lead runs step 4 itself (it goes through the run door) once a probe shows quota back.
