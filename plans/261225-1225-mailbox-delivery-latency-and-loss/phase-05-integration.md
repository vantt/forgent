# Phase 5: spec, changelog, closing gate

Capability: `code:implement`.

## Inputs
- the merged plan branch; `docs/platform/agent-mailbox/spec.md` sections 5.1, 5.1.1, 9 and 17; `changelog.d/README.md`

## Files
`docs/platform/agent-mailbox/spec.md`, `changelog.d/261225-1225-mailbox-delivery-latency-and-loss.md`, `plans/261225-1225-mailbox-delivery-latency-and-loss/reports`

## Steps
1. Spec: section 5.1.1, a send to a session its process has left is refused; section 9, the new signals; section 15.8, the new wake line in both places; section 17, one history
   line with the cause of the sync regression. Use `fgos doc locate` before adding text.
2. One changelog fragment with two `- Fixed:` bullets and one `- Changed:` bullet.
3. On the plan branch run the pre-land steps of `domains/coding/AGENTS.md`, then the closing gate.
4. Closing report in `reports/`: the evidence per criterion, and criterion 9 as one follow-up owned by the supervisor, due 24 h after the
   release that carries this plan is activated on both machines.

## Verify
`cargo test -p fgos --test all mailbox`, `cargo test -p fgos-mailbox`, `fgos coding verify --base main`, `fgos release check --worktree <path>`.
The first two do not depend on each other; run them side by side. Pass: green, `noNewRed` true.

## Rollback
Revert the plan's merge commit.
