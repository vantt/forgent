---
id: ds-llqawqpy3c
title: "Discovery: Ping the TEST lane when the per-CLI release check (H13) is confirmed (tests, priority low; source: HARDEN ledger hand-off `plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`, ledger rows H3 and H13)"
status: settled
source:
  - p-7pld4d5ka5
created: 2026-12-24
case: wf-run-1798081679291-9310f28e
---

# Discovery: Ping the TEST lane when the per-CLI release check (H13) is confirmed (tests, priority low; source: HARDEN ledger hand-off `plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`, ledger rows H3 and H13)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Record one line in the done TEST plan (the lane's durable receiver) with H13's final state, then close the ledger rows. The final state has moved past the item's text: owner decision q-pn42rofiwd A (2026-12-13) superseded the no-cache rule, so activation stamps the release and later host calls check file stats instead of re-hashing, with a full hash as fallback.

## 4. Quyết định đã chốt

**D1**

> State H13's final state from the 2026-12-13 decision and the current code, not from the item's 'no cross-process cache (81 Q4)' sentence, which is superseded.

**D2**

> Tell the TEST lane by writing the line in the TEST plan's H3 row (plan status done, no running session assumed); the ledger hand-off suggested a note in the TEST plan.

**D3**

> Do not drop H3's parked trigger when closing: the TEST plan says this row holds it. Re-measure one CLI call (fgos --help, fgos list, debug vs release host and addon) and record the figures with the line; if release still saves more than about 20% of CLI-file time, raise the option to the owner as a decision question, as the owner decided on 2026-10-21.

**D4**

> H13 covers the Rust host's release verification; whether the debug addon is still hashed in each test process was not checked here and is part of the re-measure.

**D5**

> Close HARDEN ledger rows H3 and H13 with one sentence each pointing at that line.

## Hand-off

**Outcome (the item as written)**

> Ping the TEST lane when the per-CLI release check (H13) is confirmed (tests, priority low; source: HARDEN ledger hand-off `plans/handoffs/harden-ledger-open-handoffs-20261118-1830.md`, ledger rows H3 and H13)
> 
> 
> # Why
> 
> H13 is done in part (the host no longer hashes itself; no cross-process cache by owner decision 81 Q4). H3 says whoever lands H13 owes the TEST lane a ping and none is recorded.
> 
> # Done when
> 
> The TEST lane is told H13's final state in one line; ledger rows H3 and H13 close.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> rg -q 'q-pn42rofiwd' plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/plan.md && rg -q 'q-pn42rofiwd' plans/261021-1118-harden-low-layers-bottom-up/plan.md

**Evidence**

> plans/backlog/p-7pld4d5ka5-ping-the-test-lane-when-the-per-cli-release.md:18 - done when TEST is told H13's final state in one line and ledger rows H3 and H13 close
> plans/261021-1118-harden-low-layers-bottom-up/plan.md:320 - H3: whoever lands H13 owes TEST a ping, tracked in p-7pld4d5ka5
> plans/261021-1118-harden-low-layers-bottom-up/plan.md:326 - H13 recorded on 2026-11-18 as done in part, with no cross-process cache
> plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/plan.md:56 - H3 waits on H13 and backlog row p-7pld4d5ka5 holds the trigger
> plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/plan.md:149 - the trigger: re-measure, and ask the owner if release still saves more than about 20% of CLI-file time
> plans/261020-1757-test-governance-port-inventory-and-slow-file-extraction/plan.md:5 - the TEST plan is status done
> docs/platform/host-invocation-routing/spec.md:246 - 2026-12-13, q-pn42rofiwd A: release verified once and read by stat afterwards; supersedes the no-cache rule
> apps/fgos/src/legacy_exec.rs:129 - the host accepts on the activation stamp and falls back to hashing

Source: p-7pld4d5ka5

discussion: settled
