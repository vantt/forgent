---
id: ds-qy32wvpy33
title: "Discovery: The mutation census makes every two Rust branches conflict, so each land forces the other to regenerate and repeat an hour-long gate"
status: settled
source:
  - p-mvzxcjqlj2
created: 2026-12-24
case: wf-run-1798077856475-1a5c5fa9
---

# Discovery: The mutation census makes every two Rust branches conflict, so each land forces the other to regenerate and repeat an hour-long gate

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> p-mvzxcjqlj2 is clear enough to plan: stop tracking the mutation census and scan the checkout when it is checked, which removes both the conflict and the stale copy.

## 4. Quyết định đã chốt

**D1**

> Compute the census at check time and delete the tracked mutation-census.v1.json. Dropping only the digests is not enough, because the tracked classes still carry line numbers that can go stale.

**D2**

> The repository test scans the live checkout and requires zero sites; the scan stays in the pre-land chain without --write-census so a new Git spawn still fails before land.

**D3**

> Retire what only serves the tracked copy: the pre-commit drift check and its test, the digest and drift functions, the census entry in verify.regenerate and the contract declaration. This supersedes the 2026-10-24 owner-recorded hook rule in the Git spec, whose purpose (no stale census) then has no subject; record that in the spec.

**D4**

> The plan must make sure the live-scan test is selected by the affected-test run for Rust, script and skill changes (not checked in discovery).

## Hand-off

**Outcome (the item as written)**

> The mutation census makes every two Rust branches conflict, so each land forces the other to regenerate and repeat an hour-long gate
> 
> 
> # Why
> 
> packages/git/contracts/mutation-census.v1.json stores one payloadDigest and a sha256 per Rust file. Land no longer regenerates it, so a branch must carry its own copy, and any other Rust land changes the same digest line. On 2026-12-16 plan 261216-1503 had to take main in and regenerate three times although main never touched its other 12 files, and the pre-land doctrine then requires the closing gate again (51 and 60 minutes per run). Branches that land without regenerating leave the census on main stale: at 04d9fba391 the regeneration also corrected 12 hashes of files the plan never touched.
> 
> # Done when
> 
> Two branches that change different Rust files can land one after the other without a census conflict and without repeating the full gate only because of the census, and a land cannot leave the census on main stale.
> 
> # Notes
> 
> Evidence: release checks c-24658-1797416793845 and c-27993-1797419150434. Possible directions, not decided: drop per-file hashes and the global digest from the tracked file, or compute the census at check time.

**Verify command**

> ! git ls-files --error-unmatch packages/git/contracts/mutation-census.v1.json 2>/dev/null && node --test test/setup/git-mutation-census.test.mjs test/git/one-door.test.mjs test/scripts/git-one-door-declarations.test.mjs

**Evidence**

> scripts/git-one-door-scan.mjs:2745 - census() stores a payloadDigest over all file digests, so any scanned change rewrites the same line
> scripts/git-one-door-scan.mjs:2789 - verifyCensus compares only src|bin|scripts|core digests against disk, so it checks no Rust digest
> test/setup/git-mutation-census.test.mjs:10 - the repository test reads the tracked file instead of scanning
> .githooks/pre-commit:464 - the drift refusal applies only to direct trunk commits; branch commits pass
> .fgos/config.yaml:336 - verify.regenerate runs git-one-door-scan.mjs --write-census
> domains/coding/AGENTS.md:44 - any rebase or merge of the target after verify repeats regenerate, verify and the closing gate
> docs/platform/git/spec.md:774 - owner decision 2026-10-24 added the pre-commit census check
> packages/git/contracts/mutation-census.v1.json:1842 - classes entries record line numbers
> plans/backlog.md:537 - p-6nza57zzsi (stale Rust digests) describes the same tracked copy
> plans/backlog.md:550 - p-uvb6zjvyaa (stale after skill edits) describes the same tracked copy

Source: p-mvzxcjqlj2

discussion: settled
