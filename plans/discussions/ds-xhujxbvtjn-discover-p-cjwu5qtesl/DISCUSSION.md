---
id: ds-xhujxbvtjn
title: "Discovery: Land gates do not run clippy, so main goes red on clippy -D warnings unnoticed until GitHub CI"
status: open
source:
  - p-cjwu5qtesl
created: 2026-12-24
case: wf-run-1798093547485-e9dfc1c6
---

# Discovery: Land gates do not run clippy, so main goes red on clippy -D warnings unnoticed until GitHub CI

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row is not clear enough to plan. Its first done condition is an owner decision that was deferred to this row, and I found no later answer in plans or docs. The mechanism it names (land.gates) has since been retired, so 'the gate is in land.gates and a land refuses' cannot be planned as written. Today's pre-land checks (verify.checks) and release.checks still have no clippy, while CI runs it, so the underlying gap still exists.

**Open: the missing point**

> Owner decision: should clippy -D warnings run before code reaches main, now that the land door runs no gate? If yes: where (a verify.checks entry run by `fgos coding verify` before land, which `fgos land` does not itself enforce; release.checks, which runs after land; or a new refusal at the land door, which would reverse the retirement of land gates) and what scope (touched crates or the whole workspace as CI does). The row's scope, 'like the cargo test gate', and its acceptance, 'a land with a new warning is refused', need restating against that choice, including how warnings already red on trunk are treated (only new ones refused).

**Evidence**

> plans/backlog/p-cjwu5qtesl-land-gates-do-not-run-clippy-so-main-goes-red-on-clippy-d-warnings-unnoticed-until-github-ci.md:20 - done-when starts with 'The owner has decided whether clippy -D warnings runs at land' and requires a land.gates gate
> plans/261114-2051-rust-verb-migration-program/plan.md:461 - owner answer 2026-12-13: (a) track as backlog row p-cjwu5qtesl, no config change now
> plans/261218-1525-land-gate-failure-causes/plan.md:111 - a later plan left p-cjwu5qtesl as it was
> plans/261215-1220-land-trunk-transaction-only/plan.md:251 - land.gates deleted; cheap checks fold into release.checks and doctrine
> .fgos/config.yaml:498 - 'the land door runs no gate any more'
> .fgos/config.yaml:373 - verify.checks is plan-contract, authority, fmt, citations, tests; no clippy
> .fgos/config.yaml:470 - release.checks is node tests, rust tests, authority check, cargo fmt check; no clippy
> .github/workflows/ci.yml:294 - CI runs cargo clippy --locked --workspace --all-targets -- -D warnings
> docs/platform/component-authority/spec.md:343 - the default ladder includes clippy only when verify.checks is empty; declared config wins
> domains/coding/AGENTS.md:38 - `fgos coding verify` runs verify.checks before land; the land command is a separate step (line 46)
> domains/coding/instructions/coding-rust-compile-loop.md:24 - doctrine asks for `cargo clippy -p <crate> --all-targets` once before handover, without -D warnings and not as a check

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Land gates do not run clippy, so main goes red on clippy -D warnings unnoticed until GitHub CI
> 
> 
> # Why
> 
> On 2026-12-13 origin/main 46698287b9 failed cargo clippy --locked --workspace --all-targets -D warnings in six places (toolchain 1.99), which CI requires (.github/workflows/ci.yml:296). .fgos/config.yaml land.gates runs plan-contract-check, authority check, citation drift, cargo fmt --check, export-command-selectors, run-tests and cargo test, but no clippy, so each land can add a warning. Owner chose (2026-12-13, close of plan 261114-2051) to track this as a row, not to add the gate now.
> 
> # Done when
> 
> The owner has decided whether clippy -D warnings runs at land (scoped to the crates a land touches, like the cargo test gate) and, if yes, the gate is in land.gates and a land with a new warning is refused.
> 
> # Notes
> 
> Cost: a few minutes per land for touched crates. Trunk red of 2026-12-13 reported to plan 261125-2137 as event e4d0511230ced70a.

**Open point**

> Owner decision: should clippy -D warnings run before code reaches main, now that the land door runs no gate? If yes: where (a verify.checks entry run by `fgos coding verify` before land, which `fgos land` does not itself enforce; release.checks, which runs after land; or a new refusal at the land door, which would reverse the retirement of land gates) and what scope (touched crates or the whole workspace as CI does). The row's scope, 'like the cargo test gate', and its acceptance, 'a land with a new warning is refused', need restating against that choice, including how warnings already red on trunk are treated (only new ones refused).

Source: p-cjwu5qtesl
