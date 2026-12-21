---
id: p-wpobsx44rc
title: The scratch-root timer guard compares a resolved project root with unresolved scratch roots, so it never fires on macOS or under a symlinked TMPDIR
status: proposed
priority: P3
area: packaging-distribution
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-09
createdBy: lead:fgos-mlw6@fg-server2
---

# Why

packages/distribution/rust/src/timer.rs is_scratch_project compares the project root, which arrives resolved (packages/git/rust/src/invocation_root.rs realpath_or_self), against /tmp, /var/tmp and $TMPDIR as given. On macOS /tmp is /private/tmp and $TMPDIR resolves under /private/var/folders, so a bench project in /tmp still gets a launchd timer; the same holds on Linux when $TMPDIR is a symlink. A timer installed before the guard existed for a project that still exists is also never reported or removed (the guard returns Plan::Skip, as the older state-root skip does). Host::system's default list has no test, and a TMPDIR of / would make every project outside $HOME a scratch project. Found in review of plan 261208-1813-release-land-no-false-fail (landed dc89a3fa04); its criterion 5 is debt-ok.

# Done when

Scratch roots and home are resolved (canonicalize, falling back to the raw path) before comparison; a test with a symlinked scratch root shows no timer is planned; TMPDIR of / is ignored; the default list built by Host::system is asserted.

# Notes

Review dispositions are in plans/261208-1813-release-land-no-false-fail/reports/closing.md.
