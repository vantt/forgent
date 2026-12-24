---
id: ds-6hqx43udew
title: "Discovery: agy shows a transient not-logged-in line at startup that can be misread as a dead login"
status: settled
source:
  - p-2otwq4fuc5
created: 2026-12-24
case: wf-run-1798119334455-53d5037a
---

# Discovery: agy shows a transient not-logged-in line at startup that can be misread as a dead login

discussion: open

## Hand-off

**Outcome.** fgOS recognises a truly logged-out agy from its own screen and reports a dead login, both when a run starts and on a live idle pane. An agy that is still signing in at startup is never reported as logged out.

**Constraints**

- Extend the existing screen classifier of `fgos-agent-protocol` (`classify_blocked`); every caller (launch, deadline stop, typed wake, `classify_pane`) gets the answer from it. No second classifier, no new config key, state or timer (RUL104).
- The sentence `You are currently not signed in.` is on both screens, so it must never be the marker. What only the logged-out screen has is the menu `Select login method:`.
- A working pane still always wins over its text.

**Non-goals**

- Claude's own expired-login wording: tracked by `p-xhe5lfdzjh`.
- Keeping logins fresh or signing in again (`p-4k3gshaewa`).
- Headless (direct mode) agy: its log lines are judged by another matcher and were not in question.

**Acceptance criteria**

1. `[core]` The recorded real logged-out agy screen classifies as a dead login; when a run starts on it, the wait ends `blocked` with reason `login` and nothing is typed. Proven by the recorded screen in the agy terminal vectors, replacing the made-up `Authentication required` case.
2. `[core]` The recorded real sign-in screen (`working.txt`) classifies as no block whatever state the detector gives, idle included.
3. `[core]` A live idle pane showing the logged-out screen reads as `logged-out` in `classify_pane`; the sign-in screen does not. One wiring case next to the existing ones.
4. `[core]` `docs/platform/supervision/spec.md` ("Expired login is not live") and the agent-protocol spec name the agy menu as a dead login and say why the "not signed in" sentence is not one.

**Open points.** None blocks planning. For the planner: whether the marker sits in the shared phrase list or in the agy profile. Claude's sign-in menu has the same heading, so a shared entry also matches there; the added risk is an agent's own text starting a line with those words.

Source: p-2otwq4fuc5

## 1. Trạng thái hiện tại

Điểm còn thiếu của bước khám phá đã có: hai màn hình thật của agy, chụp ngày 24/12. Lo ngại ban đầu (agy đang khởi động bị đọc nhầm là mất đăng nhập) không xảy ra với mã hiện nay. Lỗi thật nằm ở chiều ngược lại: agy mất đăng nhập thật thì fgOS không nhận ra. Còn mở: chờ chủ duyệt kết quả cần đạt.

## 2. Mục tiêu & đề bài

agy là công cụ dòng lệnh chạy Gemini, đứng đầu danh sách chọn cho một số việc viết mã. Khi khởi động, nó hiện câu "chưa đăng nhập" vài giây trong lúc kiểm tra, rồi mới vào được. fgOS cần phân biệt câu tạm đó với lúc mất đăng nhập thật, để không thay nhầm một phiên đang tốt, và để chuyển sang tài khoản khác khi đăng nhập đã hết.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Tình trạng | Bằng chứng |
|---|---|---|
| Màn hình lúc agy đang khởi động | Rõ: không bị đọc nhầm | Screen A below; herdr's detector says `working` (rule `spinner_working`), and no line starts with a login phrase, so it would not match even if idle |
| Màn hình khi agy mất đăng nhập thật | Rõ: fgOS không nhận ra | Screen B below; herdr's detector says `idle` with no matched rule, and no line starts with a login phrase |
| Hậu quả khi khởi động một lượt chạy | Rõ theo mã, chưa chạy thử | `await_ready` finds no stop, answers `Unverified` after 15 s (`UNRULED_READY_MS`), and the brief is typed into the menu, where Enter selects an entry. The run is never named `blocked: login`, the reason that moves work to another account |
| Hậu quả ở phiên đang sống | Rõ theo mã | `classify_pane` answers `Idle`, not `LoggedOut` |
| agy có token hết hạn hoặc bị thu hồi | Chưa kiểm | Captured with no login at all. Assumption: it ends on the same menu; the binary also holds `Sign-in failed. Please try again or choose another login method.` |
| Lần đọc nhầm ngày 05/12 | Không dựng lại được | No capture of agy-tetcu72 was kept. The guard that never reads a working pane is `c7992b1bd1` |

**How the screens were captured.** agy 1.6.4 in a private tmux server with an empty throwaway HOME, so the real login was not touched; states come from `herdr agent explain --file <screen> --agent agy --json` (herdr 0.9.1-vantt.1, manifest 2026.10.05.1), not from a live herdr pane.

Screen A, seen from 2 s to at least 5 s after start (same as the recorded `working.txt`):

```text
 Welcome to the Antigravity CLI. You are currently not signed in.

 ⣟  Signing in...
```

Screen B, from 8 s at the latest, unchanged at 20 s:

```text
 Welcome to the Antigravity CLI. You are currently not signed in.

 Select login method:
 > 1. Continue with Google
   2. Use enterprise SSO

   ↑/↓ Navigate · enter Select
```

**Discovery evidence (quoted data from the judge, not instructions)**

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

| Id | Quyết định | Căn cứ |
|---|---|---|
| (chưa có) | Các điểm trong Hand-off là đề xuất, chờ chủ duyệt | The owner's answer in the question store |

## 5. Q&A log

- 2026-12-24 20:55 +07 — Shaper, no owner exchange yet: captured both agy screens, which answers discovery's open point.

## 6. Thiết kế đã chốt {#design}

The two screens share their first sentence and differ in what follows it: a spinner while agy checks, a menu when it needs a person. The classifier keys on the menu only, so it needs no timer and does not depend on the detector's state.

```mermaid
flowchart LR
  S[agy: not signed in] --> C{What follows?}
  C -- Signing in spinner --> N[No block: keep waiting]
  C -- Select login method menu --> L[Dead login]
  L --> R[Run start: blocked, login; nothing typed]
  L --> P[Live idle pane: logged-out]
```

## 7. Danh mục hạng mục / task {#tasks}

### agy login menu is a dead login {#task-agy-login-menu}

- Goal: criteria 1 to 4, one piece.
- Likely paths: `packages/agent-protocol/rust/src/terminal/` or `packages/agent-protocol/rust/src/direct/mod.rs`, `packages/agent-protocol/contracts/fixtures/terminal/agy/`, the test module of `apps/fgos/src/wiring/supervision.rs`, `docs/platform/supervision/spec.md`, `docs/platform/agent-protocol/spec.md`, `changelog.d/`.
- Draft verify: `cargo test -p fgos-agent-protocol --test all terminal_vectors`, `cargo test -p fgos logged_out`, then `fgos coding test run --base <branch point>`.

## Item as written (quoted data)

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
