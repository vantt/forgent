---
contract: plan-v1
title: "Trunk red: an affected-only node run that selects help-routes tests packages a stale release binary"
lane: fast
status: ready
blockedBy: []
base: 7c0883a5e0a6eedb3e151ea81e3d8469299cafb3
host: fg-server2-jdp2bv
source:
  - p-cdrhrfqyco
footprint:
  - plans/261224-0033-fast-p-cdrhrfqyco/**
  - scripts/run-tests.mjs
  - test/scripts/run-tests.test.mjs
  - packages/git/contracts/mutation-census.v1.json
created: 2026-12-24
---

# Trunk red: an affected-only node run that selects help-routes tests packages a stale release binary

## Outcome

On 2026-12-23 the closing gate of plan 261223-1159 (ticket c-23339-1798005960278, fg-server) reported 3 cases of test/rust-host/help-routes.test.mjs as introduced by the plan. The lead found that the release binary in the shared cargo target was older than commit 4af4d92e1a and lacked its workType help text, and that the same branch with a fresh release build passes all 8 help cases. A chosen run in scripts/run-tests.mjs builds the release artifacts only when a selected file reads releaseOutputDir; help-routes.test.mjs stages through buildRustDistribution and never names releaseOutputDir, so no build happens and the gate blames a plan that did nothing.

## Acceptance criteria

1. [core] A chosen node run that selects test/rust-host/help-routes.test.mjs, alone or with others, builds the release artifacts from the checkout under test before the file runs, and so does any other file that stages through buildRustDistribution. The proof that owns the chosen-run build decision covers this case. No assertion of help-routes is dropped.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-cdrhrfqyco` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-cdrhrfqyco | `packaging-distribution` | fast lane: modifies existing code in area `packaging-distribution` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-cdrhrfqyco](phase-01-fast-lane.md) | - | `plans/261224-0033-fast-p-cdrhrfqyco/**`, `scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`, `packages/git/contracts/mutation-census.v1.json` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
