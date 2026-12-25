---
id: ds-tpztpxix7s
title: "Discovery: Every third-party dependency gets an upgrade record and acceptance tests in its owning package"
status: settled
source:
  - p-3c9e7a15
created: 2026-12-25
case: wf-run-1798163925924-b15a4985
---

# Discovery: Every third-party dependency gets an upgrade record and acceptance tests in its owning package

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Extend RUL107 (upgrade record and acceptance tests, today only yaml-doc and config) to every direct third-party dependency of the workspace members and the gateway. Note for planning: the gateway and several members use version ranges, not the exact pins the item describes.

## 4. Quyết định đã chốt

**D1**

> Reading of the item text: scope is workspace members (including dependencies declared outside [workspace.dependencies]) and apps/fgos-gateway; herdr-dashboard, tools, the fuzz package and web npm packages are not named in 'Done when'.

**D2**

> Reading of the item text: a record states the review actually done; no new line-by-line source read is asked for.

**D3**

> Left to planning: how a bump that skips the tests shows in review, which package owns a shared dependency's record, and whether RUL107 owner sign-off applies to every record.

## Hand-off

**Outcome (the item as written)**

> Every third-party dependency gets an upgrade record and acceptance tests in its owning package
> 
> 
> # Why
> 
> Two crates follow the pattern today: the YAML parser (`packages/yaml-doc/upgrade-record.md`, golden fixtures, integrity test) and the JSON Schema validator (`packages/config/upgrade-record.md`, the 2020-12 suite cases fgOS uses, regression tests for known defects). The rest (`tokio`, `serde`, `serde_json`, `rustix`, `sha2`, `libc` and the other `[workspace.dependencies]` pins, plus the gateway's own lock) have an exact pin but no record of why that version, what was reviewed, or which tests must stay green before a bump. Owner 2026-10-23: apply to every dependency when there is time.
> 
> # Done when
> 
> Each workspace and gateway dependency has a record (version, reason, review done, known defects and guards) next to the package that relies on it, and a named set of tests that decides a bump; the convention in `docs/platform/packaging-distribution/spec.md#dependency-upgrade-discipline` names where they live; a bump that skips the tests is visible in review.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> node --test test/dependency-upgrade-records.test.mjs && cargo test --workspace && cargo test --locked --manifest-path apps/fgos-gateway/Cargo.toml

**Evidence**

> plans/backlog/p-3c9e7a15-every-third-party-dependency-gets-an-upgrade.md:18 - Done when: each workspace and gateway dependency has a record and a named set of tests
> docs/platform/packaging-distribution/spec.md:355 - RUL107 defines the record and test convention and says this item extends it to every dependency
> Cargo.toml:93 - [workspace.dependencies] pins with '='
> apps/fgos-gateway/Cargo.toml:15 - gateway dependencies are version ranges such as "1.0"
> packages/distribution/rust/Cargo.toml:23 - tar, flate2 and unicode-normalization are ranges declared outside the workspace table
> packages/config/rust/tests/validator_acceptance.rs:1 - existing acceptance tests of the pinned validator
> packages/yaml-doc/rust/tests/third_party_integrity.rs:86 - existing test ties vendored bytes to the upgrade record
> .github/workflows/ci.yml:313 - cargo deny already checks the gateway manifest

Source: p-3c9e7a15

discussion: settled
