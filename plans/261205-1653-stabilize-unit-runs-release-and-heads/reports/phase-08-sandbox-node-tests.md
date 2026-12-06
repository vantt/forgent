# Phase 8 report: a confined seat and the Node tests

Status: cause proven; no cage change. Owner answered `q-447cqc3vz5` on 2026-12-06: A, leave the cage as is. p-dkkodseo63 closes with this report; p-or42hivv6m merges into it (phase 12).

## Refusal, reproduced

A confined `fgos run` round (unit `c-4668-1796507072554`, 2026-12-06, worktree
`261205-1653-stabilize-unit-runs-release-and-heads-p08`) ran `node --test test/session-host/head-plan.test.mjs`.
Three tests failed with:

```text
git-addon-unavailable (code git-addon-not-shipped):
addon not shipped on this channel: onboard this project with `fgctl init`
  at src/native/door.mjs:14 (loadNativeAddon)
  <- src/git/native.mjs:11 <- createGitInspect (src/git/inspect.mjs:14)
  <- trunkReader / branchTipDiscussionDirs (src/session-host/head-plan.mjs:79, :205)
```

In the same round `ls -la .fgos` answered `ls: cannot access '.fgos': No such file or directory`. The lead's own
session (also confined, in a linked worktree) got the same refusal on the same file (8 failing tests).

## Cause

`loadNativeAddon` loads only the addon of the activated release whose payload is the running `src`. A linked
worktree has no `.fgos/installation/activation.json`, and even with `FGOS_HOST_BIN` set, a release staged from main
never names the worktree's `src` as its payload. This is the rule stated in AGENTS.md (legacy-node CLI boundary):
from a checkout those doors refuse by name, and working-tree code runs through `npm run fgos:dev`. It is the third
candidate of the first round's source reading (payload identity), not a cage bind or a dropped variable, so no change
in `bwrap.rs` fixes it.

Making it work would mean the dev-host path inside the cage: an on-disk cargo target, the host binary and
`FGOS_HOST_BIN` bound in. That is a new sandbox read and write (`runner.confinement`, a protected key). The same day,
cargo builds on the cage's in-memory `/tmp` used 14 GB and got release run `c-2731034` killed by the OOM killer.

## Decision

No change to `bwrap.rs` or `confinement_driver.rs`. Node and cargo tests keep running outside the cage, at the land
gate and in `fgos release check`. The owner question `q-447cqc3vz5` offers A (leave the cage, recommended, default)
or B (dev-host in the cage). On A, p-dkkodseo63 closes with this report and p-or42hivv6m merges into it.
