---
id: p-n7d7akmonw
title: "Windows asset build job fails in the external consumer proof: FGCTL_ASSET_BASE_URL set with no FGCTL_VERSION"
status: done
statusC: done
priority: P2
area: packaging-distribution
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The job `assets / assets (x86_64-pc-windows-msvc)` fails in CI and in Release assets check with `Error: FGCTL_ASSET_BASE_URL names the directory that holds the release assets, so the latest version cannot be looked up there; set FGCTL_VERSION=<tag>`, raised by ci-external-consumer.ps1 (step `Step failed: install.ps1 against the local release server`). The asset build and upload before it succeed. Seen on main f4fd263710 and 3e6e9ca6ae, deterministic across three runs. The failed job also skips `compare addon digests`.

# Done when

The Windows asset job (`assets / assets (x86_64-pc-windows-msvc)`) passes on main, in CI and in Release assets check.

# Notes

Closed row p-g3erqtmmib made the base-without-version case a refusal naming FGCTL_VERSION and said the Windows consumer step passes FGCTL_VERSION; the script still reaches install.ps1 with the base set and no version. Diagnosis: plans/reports/general-purpose-261211-1057-ci-main-3e6e9ca6ae-diagnosis.md item 2.
