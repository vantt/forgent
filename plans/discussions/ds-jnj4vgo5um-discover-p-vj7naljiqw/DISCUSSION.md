---
id: ds-jnj4vgo5um
title: "Discovery: Mailbox record root joins the invocation-root door"
status: settled
source:
  - p-vj7naljiqw
created: 2026-12-25
case: wf-run-1798157999615-a353a5a0
---

# Discovery: Mailbox record root joins the invocation-root door

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> mailbox_root.rs can decide through fgos_git::invocation_root without starting a Git process. Use read_repo_facts (structured fault cause and trusted_main), not the Refusal of resolve_invocation_root: the mailbox must keep four distinct codes (no-repository, no-fgos-dir, unsupported-checkout, repository-unreadable), and MainCheckout answers cwd with found=false outside a repository and flattens the cause into message text. Keep CLAUDE_PROJECT_DIR as the choice of start directory. Planning must check two differences: topology_at also refuses a symlinked .git, and from a linked worktree it reads every registered worktree's backlink, so a broken sibling entry could newly make the hook quiet.

## 4. Quyết định đã chốt

**D1**

> Item's Done-when allows either joining the door or recording why the hook path keeps its own; no owner decision is open.

**D2**

> Recommended: join through read_repo_facts, or an equivalent door function in invocation_root.rs, keeping the mailbox's four error codes; fall back to a recorded exception only if the two topology differences prove unacceptable.

## Hand-off

**Outcome (the item as written)**

> Mailbox record root joins the invocation-root door
> 
> 
> # Why
> 
> apps/fgos/src/wiring/mailbox_root.rs picks the mailbox record root apart from fgos-git invocation root; the door row resolve-invocation-root carries it as debt, retired by the mailbox-verb move. Opened at the close of plans/261124-1026-harden-next-round.
> 
> # Done when
> 
> mailbox_root.rs decides through the invocation-root door (or the row records why the hook path keeps its own) and the debt entry leaves resolve-invocation-root.yaml.
> 
> # Notes
> 
> Named debt of harden-next-round phase 5r.

**Verify command**

> cargo test -p fgos-git && cargo test -p fgos --test mailbox_routes && fgos coding authority check

**Evidence**

> apps/fgos/src/wiring/mailbox_root.rs:56 - mailbox_fgos_dir picks CLAUDE_PROJECT_DIR or cwd, calls fgos_git::main_checkout_root, then requires <main>/.fgos
> packages/git/rust/src/invocation_root.rs - read_repo_facts goes through GitDriver::topology_at (disk-only, no Git child) and returns FactsFault.cause and trusted_main
> packages/git/rust/src/invocation_root.rs - MainCheckout outside a repository answers cwd; refusals carry only fault_class dir-invalid and a message
> packages/git/rust/src/driver.rs:761 - topology_on_disk calls main_checkout_root, then adds a symlinked-.git refusal and the worktree backlink scan
> apps/fgos/src/wiring/mailbox_hook.rs:91 - the hook is silent on any root error
> apps/fgos/src/wiring/mailbox_verbs.rs:319 - the verbs map RootError to permanent or retry text
> apps/fgos/src/wiring/mailbox_verbs/typed_wake.rs:55 and apps/fgos/src/wiring/supervision.rs:2775 - two more callers, both with no CLAUDE_PROJECT_DIR
> apps/fgos/tests/mailbox_routes.rs:518 - the no-repository and unsupported-checkout answers are pinned
> packages/component-authority/model/doors/resolve-invocation-root.yaml - pattern 'pub fn mailbox_fgos_dir' matches this file, so removing the debt also needs the pattern removed or the file allowed; retiredBy names this item
> docs/platform/git/spec.md:1258 - lists mailbox_root.rs among the door row's debt entries; docs/platform/agent-mailbox/spec.md:401 describes the current resolver

Source: p-vj7naljiqw

discussion: settled
