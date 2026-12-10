# Phase 1: activation and ancestry record

Recorded 2026-12-08 from the owner's machine (no head session involved).

| item | value |
|---|---|
| activationId | act_000001a253d18ad5 |
| artifactDigest | sha256:ea6b6ada258610c14079e8495424fb3fc74f27046c4d9a61553376cb6303b169 |
| releaseVersion | v0.2.0-rc.15 (`pinSnapshot.projectRuntime.releaseVersion`) |
| activatedAt | 2026-12-08T04:02:51.221Z by fgctl 0.2.0 |
| rc tip (tag `v0.2.0-rc.15` peeled) | aa2ddaddc049f32fee412220488603c7eae62f66, "land release/v0.2.0-rc.15" |
| ancestry | `git merge-base --is-ancestor 180703e57d aa2ddaddc0` exits 0 |
| later tags also containing it | v0.2.0-rc.16, v0.2.0-rc.17 (not activated here) |

Result: the wait condition in plan.md is already met. The installed release is rc.15, not the "next rc" the plan
expected, and it contains `180703e57d`. Phases 2 and 3 are unblocked in principle.

Heads: `fgos session list` shows 12 sessions, all `retired`; no live supervisor or secretary head exists, so the
heads of phases 2 and 3 must be started by the supervisor (`fgos session start`) on this release.
