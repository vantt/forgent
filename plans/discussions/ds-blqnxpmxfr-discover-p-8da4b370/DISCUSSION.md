---
id: ds-blqnxpmxfr
title: "Discovery: Command values in a pulled project config run without anyone approving them"
status: open
source:
  - p-8da4b370
created: 2026-12-25
case: wf-run-1798163726507-b7c45a99
---

# Discovery: Command values in a pulled project config run without anyone approving them

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The approval gap for worktreeSetup.commands is real, but the scope and the approval policy of the fix are not decided.

**Open: the missing point**

> Three points are open and need a person. (1) Owner go-ahead: the per-machine digest approval is recorded as a new trust mechanism that needs an owner pick, and I found no record of that pick. (2) Which command values are covered: the item names worktreeSetup.commands and invariantChecks.commands, but I found no code that runs invariantChecks.commands today, while other command keys a project file can set (for example verify.checks) are also command-sensitive; 'changed command values' and 'a command key' do not say whether these are in. (3) Behaviour with nobody present: a ready plan runs to done without the owner, and the item does not say who approves, what an unapproved value does to a run or land (refuse or skip), or how first-time and owner-made changes are treated.

**Evidence**

> packages/execution/checkout/src/provision.rs:122-158 - worktreeSetup.commands are read from the main checkout's project config and run through sh -c (cmd on Windows) with no approval check in this path
> core/config-schema/invariantChecks.schema.yaml:9-15 - the key says its commands run at return and merge; it is project-settable and command-sensitive
> packages/config/rust/src/bundle.rs:19 - git grep over apps/ and packages/ found invariantChecks in Rust source only in the schema bundle list; no reader was found
> packages/session-host/contracts/head-permissions.v1.json:11 - protectedConfigPaths covers invariantChecks, worktreeSetup, verify, release and executor keys
> packages/session-host/rust/src/forwarder.rs:223-235 - that list guards config patches made by heads; this code does not check a pulled file
> core/config-schema/runner.schema.yaml:15-21 - default executor command and args are now global-only
> core/config-schema/verify.schema.yaml:32-37 - verify.checks is a project-settable command key read from the trusted main checkout
> plans/261202-1059-tier-1-identity-config-holder-lock-one-door/plan.md:181 - approval of pulled config commands is a new trust mechanism; owner pick
> plans/261021-1118-harden-low-layers-bottom-up/plan.md:293 - owner decision 61 (2b): digest approval p-8da4b370 stays later
> plans/reports/security-review-261022-0021-yaml-config-specs.md:169-170 - trust-on-change and the merge-gate hold were proposed as additions needing an owner choice

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Command values in a pulled project config run without anyone approving them
> 
> 
> # Why
> 
> `worktreeSetup.commands`, `invariantChecks.commands` and executor command/args come from the committed project file and run on the next `fgos run` or merge gate (`src/runner/worktree.mjs:142-150`, `src/runner/merge.mjs:1208-1246`). Proposed by the YAML/Config security review (additions 1 and 2): a per-machine approval of the command values' digest (like direnv `allow`), and parking a candidate for a person when its diff touches a `command` key. Runner policy, not part of the Config component. 2026-11-06: widened by the HARDEN T5 red-team finding R-3 (the same pulled file could also turn confinement off and replace executor commands, [report](../plans/reports/council-261104-1840-harden-t5-seat-redteam.md)). The confinement half is closed: a project file may only tighten confinement (`x-fgos-merge: tighten`, `config-confinement-lowered`, `runner.confinementPolicies` global-only; `e0e2e2851`, `8bf114ed4`). Executor `command`/`args` become global-only after each machine moves its values (HARDEN decision 64; branch `harden/t5-p04b`). The digest approval of `worktreeSetup`/`invariantChecks` commands stays open.
> 
> # Done when
> 
> Changed command values do not run until approved on that machine; a candidate touching a command key is parked, not auto-landed; tests for both.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Three points are open and need a person. (1) Owner go-ahead: the per-machine digest approval is recorded as a new trust mechanism that needs an owner pick, and I found no record of that pick. (2) Which command values are covered: the item names worktreeSetup.commands and invariantChecks.commands, but I found no code that runs invariantChecks.commands today, while other command keys a project file can set (for example verify.checks) are also command-sensitive; 'changed command values' and 'a command key' do not say whether these are in. (3) Behaviour with nobody present: a ready plan runs to done without the owner, and the item does not say who approves, what an unapproved value does to a run or land (refuse or skip), or how first-time and owner-made changes are treated.

Source: p-8da4b370
