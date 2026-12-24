---
id: ds-swdnvs43ln
title: "Discovery: Worktree pre-commit rule-unit check answers rule-owner-unknown when the worktree has a .fgos directory without config.yaml"
status: settled
source:
  - p-uih4diqreo
created: 2026-12-24
case: wf-run-1798093133089-78ddbbc0
---

# Discovery: Worktree pre-commit rule-unit check answers rule-owner-unknown when the worktree has a .fgos directory without config.yaml

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already fixed in source. Since b9d448b247 the rule-unit check takes owners from the components/ and domains/ directory names, not from the component authority model, so a worktree with .fgos and no config.yaml no longer gets rule-owner-unknown. What remains is to confirm with the verify command, link the row to p-kjljfqhh3h and close it through a plan. Not run or reproduced here; that the activated release carries the commit is inferred from its 2026-12-24 activation date.

## 4. Quyết định đã chốt

**D1**

> No production code change: the done condition 'a worktree commit passes without hand-copying config' is met by current source.

**D2**

> No new test: the stripped-worktree check is already proven in apps/fgos/tests/context_engine.rs.

## Hand-off

**Outcome (the item as written)**

> Worktree pre-commit rule-unit check answers rule-owner-unknown when the worktree has a .fgos directory without config.yaml
> 
> 
> # Why
> 
> In a linked worktree, `.githooks/pre-commit`'s rule-unit check answers `rule-owner-unknown` for every components/* and domains/* directory when the worktree has a `.fgos` directory but no `.fgos/config.yaml`: it then falls back to a missing default model directory. A stray ignored `.fgos/runtime` is enough to trigger it. The check passes with no `.fgos` at all, or with a copied config.yaml. The refusal does not name the missing config.
> 
> # Done when
> 
> A worktree commit passes without hand-copying config, or the refusal names the missing config.yaml.
> 
> # Notes
> 
> Same cause as p-kjljfqhh3h, whose text blames an old installed host (0.2.0); the true cause is the missing config.yaml in the worktree's .fgos, not the host version. Link this row to p-kjljfqhh3h.

**Verify command**

> cargo test -p fgos --test all stripped_linked_worktree

**Evidence**

> apps/fgos/src/wiring/context_engine/owners.rs:17 - owners are the directory names under components/ and domains/; the authority model and config.yaml are not read
> apps/fgos/src/wiring/context_engine.rs:272 - the check builds its owner registry with DirectoryOwners::read(root)
> packages/agent-context-engine/rust/src/store.rs:242 - rule-owner-unknown is raised only for a listed directory whose name is not an owner
> docs/platform/agent-context-engine/spec.md:120 - the host's own tree never raises rule-owner-unknown
> apps/fgos/tests/context_engine.rs:423 - check succeeds twice in a linked worktree holding only .fgos/runtime
> apps/fgos/src/wiring/context_engine.rs:294 - the held outside store is read from the main checkout when the worktree has none
> .githooks/pre-commit:743 - the rule-unit gate calls the activated host's context-engine check
> domains/coding/rust/src/authority/model_dir.rs:22 - the authority verbs also fall back to the main checkout's config when the worktree has no config file

Source: p-uih4diqreo

discussion: settled
