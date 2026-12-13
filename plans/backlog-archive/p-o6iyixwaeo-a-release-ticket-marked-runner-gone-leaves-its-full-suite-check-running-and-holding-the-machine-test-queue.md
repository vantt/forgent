---
id: p-o6iyixwaeo
title: A release ticket marked runner-gone leaves its full-suite check running and holding the machine test queue
status: done
priority: P2
area: packaging-distribution
created: 2026-12-03
createdBy: supervisor:fgos-fqkl@fg-server2
---

# Why

On 2026-12-03 release ticket c-3007258-1796280270238 answered state failed, code runner-gone (its runner pid 2924189 had exited), while node scripts/run-tests.mjs (pid 3023773, same session id) kept running the full suite in worktree release-check-c-3007258-1796280270238. Its result is never read, yet it holds the machine-wide full-suite queue, so the retried release c-4026834-1796280739674 waits behind a run nobody will use. Seven release-check-* worktrees are also left under forgent-worktrees.

# Done when

When a release ticket's runner is gone, its check children are stopped (or the ticket waits for and reports them) so no orphan holds the full-suite queue, and the release-check worktree of a settled ticket is removed; a test proves a killed runner leaves no live suite process and no queue hold.

# Notes

Seen by supervisor-forgent wake 2026-12-03 13:51. Old ticket runner and suite shared session id 2924189; the new runner is its own session under the systemd user manager.

Full release gate green at a85112d263 (release check c-93082-1796319197385). Landed in cf0818ae22: settling a dead release ticket stops its check children through the process door (same boot and namespace only) and removes its release-check worktree; proof `request_result_on_a_dead_release_runner_stops_its_check_children_and_removes_its_checkout`.
