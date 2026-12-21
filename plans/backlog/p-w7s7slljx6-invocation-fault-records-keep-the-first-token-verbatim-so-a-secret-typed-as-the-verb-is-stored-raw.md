---
id: p-w7s7slljx6
title: Invocation-fault records keep the first token verbatim, so a secret typed as the verb is stored raw
status: proposed
priority: P2
area: observe
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-xuge@fg-server
---

# Why

Both invocation-fault writers keep argv index 0 as typed (packages/observe/rust/src/invocation_fault.rs argv_shape, index 0; src/observe/invocation-fault-log.mjs argvShape line 55), both message redactors skip it (.skip(1) / .slice(1)), and record_with writes the verb field unredacted (invocation_fault.rs:258; Node writer line 136). The host treats any leading token as the selector and records an unknown one through record_unknown_verb (apps/fgos/src/invocation_doors.rs). So `fgos --api-key=<secret> x` or `fgos "$TOKEN" ...` stores the token in verb, argv[0] and message of .fgos/logs/invocation-faults.jsonl, against the module's own promise that a record names the call site, never its values. Low severity: the log is git-ignored, mode 0600 and capped, and no sync off the machine was found; `fgos metrics faults` prints full records, which can reach an agent transcript. The vector row 'the first token is kept as typed even when it looks like a flag value' (test/rust-host/fixtures/invocation-fault-vectors.json) pins the behaviour; it came with F0 (28e9991c79) as inherited parity, with no recorded decision.

# Done when

The observe owner picks the index-0 rule (for example: keep a token only when it is a known selector, or record every unknown first token by shape) with a decision-history line in docs/platform/observe/spec.md; both writers and both redactors follow it, the vector row is flipped and covers a leading flag token and a leading bare token, the verb field and the throttle key use the same shaped value, and the mutation census is regenerated.

# Notes

Found by the red team while closing program 261114-2051 (2026-12-13). A lowercase-word rule alone does not close it: a token such as a lowercase key matches it. Stderr echo of the caller's own input is out of scope (pinned by apps/fgos/tests/cli_tests.rs and test/rust-host/help-routes.test.mjs). Unchecked: whether the .throttle sidecar stores the key raw.
