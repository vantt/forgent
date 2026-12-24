---
id: ds-6hqx43udew
title: "Discovery: agy shows a transient not-logged-in line at startup that can be misread as a dead login"
status: open
source:
  - p-2otwq4fuc5
created: 2026-12-24
case: wf-run-1798119334455-53d5037a
---

# Discovery: agy shows a transient not-logged-in line at startup that can be misread as a dead login

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The reported misclassification is not reproduced from the sources examined. The pane classifier matches a login phrase only at the start of a line (after an error/warning/fatal label) and reads only an idle live pane. The recorded agy sign-in screen says 'You are currently not signed in.' with a 'Signing in...' spinner, which matches no phrase and is recorded as state working. A real agy startup log prints 'You are not logged into Antigravity' many times before 'Auth succeeded', but those are glog lines that start with other text, so the pane matcher does not match them.

**Open: the missing point**

> A real agy pane capture, with herdr state, of (1) the transient not-logged-in line the owner saw at startup and (2) a truly logged-out agy. Without them it is unknown whether the pane classifier ever flags a live agy head, or whether it detects a logged-out agy at all (the second half of Done-when). The only logged-out screen fixture found, 'Authentication required', is a generic wording and not a recorded logged-out agy.

**Evidence**

> apps/fgos/src/wiring/supervision.rs:1697-1739 - classify_pane reads the screen only for an idle live pane, last 6 non-empty lines, via adapter classify_blocked
> packages/agent-protocol/rust/src/terminal/mod.rs:401-415 - classify_blocked returns Login when a line passes screen_login
> packages/agent-protocol/rust/src/direct/mod.rs:140-197 - screen_login requires the line to start with a LOGIN_PHRASES entry; capture_login (direct mode) matches anywhere on a line
> packages/agent-protocol/contracts/fixtures/terminal/agy/working.txt:8-10 - 'You are currently not signed in.' then 'Signing in...'
> packages/agent-protocol/contracts/fixtures/terminal/agy/vectors.json:449 - that sign-in spinner was recorded on herdr with state working
> packages/agent-protocol/contracts/fixtures/terminal/agy/vectors.json:123-144 - the logged-out case uses 'Authentication required', described as standard login wording
> docs/platform/agent-coordination/verification/architecture-advisory-panel/proofs/P01.3/runs/4-alternative-shaper-raw.log:11-59 - 'You are not logged into Antigravity' repeats at startup; line 58 says 'Auth succeeded'
> packages/agent-protocol/rust/src/terminal/mod.rs:474-506 - the launch path (start banner, ready gate) also calls classify_blocked through screen_stop, so a startup line can matter there as well as in classify_pane

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> agy shows a transient not-logged-in line at startup that can be misread as a dead login
> 
> 
> # Why
> 
> agy prints not logged in, runs a check, then the line disappears; owner confirmed 2026-12-05 agy-tetcu72 is logged in. The pane login classifier (LOGIN_PHRASES / classify_pane, docs/platform/supervision/spec.md) can flag a live agy head as needing login.
> 
> # Done when
> 
> a fresh agy pane during its startup check is not classified dead-login, and a truly logged-out agy still is, with one proof.
> 
> # Notes
> 
> Source: supervisor request, owner confirmation 2026-12-05.

**Open point**

> A real agy pane capture, with herdr state, of (1) the transient not-logged-in line the owner saw at startup and (2) a truly logged-out agy. Without them it is unknown whether the pane classifier ever flags a live agy head, or whether it detects a logged-out agy at all (the second half of Done-when). The only logged-out screen fixture found, 'Authentication required', is a generic wording and not a recorded logged-out agy.

Source: p-2otwq4fuc5
