---
id: ds-kfkfpfxwt3
title: "Discovery: Component platform-foundations has no covered file left: decide its model shape"
status: open
source:
  - p-iumxmviudu
created: 2026-12-24
case: wf-run-1798155792720-e8c08222
---

# Discovery: Component platform-foundations has no covered file left: decide its model shape

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Neither branch of the Done-when can be taken as written. Retire: the owner chose it (q-ah2p6wkbyp A), but declare refuses status 'retired' and its help shows no verb that deletes a row, so phase 5 was withdrawn and the row kept open (q-wlxtbhslmg A). Rust home: the five shared helpers last under src/util are deleted, and the Rust counterparts found sit inside other components, not in one shared home.

**Open: the missing point**

> Which end state should platform-foundations have, now that retirement cannot go through declare? (B, recommended) Keep the row as the owner of the laws L1-L10, drop the helper claims (owns, meaning, summary), back it with a provided contract on the laws document, and reword the Done-when; cost: a model change and new wording, with contract and owns update not yet tried against the door. (A) Carry out the retirement already chosen; cost: a new declare capability to remove a row, plus a choice of which component takes the aliases that now route decision scope to the laws document. (C) Build a shared Rust helper home; cost: a new component and moving callers, against RUL104 and one-door unless a real duplicate justifies it.

**Evidence**

> packages/component-authority/model/components.yaml:618 - row platform-foundations: paths [], status designed, owns 'pure foundation utilities' and 'common path and text helpers', reason names debt p-iumxmviudu
> domains/coding/rust/src/authority/model.rs:285 - check_not_retired refuses status retired and says to delete the row and add its id to the successor's aliases
> domains/coding/pack.yaml:20 - authority verbs are locate, model, declare (add or --update), render, check; none deletes a row
> domains/coding/rust/src/authority/model.rs:507 - a row with no code, contract or door passes only as designed/planned with a plan or backlog pointer
> plans/261219-2306-component-authority-small-fixes/plan.md:101 - owner answered q-ah2p6wkbyp with A on 2026-12-19: retire the row; helpers already live in T0 components
> plans/261219-2306-component-authority-small-fixes/reports/closing.md:34 - criterion 10 is named debt: declare --update refuses retired; phase 5 withdrawn, row stays open (owner answer to q-wlxtbhslmg)
> docs/platform/governance.md:589 - platform-foundations, platform-foundations-laws and core-platform-laws route to docs/platform/platform-foundations.md
> CHANGELOG.md:508 - five cross-cutting leaves had stayed in src/util under platform-foundations
> git log --diff-filter=D -- src/util - unique-tmp-tag (f751cc10c4), store-error (ac01b5ba9d), normalize-path (8b8c023a49), refuse-symlink and slug (58e6b52b91) deleted on 2026-12-16
> packages/durable-file/rust/src/lib.rs:15 - temporary naming lives in durable-file
> packages/identity/rust/src/text.rs:41 - a slug helper lives in identity
> packages/execution/engine/src/confinement/cleanup/agent_file.rs:58 - a symlink refusal lives in execution confinement

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Component platform-foundations has no covered file left: decide its model shape
> 
> 
> # Why
> 
> harden-next-round land point 2 deleted src/util/unique-tmp-tag.mjs, the last covered file under platform-foundations' paths. The model now carries platform-foundations as `designed` with no paths and a reason that names this row, and `fgos coding authority check --all` reports 0 violations and 0 problems (checked 2026-12-19), so the status-without-code problem is gone. What stays open is the named debt: the shared helpers the component describes (path and text helpers) have no Rust home, while the laws L1-L10 stay in docs/platform/platform-foundations.md.
> 
> # Done when
> 
> The shared helpers have a covered Rust home (a path, an owned door or a provided contract) and the component's paths and reason say so, or the owner retires the row and aliases it to its successor through fgos authority declare. `fgos coding authority check --all` stays at 0 problems.
> 
> # Notes
> 
> Opened by the harden-next-round land point 2 integrator, 2026-12-16. Rewritten 2026-12-19: the check-failure part of the original Done when is already met.

**Open point**

> Which end state should platform-foundations have, now that retirement cannot go through declare? (B, recommended) Keep the row as the owner of the laws L1-L10, drop the helper claims (owns, meaning, summary), back it with a provided contract on the laws document, and reword the Done-when; cost: a model change and new wording, with contract and owns update not yet tried against the door. (A) Carry out the retirement already chosen; cost: a new declare capability to remove a row, plus a choice of which component takes the aliases that now route decision scope to the laws document. (C) Build a shared Rust helper home; cost: a new component and moving callers, against RUL104 and one-door unless a real duplicate justifies it.

Source: p-iumxmviudu
