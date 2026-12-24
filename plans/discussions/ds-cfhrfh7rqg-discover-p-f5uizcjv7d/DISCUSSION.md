---
id: ds-cfhrfh7rqg
title: "Discovery: Live-prove fgos coding verify and a confined seat's regenerate step on the active release"
status: settled
source:
  - p-f5uizcjv7d
created: 2026-12-24
case: wf-run-1798099036703-6b5437fc
---

# Discovery: Live-prove fgos coding verify and a confined seat's regenerate step on the active release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A live proof on the active release with no source change. Run `fgos coding verify --base HEAD~1` once outside a cage and once from a confined write seat, record one confined seat's verify.regenerate.run, and open a row if the cage refuses the evidence write. No recorded evidence currently has base HEAD~1.

## 4. Quyết định đã chốt

**D1**

> Run in a clean scratch linked worktree of main, not the main checkout: the main checkout has modified tracked files and untracked files, so verify would likely refuse verify-tree-dirty. Evidence still lands in the main checkout's runtime.

**D2**

> Save each run's output (path, at, passed, checks) before the next run: two runs on the same tree, merge base and checks digest write the same evidence file, so the second replaces the first.

**D3**

> Verify stops at the first failing check, so a run that 'runs its declared checks' should show all five entries; a red check shortens the record and should be named with its cause.

**D4**

> A verify-evidence-unwritable refusal from the cage is an accepted outcome for that leg if it gets its own row, as the item says. Whether the cage allows the write was not determined from source.

**D5**

> The regenerate leg needs a write seat whose CLI takes --allowedTools; the grant is one Bash entry per && segment of verify.regenerate.run.

## Hand-off

**Outcome (the item as written)**

> Live-prove fgos coding verify and a confined seat's regenerate step on the active release
> 
> 
> # Why
> 
> Plans 261215-1236-coding-pack-and-authority and 261215-1327-coding-pack-test-and-verify closed with live proofs left to the landing session and no row holding them. On v0.2.0-rc.38 (fg-server2, 2026-12-17) `fgos coding authority check --diff origin/main` and `fgos coding test plan --base HEAD~1` already answer; the rest is unproven.
> 
> # Done when
> 
> On the active release, `fgos coding verify --base HEAD~1` on a clean checkout of main runs its declared checks and writes evidence, once outside a cage and once from a confined write seat; and one confined seat's verify.regenerate run is recorded. A refused evidence write from the cage gets its own row.
> 
> # Notes
> 
> Sources: the closing reports closing-261217-0551-coding-pack-and-authority.md and closing-261217-0744-coding-pack-test-and-verify.md. Needs free disk above the 20 GiB floor.

**Verify command**

> rg -l -F '"base":"HEAD~1"' .fgos/runtime/coding/verify

**Evidence**

> domains/coding/rust/src/verify.rs:121 - verify refuses a worktree that is not clean (verify-tree-dirty)
> domains/coding/rust/src/verify.rs:193 - evidence goes to <main checkout>/.fgos/runtime/coding/verify/<tree>/
> domains/coding/rust/src/verify.rs:194 - the file name is <mergeBase>-<checksDigest[..12]>.json, so a repeat run replaces it
> domains/coding/rust/src/verify.rs:197 - an unwritable evidence directory is refused as verify-evidence-unwritable
> .fgos/config.yaml:276 - runner.confinement.regenerateChain is true
> .fgos/config.yaml:336 - verify.regenerate.run is a four-segment && chain
> .fgos/config.yaml:373 - verify.checks declares plan-contract, authority, fmt, citations, tests
> packages/execution/engine/src/confinement/policy/regenerate.rs:83 - the regenerate grant is added only when the command has --allowedTools
> packages/execution/engine/src/confinement/policy/regenerate.rs:121 - only write seats get the grant
> .fgos/installation/activation.json - active release sha256:cccf0bd4..., status ready, activated 2026-12-24
> .fgos/runtime/coding/verify - evidence files exist with base main or origin/main, none with base HEAD~1
> df on 2026-12-24 - 236G free, above the 20 GiB floor

Source: p-f5uizcjv7d

discussion: settled
