---
id: ds-ioxlhmrrll
title: "Discovery: The live test dependency map in the main checkout is from 2026-12-10, so affected-test runs keep extra picks"
status: settled
source:
  - p-tvljgdrmqy
created: 2026-12-24
case: wf-run-1798097636293-0c09b861
---

# Discovery: The live test dependency map in the main checkout is from 2026-12-10, so affected-test runs keep extra picks

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The live map .fgos/runtime/test-deps.json still names commit 4444e3e47f (generated 2026-12-10), older than 7e31d09824 (2026-12-15), so the work is still open. `node scripts/test-affected.mjs refresh` no longer exists (deleted by e6bd6be676 on 2026-12-17). `fgos coding test refresh` rebuilds the same map file, so the item's goal and end state are unchanged.

## 4. Quyết định đã chốt

**D1**

> Read the command in Done when as `fgos coding test refresh`: the Node selector was deleted and the coding pack owns the same map path.

**D2**

> Run it in the main checkout from an unconfined session or by the owner, as the item's note says; it runs the whole suite once.

**D3**

> No tracked file changes; done is judged by the map's `sha` containing 7e31d09824.

## Hand-off

**Outcome (the item as written)**

> The live test dependency map in the main checkout is from 2026-12-10, so affected-test runs keep extra picks
> 
> 
> # Why
> 
> Plan 261213-0816-narrow-test-evidence landed narrower selection rules, but the map they read was recorded on 2026-12-10. Until it is recorded again, selections keep the old extra picks. A confined head cannot run the refresh.
> 
> # Done when
> 
> node scripts/test-affected.mjs refresh has run in the main checkout on a commit that contains 7e31d09824, and the map under .fgos/runtime names that commit or a later one.
> 
> # Notes
> 
> Owner: the owner or an unconfined session. The refresh runs the whole Node suite once; the recording of 2026-12-15 took 349 s. Source: the plan's closing report, Follow-ups.

**Verify command**

> git merge-base --is-ancestor 7e31d09824 "$(node -p 'require("./.fgos/runtime/test-deps.json").sha')"

**Evidence**

> .fgos/runtime/test-deps.json:1 - sha is 4444e3e47fb3510572c74614edfb90bc982e91bf, generatedAt 2026-12-10T12:57:13.875Z
> plans/261213-0816-narrow-test-evidence/reports/lead-closing-261213-narrow-test-evidence.md:36 - follow-up asks for the old command in the main checkout because it still uses the 2026-12-10 map
> docs/how-to/use-fast-test-feedback-commands.md:48 - the map lives at .fgos/runtime/test-deps.json of the main checkout and is rebuilt with `fgos coding test refresh`
> packages/holder-lock/contracts/lock-registry.v1.json:327 - the Node selector is retired; the Rust owner of the map is domains/coding/rust/src/test/depmap.rs
> domains/coding/rust/src/test/run.rs:985 - refresh runs the whole suite with recording and rebuilds the map; line 1059 prints the commit written

Source: p-tvljgdrmqy

discussion: settled
