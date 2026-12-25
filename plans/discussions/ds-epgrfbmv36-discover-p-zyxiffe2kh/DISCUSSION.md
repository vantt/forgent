---
id: ds-epgrfbmv36
title: "Discovery: The login-copies fix strands copies of a renamed or disabled account (runner, priority low; source: lead:OPC, 2026-11-19, doctor credential-copies-retained)"
status: open
source:
  - p-zyxiffe2kh
created: 2026-12-24
case: wf-run-1798115969947-84ece701
---

# Discovery: The login-copies fix strands copies of a renamed or disabled account (runner, priority low; source: lead:OPC, 2026-11-19, doctor credential-copies-retained)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A copy stranded by a provider rename or a removed account is kept and reported on purpose (RUL80): it is never applied, moved or dropped, and may hold the only valid login. The item's 'Done when' asks the fix to drop it, and also to drop copies of a disabled account. The item records no decision to reverse that rule. The doctor fix today also drops no pending copy for any account: it only settles held homes and removes interrupted stagings.

**Open: the missing point**

> A product decision: may 'fgos doctor --fix' destroy (or move aside) a pending login copy that may be the only valid login, reversing RUL80's hand-recovery rule, when (a) the provider or account is absent from the inventory, for example after a rename, and (b) the account is only disabled, which is reversible? 'Lets go of' could mean delete, move aside and stop failing the row, or carry over to the renamed provider; these differ in whether a login can be lost.

**Evidence**

> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:178 - RUL80: a copy the account's current layout does not read, including an account the inventory no longer lists, is never applied, moved or dropped; the check fails on it at any age and names the directory for hand recovery.
> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:172 - RUL75: a pending copy that cannot be shown redundant, or obsolete by the source, is never dropped.
> docs/platform/packaging-distribution/spec.md:697 - the doctor-check row states that stranded copies fail and are left for hand recovery; line 698 states the fix never removes on age.
> apps/fgos/src/wiring/doctor/confinement.rs:536 - the row's message says these copies are never applied or dropped automatically.
> apps/fgos/src/wiring/doctor/confinement.rs:958-1018 - fix_copies_in only sweeps interrupted stagings and settles held private homes; it removes no pending copy.
> apps/fgos/src/wiring/doctor/confinement.rs:873-886 - an account absent from the inventory is judged Stranded; 'disabled' is not consulted.
> apps/fgos/src/wiring/doctor/confinement.rs:801-823 - the inventory passed to the copies row keeps only each account's store CLIs, not whether it is disabled.

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The login-copies fix strands copies of a renamed or disabled account (runner, priority low; source: lead:OPC, 2026-11-19, doctor credential-copies-retained)
> 
> 
> # Why
> 
> `fgos doctor --fix` judges retained login copies against the account inventory. After the openai provider rename, two pending copies under the old provider id's runtime dir (`provider-capacity/account-locks/openai-codex/tetcu72/stores/pi/pending`) matched no inventory entry, so the fix could never drop them and the row stayed red until lead:OPC removed them by hand.
> 
> # Done when
> 
> The copies fix also lets go of copies whose provider or account is absent from the inventory or disabled; an owning test renames a provider with a pending copy and shows the fix drops it.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> A product decision: may 'fgos doctor --fix' destroy (or move aside) a pending login copy that may be the only valid login, reversing RUL80's hand-recovery rule, when (a) the provider or account is absent from the inventory, for example after a rename, and (b) the account is only disabled, which is reversible? 'Lets go of' could mean delete, move aside and stop failing the row, or carry over to the renamed provider; these differ in whether a login can be lost.

Source: p-zyxiffe2kh
