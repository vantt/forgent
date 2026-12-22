---
id: p-7nhnpq7b2x
title: "Windows: add a Secrets file source so a secret held only in a secrets file is masked there"
status: proposed
priority: P3
area: secrets
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

fgos-secrets FileSource (packages/secrets/rust/src/file_source.rs) is Unix only: it judges the file's owner and mode through libc. On Windows the Config secrets seam therefore builds the redaction set from the environment alone, so a secret declared in config and held only in the project secrets file or the global secrets file is not masked in what the Event Store appends. Found by plan 261220-1626 phase 1 (secrets_seam.rs).

# Done when

On Windows fgos-secrets reads a file source (a regular file, no link, owned by the current user, no access for other users by its access list), Config's secrets seam hands it to the resolver, and the two seam cases that need a file source (a secret held only in the project file is masked; the environment wins over the file) run on windows-latest.

# Notes

packages/config/rust/src/secrets_seam.rs has the cfg(unix) FileSources and the two cfg(unix) tests; packages/durable-file/rust/src/beneath_windows.rs has the no-follow open to reuse. Owner of the Windows file ownership check needs windows-sys security calls. Related: row for explicit access lists on private config files.
