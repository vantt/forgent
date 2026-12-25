---
id: p-p2fgejsyoe
title: Ids, names, branches and herdr pane labels do not show which backlog row, discussion, plan and lead belong together
status: proposed
area: convention
workType: task
created: 2026-12-24
createdBy: planner:fgos-44pb@fg-server
---

# Why

The owner looks at an id, a directory, a branch or a herdr pane and cannot tell which backlog row, discussion, plan and lead are one piece of work. Facts read on 2026-12-24:

- Each stage has its own key. A row is `p-<id>`, a discussion is `ds-<id>-<slug>`, a plan is `<YYMMDD-HHMM>-<slug>`. Row `p-z6zpggduby` became plan `261224-0738-land-refuses-second-plan-branch`; the two names share nothing.
- Head names follow a different key per persona: `head:planner-p-z6zpggduby` (row or discussion id), `head:shaper-ds-63c3ts2sea` (discussion id), `head:lead-forgent-261222-1321-free-a-c802f` (plan directory, cut short, plus a suffix). A head name is at most 32 characters.
- A discovery discussion such as `ds-vtd7ibasfm-discover-p-32aibvgmma` names its row but not its topic.
- Tab and pane labels are built in `packages/terminal-control/rust/src/port.rs` (`tab_label`, `pane_label`) from a shortened id or role, a shortened title and a session id.
- The plan branch name `<plan slug>/plan` and phase branch `<plan slug>/p<NN>` are prose in `core/skills/_shared/plan-contract.md` and the delivering skill, not a Convention rule. Code holds two separate readings: `plan_branch` in `apps/fgos/src/wiring/plan_branch_push.rs` requires the `/plan` suffix, `land_plan` in `apps/fgos/src/wiring/land.rs` takes a plan directory name in the branch or its first segment as the slug. Origin also carries other shapes, such as `plan/<slug>` and `<slug>/plan-2`.

# Done when

- From any one of these (row, discussion, plan, branch, head session, herdr tab or pane) a person can tell which piece of work it serves, and find the others, without opening files. The discussion settles how, with the owner.
- The plan and phase branch name has one owner, the Convention component, and creating, pushing and landing a plan branch use that one rule.
- What happens to names that already exist is decided and written down.

# Notes

Asked by the owner on 2026-12-24, who wants it shaped first. The way is open: a shared key in every name, better labels, a lookup from any name to its relations, or a mix.

Questions for the shaper: whether ids that already travel between machines may change at all; whether the relations already recorded on work items (a plan's `source`) are enough to build labels from; the 32-character limit of a head name.

Related: plan `261224-0738-land-refuses-second-plan-branch` (row `p-z6zpggduby`) finds sibling branches by name and misses freely named ones. It does not wait for this row. Row `p-retotwhoq4` is about reserved words, a different naming question.
