---
id: p-zxtqzvrpy3
title: "Mounted-default invocation fallback in executor_config.rs accepts any requested invocation id when an entry equals the mount, debt left open when the invocation config plan closed"
status: done
priority: P2
area: executor-model
created: 2026-11-30
---

# Why

The fallback is too permissive.

# Done when

A requested invocation id that is not the mounted default is refused.

# Notes

Opened by the secretary at a lead's request (named debt). Evidence: plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md, section Named debt, third item

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 946c4542f3: a requested invocation id that is not the mounted entry's own is refused; resolve.json vector updated; proof golden_executor_model.rs. Found behind it: p-wqmjucpx44 (bind reads the unmounted config).
