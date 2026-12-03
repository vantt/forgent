# Phase 3: CI fetches pkm-core before cargo on every OS

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-3tokhhkr3t`, `p-23svpbx35t`.

## Inputs

- `plan.md` Outcome 3, criteria 3 and 4; both rows (Done when).
- `.github/actions/pkm-build-env/action.yml`: sets `CARGO_NET_GIT_FETCH_WITH_CLI` and the token rewrite on every OS.
- `.github/workflows/process-containment.yml:50-60`: Windows clippy runs before the step, and the step has `if:
  runner.os == 'Linux'`. Run `47074945260`: all three legs fail cloning pkm-core ("could not read Username").
- `.github/workflows/holder-lock-cross-platform.yml`: no step. Run `47088634853`: macOS fails cloning pkm-core.
- The working pattern: `.github/workflows/release-assets-check.yml:68,141,167,211`.

## Files it may write

`.github/workflows/process-containment.yml`, `.github/workflows/holder-lock-cross-platform.yml`, and its report.

## Steps

1. In each job that runs cargo, place `uses: ./.github/actions/pkm-build-env` with `pkm-read-token: ${{
   secrets.PKM_READ_TOKEN }}` and no `if:` before the first cargo step (after checkout and toolchain).
2. In the report, list each job's steps in order and show that the pkm step precedes every cargo step (criterion 3).
3. The lead reads the first run of each workflow on main after land (`gh run list --workflow <file>`) for criterion 4.

## Verify

The step-order listing in the report; `node --test test/architecture.test.mjs` (unchanged). Pass condition:
criterion 3; criterion 4 at close.

## Rollback

Revert the phase's merge commit.
