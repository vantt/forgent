---
id: ds-zmplmbuxvu
title: "Discovery: agy shows a transient not-logged-in line at startup that can be misread as a dead login"
status: paused
source:
  - p-2otwq4fuc5
created: 2026-12-24
case: wf-run-1798119272948-b8219df6
---

# Discovery: agy shows a transient not-logged-in line at startup that can be misread as a dead login

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The pane check reads an idle live pane once, so a brief login line could be reported as logged-out. The only agy startup sign-in capture found does not match the matcher and is reported as working, so it does not reproduce the misread.

**Open: the missing point**

> (1) The exact agy startup line that was misread, the herdr agent status while it showed, and how long it stayed. (2) The screen of a truly logged-out agy pane and whether the current matcher detects it. A live capture of both with `fgos session read` would settle these.

**Evidence**

> apps/fgos/src/wiring/supervision.rs:1699-1739 - the screen is read only for a live idle pane, once, over the last 6 non-empty lines; fatal: lines are dropped
> packages/agent-protocol/rust/src/direct/mod.rs:189-197 - a terminal line matches only if it starts with a login phrase after an optional error/warning/fatal label
> packages/agent-protocol/contracts/fixtures/terminal/agy/working.txt:7 - the recorded agy startup screen says 'You are currently not signed in' then 'Signing in...', which by reading the matcher does not match
> packages/agent-protocol/contracts/fixtures/terminal/agy/vectors.json - vector working-spinner-screen-keeps-waiting records that startup screen as state working (rule spinner_working), so the pane check would not read it
> packages/agent-protocol/contracts/fixtures/direct/agy/vectors.json - 'You are not logged into Antigravity' is recorded only mid-line in headless log output, not on a terminal screen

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

> (1) The exact agy startup line that was misread, the herdr agent status while it showed, and how long it stayed. (2) The screen of a truly logged-out agy pane and whether the current matcher detects it. A live capture of both with `fgos session read` would settle these.

Source: p-2otwq4fuc5
