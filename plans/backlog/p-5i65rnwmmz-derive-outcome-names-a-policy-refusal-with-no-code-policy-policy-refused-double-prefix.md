---
id: p-5i65rnwmmz
title: derive_outcome names a policy refusal with no code policy-policy-refused (double prefix)
status: proposed
priority: P3
area: run-result
created: 2026-12-09
createdBy: lead:fgos-acdy@fg-server2
---

# Why

packages/run-result/rust/src/lib.rs derive_outcome formats policy reasons as policy-{code} and defaults code to policy-refused, so a refusal that names no code is reported as policy-policy-refused. The unit summary read contract now documents the real string; found in review of plan 261209-0854-heads-records-and-doctor phase 1.

# Done when

derive_outcome returns one clean reason for an uncoded policy refusal, every reader and stored record that matches on the old string is moved in the same change, and the read contract text is updated.

# Notes

Out of scope for the heads-records-and-doctor plan, which changes no behaviour of the shared classifier.
