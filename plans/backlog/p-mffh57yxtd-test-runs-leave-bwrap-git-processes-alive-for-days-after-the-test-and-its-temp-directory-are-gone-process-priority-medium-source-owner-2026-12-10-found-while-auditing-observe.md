---
id: p-mffh57yxtd
title: "Test runs leave bwrap/git processes alive for days after the test and its temp directory are gone (process, priority medium; source: owner 2026-12-10, found while auditing observe)"
status: proposed
priority: P2
area: process
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-10
createdBy: agent:claude-5cs6@fg-server
---

# Why

On 2026-12-10 the machine held 55 `bwrap --unshare-pid --as-pid-1 ... git` processes, 54 of them orphaned (parent PID 1), about 2 days old, with a working directory already deleted. Their environment (FGOS_STATE_ROOT under /tmp/r/fgos-tp-*, NODE_TEST_CONTEXT, systemd-run) shows they come from Node test runs; the git commands vary (git --version, and calls from the supervision-verbs and work-state-root fixtures). They ignored SIGTERM, because each is the init of its PID namespace, and only SIGKILL ended them. Memory held is small (about 6 MB in all), but they never exit and the count grows with every killed test run. Likely mechanism, not yet reproduced: packages/process/rust/src/containment/linux.rs adds --die-with-parent only in Terminal mode, and Direct mode is built to outlive its supervisor, so a test killed mid-run leaves its bwrap behind; test/helpers/process-tmp-root.mjs cleans only what it can find inside its own root, and these had already lost their cwd.

# Done when

After a test run that is killed mid-way (SIGKILL of the node test worker) and after a normal run, `pgrep -f 'bwrap.*git'` shows no process whose parent is PID 1 and whose FGOS_STATE_ROOT lies in a removed test directory. One owning proof reproduces the leak first (a Direct-mode bwrap git whose supervisor is killed) and then shows it gone. The fix lands at the one place that starts these processes, not in each test.

# Notes

Open question for the plan: why a `git --version` under bwrap does not exit by itself (the process sits in do_wait with no visible child). Related: process-management rule (no orphaned processes); p-dbh2oykqk5 and the test fixtures that already clean their temp root. Evidence from the observe audit of 2026-12-10; no separate report.
