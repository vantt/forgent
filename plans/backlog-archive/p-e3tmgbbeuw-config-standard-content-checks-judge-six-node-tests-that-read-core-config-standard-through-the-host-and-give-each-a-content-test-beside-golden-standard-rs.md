---
id: p-e3tmgbbeuw
title: "Config standard content checks: judge six Node tests that read core/config-standard through the host and give each a content test beside golden_standard.rs"
status: done
statusC: done
priority: P3
area: packaging-distribution
workType: task
parent: p-tjt3be7edz
created: 2026-12-18
createdBy: agent:claude-oc4v@fg-server2
---

# Why

The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md, proposed plan 5) found that test/runner/dispatch.test.mjs, herdr-claude-invocations, herdr-provider-invocations, committed-config-login-stores, test/setup/capability-catalog-doctrine.test.mjs and test/docs/run-doors-doctrine.test.mjs use the host only as a reader (config show, composed start context). What they check is content of core/config-standard/runner.yaml and the composed doctrine, not a host behaviour, so a port of host behaviour does not fit them.

# Done when

Each of the six files is either kept with a stated reason or replaced by a content test next to golden_standard.rs, and the commit says which. run-doors-doctrine is judged together with the other five although the table marks it NODE-ONLY.

# Notes

Depends on the measurement report. Part of p-tjt3be7edz.
