# Phase 9: integrate, configure, document

Capability: `code:implement`. Implements D4, D10, D15. Criteria 9 (follow-up), 10, 12.

## Inputs

- The plan branch with every phase merged. `fgos config check` of the active release.

## Files

As in the phase table.

## Steps

1. `sample_projects_`: three fixture projects run through the built binary, unit to release: Rust with its own moments,
   Node with other limits, and the declared adapter alone. Two verifies at once stay under the ceiling.
2. This project's config, only what the active release accepts: moments `after-unit`, `after-phase`, `before-land` and
   `before-release` beside `land`; checks `tests-own`, `tests-affected`, `tests-all`; the nextest keys if phase 8 decided
   so. Prove it with the active `fgos config check` and `fgos coding verify` on this branch.
3. Write the follow-up change as `reports/config-after-activation.yaml`: `unitVerify` becomes
   `fgos coding verify --moment after-unit --dirty`, `release.checks` becomes one `before-release` verify, `land` and
   `tests` go. Test the result in a fixture with the new binary, with a red release check that must fail.
4. Doctrine: `domains/coding/AGENTS.md`, the verification units, the delivery skill and `verify-setup.md` name the moments
   and who fixes a red. The rule for when to call verify stays there, not in code.
5. Specs, each through the documentation write door (rule `doc-writer-door`): component-authority rules 17 to 19 and their
   history, run-supervisor on D-ADR0104 (amended by decision D15 of ds-manamp7ukt), packaging-distribution on the new keys
   and tools, the how-to page, the reading map.
6. Changelog fragment. Regenerate derived files with `verify.regenerate.run`.
7. Run the pre-land verify and land the plan branch.
8. Close: open the follow-up row for steps after activation (config change, tool check, the report of criterion 9), due
   24 hours after activation, waiting on the supervisor; and the row for the Node tests that start `fgos` (A5).

## Verification

`cargo test -p fgos-coding --test all sample_projects_`, `fgos config check`, then the pre-land verify of the plan. Pass:
verify answers `passed`.

## Rollback

Revert the land commit. The follow-up change has its own revert, done before an older release is activated.
