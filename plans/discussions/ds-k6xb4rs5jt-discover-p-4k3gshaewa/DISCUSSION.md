---
id: ds-k6xb4rs5jt
title: "Discovery: Accounts stay fresh before their login expires and rotate correctly, so every provider stays usable in the system"
status: settled
source:
  - p-4k3gshaewa
created: 2026-12-24
case: wf-run-1798115008822-3ac4c8ed
---

# Discovery: Accounts stay fresh before their login expires and rotate correctly, so every provider stays usable in the system

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Refresh-ahead already renews a near-expiry login for a leased seat and for accounts with running heads. Remaining gaps: account ranking holds no expiry or renewal-failure fact; a run refused for a login that expires before the seat timeout is not moved to the next account (open row p-73gjgsa63q); the keeper does not refresh idle accounts, so nothing checks that each provider keeps one usable account; API-key and agy logins have no readable expiry in current code. All four are settled by the item text, existing rules or planning work.

## 4. Quyết định đã chốt

**D1**

> Recommended for planning, not locked: reuse refresh_ahead and its window (max of 60 minutes and probe timeout plus 5 minutes, widened to the seat timeout); add no second renewal mechanism.

**D2**

> Recommended: a login that cannot cover the seat and cannot be renewed makes the walk take the next account before any seat starts; plan this with p-73gjgsa63q.

**D3**

> Recommended: extend the keeper's login rule from accounts with running heads to every enabled configured account, and report a provider with no usable account, since a dead refresh token needs a person to log in.

**D4**

> Recommended: an API-key login has no expiry and is never judged expired; planning decides whether to teach the layout to read agy expiry or rely on the probe for agy.

**D5**

> The one live week is a live-proof criterion and does not block merge.

## Hand-off

**Outcome (the item as written)**

> Accounts stay fresh before their login expires and rotate correctly, so every provider stays usable in the system
> 
> 
> # Why
> 
> Owner 2026-12-20 (ds-paus4buons round 18, goal seat and account lifecycle stable): always keep account freshness and rotate accounts correctly so each kind of provider stays alive. Today an expired login is only detected after the fact, from the agent CLI dead-login wording on a live pane (supervision spec, Expired login is not live); no open row keeps accounts fresh ahead of expiry or checks that each provider keeps at least one usable account.
> 
> # Done when
> 
> Each configured provider keeps at least one account whose login is fresh; a login nearing expiry is refreshed or rotated before a seat binds it; a seat never binds an expired or quarantined account; proved by tests and one live week with no seat bound to an expired login.
> 
> # Notes
> 
> Goal: seat and account lifecycle stable (strategic theme GB), facet account freshness and rotation. Related rows: p-73gjgsa63q, p-kijsxfuiy5, p-zyxiffe2kh, p-ufgicxjfij, p-hajxjxbhzu.

**Verify command**

> cargo test -p fgos-execution-engine -p fgos-execution -p fgos-seat-binding -p fgos-supervision -p fgos

**Evidence**

> packages/execution/engine/src/assignment_runner/lease.rs:425 - renew_leased_login renews a near-expiry login once for a selected lease and never blocks dispatch
> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:170 - refresh-ahead window and layouts; API key and agy layouts are left as they are
> packages/seat-binding/rust/src/rank.rs:890 - readiness rule is disabled, no login store, quarantined, failed probe; no expiry
> packages/seat-binding/rust/src/model.rs:476 - AccountFacts carries no expiry or renewal fact
> docs/platform/supervision/spec.md:111 - keeper calls refresh-ahead once per account that has a running head
> apps/fgos/src/wiring/supervision.rs:2338 - KeeperLogins.refresh treats renewed, skipped and fresh as success
> plans/backlog/p-73gjgsa63q-a-claude-run-that-fails-credential-provisioning-is-bound-to-the-same-account-again.md:21 - next-account-on-refusal is open and unmet

Source: p-4k3gshaewa

discussion: settled
