---
id: p-667ju7ecsy
title: fetch_mapping_provenance reports every journal error as git-wal-unreadable
status: proposed
area: git
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-tzo5@fg-server2
---

# Why

`fetch_mapping_provenance` in packages/git/rust/src/driver.rs maps any error of `approved_config_changes` to `git-wal-unreadable`. An identity mismatch, which has its own cause and its own doctor fix, is therefore reported as an unreadable journal.

# Done when

The call passes the journal's own cause on, and a repository whose identity changed is reported as such by this path.

# Notes

Read in the code, not reproduced. Source: plans/261223-0017-reboot-keeps-repository-identity/reports/lead-261223-2013-reboot-identity-closing.md
