---
id: ds-qn5k3hu3ij
title: "Discovery: A staged addon directory still in use can be pruned by its 6-hour mtime age"
status: settled
source:
  - p-r3iu3nbsot
created: 2026-12-24
case: wf-run-1798104363636-5d26782d
---

# Discovery: A staged addon directory still in use can be pruned by its 6-hour mtime age

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> pruneUnusedAddonDirectories deletes every other addon directory whose mtime is over 6 hours old, with no check of use, and the reuse paths never refresh that mtime. Refreshing the mtime on reuse alone would not meet 'never pruned' for a suite longer than 6 hours, so the pruner needs evidence of use.

## 4. Quyết định đã chốt

**D1**

> Scope is the stage door's pruning; the done condition 'a directory in use by a running suite is never pruned' stands as written.

**D2**

> How use is detected (a process scan with the existing processesInside/scan primitive, or a recorded process identity judged by the native door) is a planning choice, not an owner decision. Reuse one of those existing primitives rather than add a new liveness check.

**D3**

> A process scan on FGOS_ACTIVE_MANIFEST_PATH and FGOS_HOST_BIN alone may miss the test runner itself, which loads the addon while keeping these variables in a child env object; planning must cover a suite between child processes.

## Hand-off

**Outcome (the item as written)**

> A staged addon directory still in use can be pruned by its 6-hour mtime age
> 
> 
> # Why
> 
> The git addon stage door deletes an old published addon directory once its mtime is over 6 hours old, and reusing a directory does not refresh that mtime. A long suite could lose its addon if another stage for different sources runs in the same checkout. Not observed yet; found while fixing p-v3lldourz3.
> 
> # Done when
> 
> A directory in use by a running suite is never pruned, shown by a test that stages different sources while an older directory is in use.
> 
> # Notes
> 
> Follow-up of plan:261218-1525-land-gate-failure-causes phase 3 (p-v3lldourz3), scripts/lib/git-addon-stage.mjs.

**Verify command**

> node --test test/distribution/native-addon.test.mjs

**Evidence**

> scripts/lib/git-addon-stage.mjs:87 - GIT_ADDON_KEEP_MS is 6 hours
> scripts/lib/git-addon-stage.mjs:88-97 - pruning removes any other directory on mtime age alone
> scripts/lib/git-addon-stage.mjs:105-113 - reuseGitAddon only reads and sets env, never touches the directory
> scripts/lib/git-addon-stage.mjs:198-205 and :246 - both the reuse and the publish branch of publishGitAddon prune
> scripts/run-tests.mjs:374-379 - the runner points its children at the staged directory through a child env object
> scripts/run-rust-dev-host.mjs:54-58 - releaseRunDir already keeps a directory while a process runs from it
> scripts/lib/native-door.mjs:233-242 - processesInside matches a process by executable, cwd or a named env variable
> test/distribution/native-addon.test.mjs:308-330 - owning test of addon rekey and pruning; it covers only the unused case

Source: p-r3iu3nbsot

discussion: settled
