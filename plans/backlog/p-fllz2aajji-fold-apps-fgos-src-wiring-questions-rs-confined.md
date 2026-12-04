---
id: p-fllz2aajji
title: Fold `apps/fgos/src/wiring/questions.rs` confined routing (it keys on the socket variable) onto the host's one confined arm (supervision, host; priority low; follow-up from plan 261118-1045 phase 16, decision PS-20)
status: done
priority: P3
area: host-surface
created: 2026-11-21
---

# Why

The host sends a confined call of a verb named in `head-request.v1.json` through `head_client::request_head`; the questions wiring still has its own confined routing.

# Done when

One confined arm in the host serves every confined verb, including `questions`, and the second routing in `questions.rs` is deleted with its callers moved.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261204-0915-tier-9-surface phase 10, landed at 272db3fbae (2026-12-04). `supervision::confined_request` is the host's one confined arm: it reads the socket from `HEAD_SOCKET_ENV`, retries a `busy` answer (`BUSY_RETRIES`/`BUSY_PAUSE`/`retry_busy`, moved there from `questions.rs`) and returns the reply's data or the socket's refusal. `send_confined` and the questions write path both call it — `questions.rs` keeps only `head_call` and the answer projection, and its own socket routing, `HEAD_SOCKET_ENV`, `BUSY_RETRIES`, `BUSY_PAUSE`, `retry_busy`, `through_socket` and the busy-retry test are deleted with the callers moved. The retry behaviour is still owned by one proof each for the two callers: `supervision.rs::a_busy_reply_is_retried_three_times_and_any_other_refusal_is_not` for the arm itself and `apps/fgos/tests/questions_head.rs::a_confined_ask_retries_a_busy_reply_over_its_request_socket_and_a_route_refusal_keeps_its_exit_category` for the questions write path over it; `docs/platform/supervision/spec.md` records the single arm.
