---
id: legacy-node-cli-boundary
kind: boundary
owner: core
scope: repo
mode: append
specificity: 10
title: Legacy-Node CLI Ownership Boundary
description: Rust fgos is the only door for every verb; installs go through fgctl, and working-tree code runs through npm run fgos:dev
lifecycle: live
valid_from: 2026-11-26
---

# Legacy-Node CLI Ownership Boundary

Rust `fgos` is the only door for every verb. A release ships no Node entry: it
is `bin/fgos`, `bin/fgctl`, a version 2 `manifest.json` and its content
payload, and installs go through fgctl (no npm global channel). Help is served
by the host. Every state write resolves the writer identity through the Rust
host (`docs/platform/identity/spec.md`). The git hook is a cold client of the
activated host and is unaffected.

Plain `fgos` runs the activated release recorded in
`.fgos/installation/activation.json`, not newly edited source bytes.
Use `npm run fgos:dev -- <verb> [args]` to run working-tree code through the Rust
host. It preserves caller cwd via `INIT_CWD`, honors `CARGO_TARGET_DIR`, and
materializes confined per-invocation artifacts under `.fgos/runtime/dev-host/`,
removing only its own directory after the child exits unless a process (such
as a detached run supervisor) still runs from it; a later invocation prunes
such directories once nothing runs from them. Serialize invocations
across worktrees only where their Cargo target is actually shared.

`fgos doctor` check `active-release-matches-checkout` compares the owned source
checkout's working-tree content payload with its activation; it does not certify
Rust freshness. Dependencies do not count as drift, but symlink/unsafe manifest
entries still fail. It skips activation owned by main from a linked worktree
and the same-checkout dev manifest. To update plain `fgos`, build/stage/activate
the intended tree, then verify doctor through the installed shim. Old-release
`fgos setup` can overwrite generated render headers until that release is
restaged; activation never refreshes itself merely because source was edited.
