---
id: ds-purhc3x6ks
title: "Discovery: Test runs leave bwrap/git processes alive for days after the test and its temp directory are gone (process, priority medium; source: owner 2026-12-10, found while auditing observe)"
status: settled
source:
  - p-mffh57yxtd
created: 2026-12-24
case: wf-run-1798108505183-a35d6a78
---

# Discovery: Test runs leave bwrap/git processes alive for days after the test and its temp directory are gone (process, priority medium; source: owner 2026-12-10, found while auditing observe)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No owner decision is open. The git driver starts contained git through the bwrap-pidns driver in Direct mode with no prefix, so the default prefix has --unshare-pid --as-pid-1 and no --die-with-parent. It is the only production caller found that passes bwrap_prefix None to this Linux driver. Run-supervisor attempts pass their own attested prefix and are meant to outlive the supervisor, so the fix must be specific to short contained calls. Adding --die-with-parent alone is not enough, because the spec records that it does not reach a namespace init under --as-pid-1. Inference, not reproduced: the stranded processes still show a bwrap command line, so they are namespace inits that never exec'd git. A likely cause is the monitor being killed before it releases the init. The related broken-report-pipe window is already closed by the info file and has a test.

## 4. Quyết định đã chốt

**D1**

> Fix at the containment driver and git driver spawn, not in individual tests (from the item).

**D2**

> Keep run-supervisor Direct attempts outliving their supervisor (locked in the run-supervisor and process specs).

**D3**

> Planning must first reproduce the strand and then choose the mechanism; --die-with-parent alone does not cover a pid-1 init.

## Hand-off

**Outcome (the item as written)**

> Test runs leave bwrap/git processes alive for days after the test and its temp directory are gone (process, priority medium; source: owner 2026-12-10, found while auditing observe)
> 
> 
> # Why
> 
> On 2026-12-10 the machine held 55 `bwrap --unshare-pid --as-pid-1 ... git` processes, 54 of them orphaned (parent PID 1), about 2 days old, with a working directory already deleted. Their environment (FGOS_STATE_ROOT under /tmp/r/fgos-tp-*, NODE_TEST_CONTEXT, systemd-run) shows they come from Node test runs; the git commands vary (git --version, and calls from the supervision-verbs and work-state-root fixtures). They ignored SIGTERM, because each is the init of its PID namespace, and only SIGKILL ended them. Memory held is small (about 6 MB in all), but they never exit and the count grows with every killed test run. Likely mechanism, not yet reproduced: packages/process/rust/src/containment/linux.rs adds --die-with-parent only in Terminal mode, and Direct mode is built to outlive its supervisor, so a test killed mid-run leaves its bwrap behind; test/helpers/process-tmp-root.mjs cleans only what it can find inside its own root, and these had already lost their cwd.
> 
> # Done when
> 
> After a test run that is killed mid-way (SIGKILL of the node test worker) and after a normal run, `pgrep -f 'bwrap.*git'` shows no process whose parent is PID 1 and whose FGOS_STATE_ROOT lies in a removed test directory. One owning proof reproduces the leak first (a Direct-mode bwrap git whose supervisor is killed) and then shows it gone. The fix lands at the one place that starts these processes, not in each test.
> 
> # Notes
> 
> Open question for the plan: why a `git --version` under bwrap does not exit by itself (the process sits in do_wait with no visible child). Related: process-management rule (no orphaned processes); p-dbh2oykqk5 and the test fixtures that already clean their temp root. Evidence from the observe audit of 2026-12-10; no separate report.

**Verify command**

> cargo test -p fgos-process --test all containment_bwrap

**Evidence**

> packages/git/rust/src/driver.rs:1654 - contained git is spawned with bwrap_prefix None and mode StartMode::Direct
> packages/git/rust/src/driver.rs:485 - the git driver takes its containment driver from containment::select
> packages/process/rust/src/containment/linux.rs:141 - --die-with-parent is added to the default prefix only in terminal mode
> packages/process/rust/src/containment/linux.rs:353 - end_failed_spawn notes that killing only the monitor leaves the direct-mode gate running
> docs/platform/process/spec.md:161 - the info-fd SIGPIPE strand was fixed with a file; direct mode still outlives its caller
> docs/platform/run-supervisor/spec.md:163 - --die-with-parent does not reach the namespace init under --as-pid-1
> packages/process/rust/tests/containment_bwrap.rs:216 - existing proof that a Direct gate outlives a killed supervisor
> packages/process/rust/tests/containment_bwrap.rs:248 - existing proof for the caller ending before bwrap reports

Source: p-mffh57yxtd

discussion: settled
