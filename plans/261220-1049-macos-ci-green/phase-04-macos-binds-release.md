# Phase 4: Make macOS bind the release and close

Capability: `code:implement`. Wave 3.

## Inputs

- `plan.md` criteria 2 and 3; the phase 2 and 3 reports listing the green crates.
- `.github/workflows/ci.yml` `cross-os-macos`; `.github/workflows/release.yml` lines around `is_macos`.

## Files it may write

`.github/workflows/ci.yml`, `.github/workflows/release.yml`, `docs/platform/packaging-distribution/spec.md`, `changelog.d/261220-1049-macos-ci-green.md`, `plans/261220-1049-macos-ci-green/reports/**`.

## Steps

1. Remove every crate that phases 2 and 3 proved green from the macOS exclusion list; keep any other with its cause and row in the comment.
2. Turn the macOS legs from advisory (`continue-on-error`) into required legs, and make the `release.yml` gate count a red macOS job like a red Linux job. Keep Windows advisory.
3. Update the packaging-distribution spec text that says macOS is advisory.
4. Push; read the macOS job and the `Release` gate on that commit. If macOS is red for a cause outside this plan, do not bind it: leave it advisory and record the cause in the closing report.
5. Write the closing report (what is green, what is not, rows).

## Validation

Latest main CI run: macOS `cargo test` and `npm test` green; the `Release` gate logic rejects a red macOS job.

## Risk and rollback

Binding macOS blocks releases when macOS flakes. Rollback is reverting the `continue-on-error` and gate edits in one commit.
