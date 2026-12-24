---
id: ds-oy22olvimt
title: "Discovery: Host CLI wiring: write binary-level Rust tests for the unowned exit codes, refusals and envelopes, then retire about 35 Node files"
status: settled
source:
  - p-dfcsbdznw5
created: 2026-12-24
case: wf-run-1798155366535-de505660
---

# Discovery: Host CLI wiring: write binary-level Rust tests for the unowned exit codes, refusals and envelopes, then retire about 35 Node files

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The scope and done condition are settled. In scope are the 29 PARTIAL or NEW-RUST files of the named groups that drive the staged host and still exist (cli 12, rust-host 4, setup 8, workflow/identity/observe/plugins/skills 5). The measurement names what each one leaves unowned, and apps/fgos/tests is the home for the new binary tests. Many rows are medium or low confidence and several Node files changed since the measurement, so each file must be re-read against its owners before it is retired.

## 4. Quyết định đã chốt

**D1**

> In scope: only files that drive the staged host with verdict PARTIAL or NEW-RUST. NODE-ONLY files, fgctl flows (p-d7t4mcs37i), run-supervisor and runner (p-nwza2hj7gj) and the files that drive no host (command-registry, exit-code-table, fgos-manifest, first-run-guide, envelope-contract) are out.

**D2**

> test/setup/capability-catalog-doctrine.test.mjs is already deleted (its content check belonged to p-e3tmgbbeuw).

**D3**

> An unowned assertion that is a lint of repository text or of a Node helper (parts of doctor-registry and terminal-skill-attach) is not host behaviour: keep it in a Node file and retire only the host-driving part, so nothing listed as not owned is dropped.

**D4**

> Re-read each file against its owners before retiring it, including files the measurement marks high confidence if they changed since fae62b335e.

**D5**

> Retiring a file also moves the references to it: release-assets-check.yml runs run-verb.test.mjs, a cli_tests.rs comment names checks-doctor-config.test.mjs as proof of a behaviour, and the agent-hooks golden note says that Node test replays the vectors.

## Hand-off

**Outcome (the item as written)**

> Host CLI wiring: write binary-level Rust tests for the unowned exit codes, refusals and envelopes, then retire about 35 Node files
> 
> 
> # Why
> 
> The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 2) found that the Node files under test/cli, test/rust-host, test/setup, test/workflow, test/identity, test/observe, test/plugins and test/skills that drive the staged host are mostly PARTIAL: a Rust test owns the core rule, but the Node file also asserts exit codes, refusal codes or end-to-end flows that no Rust test asserts. Retiring them without new Rust tests loses those assertions.
> 
> # Done when
> 
> For each file in the measurement's per-file table of those groups, the unowned assertion has a binary-level test in apps/fgos/tests (cli_tests.rs where it fits), then the Node file is retired with the owning test named in the commit. It may split into cli + rust-host, and setup + the rest. No assertion listed as not owned is dropped.
> 
> # Notes
> 
> Depends on the measurement report. Low-confidence rows in the report need a fresh read before retiring. Part of p-tjt3be7edz.

**Verify command**

> fgos coding test run --base main

**Evidence**

> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:89 - plan 2 is host CLI wiring over about 35 files, split into cli + rust-host and setup + the rest
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:132 - per-file rows name what each file leaves unowned
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:116 - PARTIAL and NEW-RUST rows were not checked assertion by assertion
> apps/fgos/tests/all.rs:1 - binary tests are modules of one integration target, so a new test file must be declared there or in Cargo.toml
> apps/fgos/tests/cli_tests.rs:3177 - names test/setup/checks-doctor-config.test.mjs as the proof of a doctor behaviour
> .github/workflows/release-assets-check.yml:196 - CI runs test/cli/run-verb.test.mjs by path
> packages/distribution/rust/tests/goldens/agent-hooks-vectors.json:3 - note says test/setup/agent-hooks.test.mjs replays the vectors
> apps/fgos/src/wiring/run.rs:271 - dir-differs-from-cwd is emitted here and git grep finds no Rust test naming it
> packages/workflow/rust/src/admission/port.rs:863 - bound-worktree-requires-case-authority appears only in production Rust

Source: p-dfcsbdznw5

discussion: settled
