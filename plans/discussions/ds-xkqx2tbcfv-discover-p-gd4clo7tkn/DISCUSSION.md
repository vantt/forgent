---
id: ds-xkqx2tbcfv
title: "Discovery: Run the phase 7 and 11 global config cleanups on fg-server and design-lap (invocation config debt left open when that plan closed)"
status: settled
source:
  - p-gd4clo7tkn
created: 2026-12-25
case: wf-run-1798165509771-4a4f97ad
---

# Discovery: Run the phase 7 and 11 global config cleanups on fg-server and design-lap (invocation config debt left open when that plan closed)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The scope is settled. On each of fg-server and design-lap: back up ~/.fgos/config.yaml, read the baseline, run the phase 7 and phase 11 global writes, re-read and compare, and restore the backup on any binding change. No repository code changes. The current config of the two machines was not inspected (not reachable from here); the baseline read on each machine settles it. design-lap has machine-local changes to global invocation lists, so a list is unset only where config check reports it as redundant there.

## 4. Quyết định đã chốt

**D1**

> Phase 7 writes: fgos config unset runner.executors.claude.invocations and runner.executors.gemini.invocations (--global), fgos doctor --fix --only config-remove-empty-provider-accounts, then fgos config unset runner.providers --global for empty shells.

**D2**

> Phase 11 write: fgos config unset runner.executor --global, only once the machine's activated release contains 8a230fb22c (the phase 9 mount).

**D3**

> D4 (owner 2026-11-17) applies per machine: unset the global lists only after every activated workspace there runs the current standard.

**D4**

> Unset an invocation list only where fgos config check reports config-redundant-value for it; a list that differs is kept and reported.

**D5**

> A confined head cannot write ~/.fgos, so an unconfined session on each machine does the writes (on fg-server2 the owner ran phase 7). The earlier permission q-w6mxu4h26o covered fg-server2 only, so the plan has to ask for these two machines.

## Hand-off

**Outcome (the item as written)**

> Run the phase 7 and 11 global config cleanups on fg-server and design-lap (invocation config debt left open when that plan closed)
> 
> 
> # Why
> 
> Plan 261117-0833 cleaned the global config only on this machine.
> 
> # Done when
> 
> The two cleanups ran from a session on each of fg-server and design-lap.
> 
> # Notes
> 
> Opened by the secretary at a lead's request (named debt). Evidence: plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md, section Named debt, first item

**Verify command**

> test -r "$HOME/.fgos/config.yaml" && ! grep -qE '^  (executor|providers):' "$HOME/.fgos/config.yaml" && out=$(fgos config check --json) && ! printf '%s' "$out" | grep -qE 'runner\.executors\.(claude|gemini)\.invocations|runner\.providers'

**Evidence**

> plans/261117-0833-standardize-invocation-and-account-config/reports/phase-13-closing.md:45 - no session ran on fg-server or design-lap; the phase 7 and 11 global cleanups are still owed there
> plans/261117-0833-standardize-invocation-and-account-config/phase-07-owner-gated-cleanups.md:42 - phase 7 argvs, with baseline, backup, re-read and rollback
> plans/261117-0833-standardize-invocation-and-account-config/phase-11-drop-global-default-executor-launch.md:35 - phase 11 argv
> plans/261117-0833-standardize-invocation-and-account-config/reports/phase-07-fg-server2-cleanup.md:32 - the confined seat sees ~/.fgos as read-only; the owner ran the writes
> plans/261117-0833-standardize-invocation-and-account-config/phase-08-split-gemini-pool-for-capped-account.md:69 - design-lap added credentialStore.files to agy-cli-bwrap
> plans/261205-1709-stabilize-install-and-other-projects/plan.md:88 - the cleanups run in ~/.fgos on other machines; no repository change

Source: p-gd4clo7tkn

discussion: settled
