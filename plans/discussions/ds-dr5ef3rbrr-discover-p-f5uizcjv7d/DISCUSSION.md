---
id: ds-dr5ef3rbrr
title: "Discovery: Live-prove fgos coding verify and a confined seat's regenerate step on the active release"
status: settled
source:
  - p-f5uizcjv7d
created: 2026-12-24
case: wf-run-1798098645575-6f977237
---

# Discovery: Live-prove fgos coding verify and a confined seat's regenerate step on the active release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Live-proof work with no code change. On the activated release (v0.2.0-rc.53), run `fgos coding verify --base HEAD~1` outside a cage and from a confined write seat, and record one confined seat's verify.regenerate run. None of the three is attributably recorded in the sources searched.

## 4. Quyết định đã chốt

**D1**

> Run verify from a clean linked worktree at main's tip: the main checkout has modified tracked files, and verify refuses a dirty tree. Evidence still lands under the main checkout.

**D2**

> A `verify-evidence-unwritable` refusal from the write seat satisfies the item once it has its own row. p-mody4fx3wq covers only a lead running verify through the supervisor, not a confined write seat.

**D3**

> Verify stops at the first failing check but still writes evidence with passed=false. The proof record should name any declared check that did not run; a green run is preferable.

**D4**

> Each proof record should state the release version and whether the run was caged, because the evidence file holds neither.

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

> fgos coding verify --base HEAD~1

**Evidence**

> plans/backlog/p-f5uizcjv7d-live-prove-fgos-coding-verify-and-a-confined-seat-s-regenerate-step-on-the-active-release.md:20 - done-when names both verify runs, the regenerate run, and a separate row for a refused evidence write
> domains/coding/rust/src/verify.rs:121 - a dirty worktree is refused as verify-tree-dirty before any check runs
> domains/coding/rust/src/verify.rs:156 - the first non-zero check stops the run; evidence is still written at line 193 onward
> domains/coding/rust/src/verify.rs:193 - evidence goes under the main checkout's .fgos/runtime/coding/verify/<tree>/; lines 195-212 refuse with verify-evidence-unwritable
> domains/coding/rust/src/verify.rs:181 - the evidence fields record neither the host release nor confinement
> .fgos/config.yaml:373 - verify.checks is declared
> .fgos/config.yaml:336 - verify.regenerate.run is declared and includes `fgos coding authority render`
> packages/execution/engine/src/confinement/policy/regenerate.rs:11 - a confined write seat is allowed the exact regenerate string when runner.confinement.regenerateChain is true
> plans/261215-1327-coding-pack-test-and-verify/reports/closing-261217-0744-coding-pack-test-and-verify.md:187 - the live proof was left to the landing session, including the confined-seat run and a follow-up row on refusal
> plans/261215-1236-coding-pack-and-authority/reports/closing-261217-0551-coding-pack-and-authority.md:101 - the first confined seat's regenerate run on the activated release was left to be recorded
> .fgos/runtime/coding/verify/9bf51ff3bef8118587f24f01872133f478f16cbf - a passed four-check record with base HEAD~1 on a main commit (2026-12-17T03:10Z) exists, but does not say which host or whether it was caged
> .fgos/installation/activation.json - activated release is v0.2.0-rc.53

Source: p-f5uizcjv7d

discussion: settled
