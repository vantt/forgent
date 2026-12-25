---
id: ds-6oujw5cu2n
title: "Discovery: macOS: admit git-wal-v1 at activation so an installed release can run the writing Git verbs"
status: settled
source:
  - p-w2y7uf2lso
created: 2026-12-25
case: wf-run-1798169258981-1cac0ae4
---

# Discovery: macOS: admit git-wal-v1 at activation so an installed release can run the writing Git verbs

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both prerequisites are done and the macOS process driver already reads argv and cwd. The work is: serve `internal quiesce-scan` on macOS, make its same-user test work there, admit git-wal-v1 in admit(), claim it for a macOS host, run the activation gate tests on a macOS runner and update the docs. Nothing was run on macOS during discovery.

## 4. Quyết định đã chốt

**D1**

> Scope includes enabling quiesce-scan on macOS: admit() calls it for every WAL-capable activation and the route now answers `unavailable` there, so lifting the guard in git_gate.rs alone cannot meet the done-when.

**D2**

> maybe_same_user must compare the effective uid on macOS as it does on Linux; today it returns false there, so an unreadable process that could be fgOS would scan clean.

**D3**

> Publishing a macOS archive (release target row, installer, release workflow) stays with p-lksoyftbh3; this item's proof is a locally built tree on a macOS runner.

**D4**

> Open for the planner, not for the owner: a tree built on macOS declares manifest target linux-x64 by fallback, so the plan must say whether the claim on darwin is made with that fallback or with a darwin manifest target.

## Hand-off

**Outcome (the item as written)**

> macOS: admit git-wal-v1 at activation so an installed release can run the writing Git verbs
> 
> 
> # Why
> 
> The macOS Git WAL port makes the journal open on macOS, but every writing Git verb first needs the activation fence (require_activation_fence, packages/git/rust/src/wal.rs) and nothing places it on macOS: admit() in packages/distribution/rust/src/git_gate.rs refuses git-wal-unsupported-platform there, and gitCapabilitiesForHost in scripts/lib/release-artifact.mjs does not claim git-wal-v1 for macOS. An installed macOS release therefore answers git-fence-missing. No other row names this switch; p-ciwn2xwl4i covers only the fence primitive (tombstone placement and exchange).
> 
> # Done when
> 
> A macOS release manifest claims git-wal-v1; fgctl init on macOS runs the predecessor scan, places the fence and publishes the activation; a writing Git verb then succeeds in that project on a macOS CI runner; docs/platform/packaging-distribution/contracts/activation-binding.md and release-manifest.md no longer say macOS refuses.
> 
> # Notes
> 
> Needs the WAL port (p-l3hszu75mw) and the macOS fence placement (p-ciwn2xwl4i) first. Read whether internal quiesce-scan can read other processes argv and cwd on macOS before planning.

**Verify command**

> cargo test -p fgos-holder-lock --lib && cargo test -p fgctl --test git_wal_activation_gate && node scripts/run-tests.mjs test/distribution/native-addon.test.mjs

**Evidence**

> packages/distribution/rust/src/git_gate.rs:318 - admit() refuses git-wal-unsupported-platform unless the controller is Linux or Windows
> packages/holder-lock/rust/src/route.rs:1112 - quiesce scan answers `unavailable` on any host other than Linux or Windows
> packages/holder-lock/rust/src/route.rs:944 - maybe_same_user returns false off Linux and Windows
> docs/platform/holder-lock/spec.md:260 - macOS keeps answering `unavailable` until the scan is enabled there
> packages/process/rust/src/platform/macos.rs:151 - the macOS driver implements scan(); it reads cwd through PROC_PIDVNODEPATHINFO and argv through KERN_PROCARGS2 and records what it cannot read
> packages/holder-lock/rust/src/tombstone.rs - tombstone preparation and atomic placement are compiled for Linux and macOS
> packages/durable-file/rust/src/lib.rs:651 - exchange_paths uses renamex_np(RENAME_SWAP) on macOS
> scripts/lib/release-artifact.mjs:14 - gitCapabilitiesForHost claims git-wal-v1 only for a registered Linux or Windows release target
> scripts/lib/release-targets.mjs - no macOS release target; manifestTargetForHost falls back to the Linux target
> test/distribution/native-addon.test.mjs:124 - asserts that darwin arm64 claims no Git capability
> apps/fgctl/tests/git_wal_activation_gate.rs:3 - the activation gate tests compile only on Linux and Windows
> plans/backlog.md:1691 - p-ciwn2xwl4i is done; plans/backlog.md:1694 - p-l3hszu75mw is done

Source: p-w2y7uf2lso

discussion: settled
