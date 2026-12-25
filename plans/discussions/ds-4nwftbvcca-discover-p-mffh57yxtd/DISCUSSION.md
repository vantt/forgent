---
id: ds-4nwftbvcca
title: "Discovery: Test runs leave bwrap/git processes alive for days after the test and its temp directory are gone (process, priority medium; source: owner 2026-12-10, found while auditing observe)"
status: settled
source:
  - p-mffh57yxtd
created: 2026-12-24
case: wf-run-1798108323920-d563f63a
---

# Discovery: Test runs leave bwrap/git processes alive for days after the test and its temp directory are gone (process, priority medium; source: owner 2026-12-10, found while auditing observe)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The fix point is the Git driver's direct git spawn (packages/git/rust/src/driver.rs, SpawnSpec with bwrap_prefix None and StartMode::Direct). Direct mode omits --die-with-parent, so git and its bwrap can outlive a killed fgos caller. No rule found requiring these short git children to outlive their caller; the Direct-survives rule serves run-supervisor attempts. This is a reading of the code, not a reproduction. Two points for the plan: (1) --die-with-parent may not cover every window, since a namespace init not yet released by the bwrap monitor can stay stranded (a possible but unproven reason a git --version never exits); (2) SIGKILL of the node worker alone need not kill the fgos process under it, so the proof must kill the direct parent of bwrap.

## 4. Quyết định đã chốt

**D1**

> Fix at the Git driver's spawn (or in the containment port it calls), not in each test.

**D2**

> Run-supervisor Direct attempts keep surviving their supervisor: do not change the meaning of Direct for confinement-supplied prefixes, which refuse --die-with-parent in direct mode.

**D3**

> The owning proof reproduces first: kill the process that spawned a direct-mode bwrap git, show it survives before the fix and is gone after. It should also cover a kill before bwrap releases the namespace init.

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

> cargo test -p fgos-process -p fgos-git

**Evidence**

> packages/git/rust/src/driver.rs:1654-1664 - direct git spawn uses bwrap_prefix None and StartMode::Direct
> packages/git/rust/src/driver.rs:485 - the driver takes its containment from containment::select
> packages/process/rust/src/containment/linux.rs:124-143 - the default prefix adds --die-with-parent only in Terminal mode
> packages/process/rust/src/containment/pgroup.rs:165-178 - gate_request does not read spec.mode
> packages/process/rust/src/containment/mod.rs:60-63 - Direct must outlive its supervisor; with --as-pid-1 the repository does not rely on bwrap keeping the death signal
> packages/process/rust/src/containment/linux.rs:198-202 - a monitor that dies before releasing the namespace init strands it
> packages/process/contracts/containment.port.v1.json:19 - a given prefix must not carry --die-with-parent in direct mode
> packages/git/rust/src/driver.rs:1699-1709 - the git timeout and kill are enforced only by the living caller
> packages/git/rust/Cargo.toml:33-57 - test targets of fgos-git, where the proof can live

Source: p-mffh57yxtd

discussion: settled
