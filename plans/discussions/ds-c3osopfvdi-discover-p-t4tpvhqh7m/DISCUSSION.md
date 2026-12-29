---
id: ds-c3osopfvdi
title: "Discovery: On Windows, `fgos` run from a linked worktree outside the main checkout finds its installation through the main checkout"
status: open
source:
  - p-t4tpvhqh7m
created: 2026-12-25
case: wf-run-1798167450416-7ff5e07a
---

# Discovery: On Windows, `fgos` run from a linked worktree outside the main checkout finds its installation through the main checkout

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The sh launcher already follows a linked worktree to its main checkout. fgos.cmd refuses on purpose, with the recorded reason that cmd builtins cannot check ownership or symlinks. Done-when asks for resolution on Windows but does not say which of those checks may change or what mechanism replaces the refusal.

**Open: the missing point**

> Which checks the Windows launcher must enforce before it runs the release named by a linked worktree's main checkout (ownership and symlink/reparse-point refusal, as in the sh launcher, or a weaker set), and by what mechanism: cmd builtins only, an external program (git or PowerShell), a native launcher instead of the .cmd, or keeping the refusal and closing the row. The row and plan 261205-1709 defer this to a cross-platform discussion, and no such discussion was found under plans/discussions. Whether cmd builtins (dir /q, dir /al) could check ownership and reparse points reliably was not verified: web search was denied and nothing was run on Windows.

**Evidence**

> docs/platform/packaging-distribution/spec.md:876 - a linked worktree runs its main checkout's release under the store-only, digest and ready rules, refusing symlinks and a main checkout the caller does not own; fgos.cmd refuses by name because cmd builtins cannot check ownership or symlinks
> packages/distribution/rust/src/launcher-cmd.txt:62 - the cmd launcher refuses with 'cannot resolve a linked worktree's main checkout safely with cmd builtins'
> packages/distribution/rust/src/launcher.sh:94 - the sh launcher refuses a main checkout the calling user does not own
> packages/distribution/rust/src/launcher.rs:582 - the Windows test the_cmd_launcher_refuses_a_linked_worktree_by_name asserts today's refusal and would be replaced
> packages/distribution/rust/tests/goldens/launcher-digests.json:4 - the cmd launcher body is pinned by digest, so a change updates it
> plans/261205-1709-stabilize-install-and-other-projects/plan.md:87 - the Windows half waits on the cross-platform discussion (sweep section 8)
> plans/reports/supervisor-261205-1545-open-backlog-sweep.md:113 - section 8 is only a list of cross-platform row ids, with no decision
> .github/workflows/ci.yml:443 - a windows-latest job runs cargo test --workspace, so a launcher test on Windows has a place to run

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> On Windows, `fgos` run from a linked worktree outside the main checkout finds its installation through the main checkout
> 
> 
> # Why
> 
> Linux and macOS are done on main (f8eade7843: the sh launcher follows a linked worktree to its main checkout; c84f654b71: the cmd launcher refuses one by name). The Windows launcher still cannot resolve the activation from a linked worktree; it waits on the cross-platform discussion.
> 
> # Done when
> 
> The Windows launcher resolves the activation of a linked worktree through its main checkout (git common dir), proven by a launcher test from a linked worktree outside the main checkout on Windows.
> 
> # Notes
> 
> Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-4vd4wcbl5d that is still open.

**Open point**

> Which checks the Windows launcher must enforce before it runs the release named by a linked worktree's main checkout (ownership and symlink/reparse-point refusal, as in the sh launcher, or a weaker set), and by what mechanism: cmd builtins only, an external program (git or PowerShell), a native launcher instead of the .cmd, or keeping the refusal and closing the row. The row and plan 261205-1709 defer this to a cross-platform discussion, and no such discussion was found under plans/discussions. Whether cmd builtins (dir /q, dir /al) could check ownership and reparse points reliably was not verified: web search was denied and nothing was run on Windows.

Source: p-t4tpvhqh7m
