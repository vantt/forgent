# Phase 8: CI runs macOS and Windows as a stage after Linux that blocks nothing

Parked: writes .github/workflows/ci.yml, which plan 261204-1306 phase 2 writes; that plan has not started and waits on 261204-1134 closing; lifts: plans/261204-1306-agent-shell-pinned-bash

Capability: `code:implement`. Row: `p-jiiyn2oteu` (stays open: promoting a leg to required is an owner pick when a leg
is green).

**Hold:** writes `.github/workflows/ci.yml`, which plan `261204-1306` phase 2 writes. Lift once that phase has landed.

## Facts

Every job in `ci.yml` runs on Linux; macOS and Windows run only in path-filtered or manual workflows
(`holder-lock-cross-platform.yml`, `process-containment.yml`, `platform-probe.yml`). The Rust cache is
`Swatinem/rust-cache` (pinned) in every job. The land door reads no GitHub check status; which checks branch protection
requires is not in the repository.

## Steps

1. Read branch protection for main (`gh api repos/{owner}/{repo}/branches/main/protection`) and record which checks are
   required, so the new jobs stay out of that list.
2. Add one macOS job and one Windows job to `ci.yml`, each `needs` the Linux suite jobs, `continue-on-error: true`, with
   the same pinned Rust cache; run the Rust workspace tests and the Node suite as far as each OS gets.
3. After the first run, list each leg's failures; the lead asks the secretary for one backlog row per distinct failure
   (no head writes the backlog).

## Verify

`actionlint` (or the repository's workflow check) passes; the first CI run on the phase branch shows both legs starting
after Linux and the workflow result unaffected by their outcome (run URL in the report).
