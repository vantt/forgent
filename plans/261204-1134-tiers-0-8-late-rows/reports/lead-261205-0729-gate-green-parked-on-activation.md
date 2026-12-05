# Lead progress: main green at 7bff86c655 after the release failure; phase 17 parked on activation

Lead `head:lead-forgent-261204-1134-tiers-f3bc3`, 2026-12-05 07:29 (Asia/Saigon). This follows
`lead-261205-0228-progress-parked-on-phase-14.md`.

## Outcome

Phase 14 landed from the host as `c7b8c7dcd2` and is `done`.

The full gate is green at `7bff86c655` (ticket `c-76303-1796428902686`): `npm test` and `cargo test --workspace` both
exit 0. The release run `c-1442438-1796414719628` had failed `checks-failed`, so no release with phase 17's code is
active yet. Phase 17's live-route proof, and phase 12 after it, wait on that activation.

## What the release failure turned up, and what landed

| Failure | Cause | Fix |
|---|---|---|
| `run-tests.test.mjs` real-run cases returned status 1 now and then (`vanishedCases` empty; CPU case) | not reproduced in the sandbox; best-supported cause is that a published addon digest directory was rewritten file by file by a second stage ("digest mismatch") | `ab6a93062e`: a digest directory is staged privately and published by one rename, never written again (phase 9's own criterion). The real-run cases now print the nested runner's log in their messages (`e1796a7e97`, `de5393f034`), so a recurrence names its cause. Reports: `phase-12-fix-c-report.md`, `-e-`, `-f-`. |
| `cargo test` hung in `fgos-holder-lock` (13 `status::tests` in futex waits, twice) | a test thread read the writer-preferring `SPAWN_GATE` twice (`problem_of` built a second `Fixture`) while `holding_child` waited to write | `81139e62bf`, `phase-12-fix-d-report.md`. The supervisor killed orphan pid 2945285. |
| `test/runner/loop.test.mjs:1927` discovery dispatch (routed here by the supervisor, no live owner) | not reproducible in a sandbox (bwrap denied); it passed in gate `c-76303-1796428902686` | none: treated as intermittent; a recurrence goes back to the supervisor with its log |

The door registry row for `scripts/lib/git-addon-stage.mjs` was ratcheted from 7 to 1. Phase 12's footprint was
widened for each fix (criterion 12).

## Waiting on

The supervisor's release run from main at or after `7bff86c655`, then activation. After that the lead runs:

- phase 17 steps 3-5: one real unit per changed route, the metrics rerun, the route-order decision (a
  `runner.modelPolicies` patch goes to the host route, as phase 14 did);
- then phase 12 (rows, changelog fragment, closing report).
