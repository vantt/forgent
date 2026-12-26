---
id: p-7d3bxwnsxr
title: A paths land lists every ignored file of the main checkout in its commit step, so it times out under load
status: done
statusC: done
area: git
workType: task
discoveredFrom: p-szbeke5db4
notBefore: 2026-12-26T02:00:00Z
waitingOn: owner:supervisor
created: 2026-12-22
createdBy: lead:fgos-2gy3@fg-server
---

# Why

On 2026-12-22 on fg-server two `fgos land --paths` runs ended git-timeout at step commit after 472 s and 519 s: `git ls-files --others --ignored --exclude-standard -z` ran 120 s and was stopped (friction rnd:9078a14f5b7e2a0cabc25cf126dd5952 and rnd:257a7974923e35385996bd6e01a44a0f; load average about 104). At load 6 the same command took 18.1 s and listed 300,386 files. These are the first land timeouts after 8cbcd567ea, and they name the cause row p-szbeke5db4 was looking for. It is the same kind of walk that 8483a13386 removed from worktree create.

# Done when

A paths land no longer lists the whole ignored tree of the main checkout: the check it serves asks only about the paths it needs, with the same refusals as before proven by the existing scoped-commit tests. A paths land of two files is timed on fg-server before and after with the load noted, and its commit step stays well inside its timeout. Owner: supervisor.

# Notes

Code: `written_ignored_paths` in packages/git/rust/src/scoped_commit.rs (the call near line 1524, used near lines 1741 and 1952). Prior art: 8483a13386 (check-ignore on the needed directories only). Named follow-up of plan:261222-1329-fast-p-szbeke5db4.

Measured 2026-12-26 on fg-server2 at load about 2: the call already passes the needed paths, but it also passes the store exclusion `:(top,exclude,literal).fgos`. For the two paths `plans/backlog.md` and `plans/backlog` it takes 3366 ms with that exclusion and 8 ms without it, one run each. `.fgos` holds 489,623 of the 568,744 ignored files, so the likely cause is that git still walks `.fgos` in order to exclude it. Not yet proven under load, nor through a whole land.
