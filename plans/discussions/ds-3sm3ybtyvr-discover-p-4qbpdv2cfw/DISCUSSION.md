---
id: ds-3sm3ybtyvr
title: "Discovery: Three cross-platform test gaps left by the S4 gate (tests, priority low; needs OPC review)"
status: settled
source:
  - p-4qbpdv2cfw
created: 2026-12-25
case: wf-run-1798166671152-2f3a3940
---

# Discovery: Three cross-platform test gaps left by the S4 gate (tests, priority low; needs OPC review)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The change is test-only, in three Rust files. The Done-when accepts either running the test or a named gate on Windows and macOS. The 'Git door is Linux only' gate comments look stale for macOS, because the Git WAL now opens on macOS; only a macOS runner can confirm the ungated tests pass.

## 4. Quyết định đã chốt

**D1**

> Gap 1: the recorded-case test is already gated to Unix with a named Windows cause. Running it on Windows with the mailbox rows expected unchanged, as the Why asks, is preferred; keeping the named gate also meets the Done-when.

**D2**

> Gap 2: the test meant is read to be the_repository_config_row_names_an_untrusted_transport_setting_without_echoing_its_value (an inference: it is the only test here that checks a secret is not echoed, and it arranges its refspecs through the fetch-mapping fix).

**D3**

> Gap 2 caution: mappings set with plain git config have no recorded approval, so the test's later 'row passes' assertion would fail if only the arrangement were swapped. Either widen the gate to macOS or adjust that assertion.

**D4**

> Gap 3: widen the Linux gates on wire_hooks and its three tests to include macOS, and state the cause for any Windows gate (one test uses a Unix symlink).

**D5**

> 'needs OPC review' is a review step by the Git lane lead (lead:OPC), not an open question about scope.

## Hand-off

**Outcome (the item as written)**

> Three cross-platform test gaps left by the S4 gate (tests, priority low; needs OPC review)
> 
> 
> # Why
> 
> (1) `agent_hooks.rs` recorded-case test runs on Unix only; Windows should run it and expect the mailbox rows unchanged. (2) `doctor/git.rs` fetch-mapping row test is Linux only; its refspecs could be set with plain `git config` so macOS proves a secret is never echoed. (3) `wiring/uninstall.rs` hooks-path tests need a macOS case.
> 
> # Done when
> 
> Each runs, or is gated with a named cause, on Windows and macOS.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-distribution --lib agent_hooks && cargo test -p fgos --bin fgos wiring::doctor::git && cargo test -p fgos --bin fgos wiring::uninstall

**Evidence**

> packages/distribution/rust/src/agent_hooks.rs:3305 - the recorded-case test is cfg(unix); the comment names the cause: the config door refuses Windows, so the mailbox opt-in is unknown there
> apps/fgos/src/wiring/doctor/git.rs:1953 - the secret-not-echoed test is cfg(target_os = "linux") and arranges refspecs with the git-publication-refspecs fix (line 1959)
> apps/fgos/src/wiring/doctor/git.rs:1668 - mappings present in the config with no recorded approval fail the repository-config row
> apps/fgos/src/wiring/uninstall.rs:1881 - wire_hooks and the tests at 1895, 1929 and 1952 are Linux only, on the stated ground that the Git door refuses elsewhere
> packages/git/rust/src/wal.rs:1808 - the journal directory opens on Linux and macOS, with a separate Windows branch at 1827
> apps/fgos/src/wiring/doctor/git.rs:1376 - a journal-row test already runs on Linux and macOS
> .github/workflows/ci.yml:373 - CI has macOS and Windows legs that run cargo test --workspace
> .github/workflows/git-wal-macos.yml:25 - the macOS WAL job is non-blocking by an owner decision of 2026-12-08

Source: p-4qbpdv2cfw

discussion: settled
