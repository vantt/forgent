---
id: ds-yxih4nd2zl
title: "Discovery: Production code that writes a script a test then runs still has the text-file-busy window"
status: settled
source:
  - p-pdzflgdm4e
created: 2026-12-24
case: wf-run-1798103977408-65e0554f
---

# Discovery: Production code that writes a script a test then runs still has the text-file-busy window

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> holder-lock borrow_vectors::write_hook and run-supervisor terminal.rs launch_spec write an executable in-process that is later executed. Publish both through the fgos-process install door, which must first become a production API.

## 4. Quyết định đã chốt

**D1**

> Move install_script/install_executable to a non-feature unix module of fgos-process (which both crates already depend on); test_support reuses it, with no second copy.

**D2**

> The production door returns io::Result instead of panicking and takes the mode, so launcher.sh stays 0700 and hooks stay 0755.

**D3**

> Do not use a plain write-then-rename: the renamed inode can still be held open for writing by a forked child, so ETXTBSY remains.

**D4**

> `install` becomes a production runtime dependency; add its doctor-registry row (none found), per the install/setup/doctor gate.

**D5**

> The non-unix write_hook stays a plain write; extend the owning tests (terminal.rs tests module, holder-lock borrow_git, fgos-process test_support).

## Hand-off

**Outcome (the item as written)**

> Production code that writes a script a test then runs still has the text-file-busy window
> 
> 
> # Why
> 
> Plan 261218-1525 phases 1-2 moved every test site that writes then runs a script through fgos-process install_script. Two production writers keep the old write-then-exec pattern: holder-lock borrow_vectors::write_hook and run-supervisor supervise/terminal.rs, so ETXTBSY can still hit them under parallel forks.
> 
> # Done when
> 
> Both writers publish their script through the fgos-process install door (or an equivalent close-before-exec rename), with the owning test extended.
> 
> # Notes
> 
> Follow-up of plan:261218-1525-land-gate-failure-causes phase 2 (p-egzfva5zkx).

**Verify command**

> cargo test -p fgos-process -p fgos-holder-lock -p fgos-run-supervisor

**Evidence**

> packages/holder-lock/rust/src/borrow_vectors.rs:163 - write_hook does fs::write then chmod 0755 on a git hook that git then executes
> packages/holder-lock/rust/src/borrow_vectors.rs:248 - write_hook installs the pre-auto-gc hook, and at lines 371-372 pre-commit and post-commit
> packages/run-supervisor/rust/src/supervise/terminal.rs:373 - launch_spec writes launcher.sh in-process with mode 0700 and returns it as the pane command
> packages/process/rust/src/test_support.rs:97 - install_script stages the bytes and runs `install -m 755` in a separate process, and unwraps or asserts on failure
> packages/process/rust/Cargo.toml:11 - the test-support feature is documented for dev-dependency use only
> packages/holder-lock/rust/Cargo.toml:11 - fgos-process is already a normal dependency
> packages/run-supervisor/rust/Cargo.toml:13 - fgos-process is already a normal dependency

Source: p-pdzflgdm4e

discussion: settled
