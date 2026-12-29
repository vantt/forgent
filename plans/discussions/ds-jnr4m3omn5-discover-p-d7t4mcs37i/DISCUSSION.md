---
id: ds-jnr4m3omn5
title: "Discovery: fgctl end-to-end flows: write Rust flow tests for init, stage, upgrade, repair and uninstall, then retire nine Node files"
status: settled
source:
  - p-d7t4mcs37i
created: 2026-12-24
case: wf-run-1798154875530-6065697d
---

# Discovery: fgctl end-to-end flows: write Rust flow tests for init, stage, upgrade, repair and uninstall, then retire nine Node files

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item is well bounded. The nine Node files are test/rust-host/closing-block.test.mjs and the eight fgctl-*.test.mjs files, all judged PARTIAL, with their gaps listed per file. No product decision is open. Planning still has to re-read each file assertion by assertion (the report did not, and rates upgrade as low confidence), and choose how a Rust test obtains a real release with a working shim, since the release tree is assembled by a Node script today.

## 4. Quyết định đã chốt

**D1**

> Scope is the nine files of the measurement report; the shared fixture test/rust-host/fgctl-init-fixture.mjs is imported by the fgctl files and closing-block, so it retires with them once nothing imports it. release-tree.test.mjs and release-targets.test.mjs are not among the nine.

**D2**

> A Node file is retired only after every assertion no Rust test owns has a named Rust test (the item's 'Done when'; design principle 8). Planning re-reads each file against its owners first.

**D3**

> Planning picks how the flow tests get a real release: call the existing builder scripts/build-rust-distribution.mjs, or assemble a tree in Rust from built binaries. apps/fgctl/tests gets only CARGO_BIN_EXE_fgctl, so the fgos, fgosd and domain pack binaries must be built first; daemon_install.rs already builds a binary from inside a test.

**D4**

> The replacement tests must keep the platform coverage of the retired files, and CI, release-assets-check, scripts/run-tests.mjs and test/suite-baseline.json entries move in the same change.

## Hand-off

**Outcome (the item as written)**

> fgctl end-to-end flows: write Rust flow tests for init, stage, upgrade, repair and uninstall, then retire nine Node files
> 
> 
> # Why
> 
> The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 3) found nine Node test files that drive fgctl, all PARTIAL. The Rust side has scattered unit tests, but the end-to-end flows have their only proof in Node: stage quarantine, upgrade and repair chaining, the degraded tail, and a full publish.
> 
> # Done when
> 
> Flow tests in apps/fgctl/tests or packages/distribution/rust/tests cover init, stage, upgrade, repair and uninstall through a real shim, each Node file's unowned assertion has a named Rust test, then the nine files are retired.
> 
> # Notes
> 
> Depends on the measurement report. Part of p-tjt3be7edz.

**Verify command**

> cargo build --workspace && cargo test -p fgctl -p fgos-distribution && test -z "$(git ls-files 'test/rust-host/fgctl-*.test.mjs' test/rust-host/closing-block.test.mjs)"

**Evidence**

> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:81 - the nine fgctl files are all partial; stage quarantine, upgrade and repair chaining, the degraded tail and a full publish are proven only in Node
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:116 - partial verdicts were not checked assertion by assertion; a retiring plan must re-read each file
> plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md:164 - fgctl-upgrade: most behaviour not owned, confidence low
> test/rust-host/fgctl-init-fixture.mjs:230 - each Node file builds a real release with buildRustDistribution
> scripts/build-rust-distribution.mjs:151 - the builder needs the already built fgos, fgctl, fgosd and domain pack binaries
> apps/fgctl/tests/uninstall_surface.rs:4 - the Rust uninstall tests use a stand-in shim and name fgctl-uninstall.test.mjs as the one real-shim run
> packages/distribution/rust/tests/daemon_install.rs:33 - precedent: a Rust test builds a binary with cargo
> .github/workflows/release-assets-check.yml:106 - download, download-sources and upgrade are named in the release asset check; lines 120-122 name init, init-activation and init-preflight-tail for non-Windows
> scripts/run-tests.mjs:503 - per-file time limits name five of the nine files
> packages/distribution/rust/src/init.rs:401 - a doc comment cites fgctl-init.test.mjs as proof

Source: p-d7t4mcs37i

discussion: settled
