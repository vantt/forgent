---
id: p-jctgbaw444
title: Signed signal entry on the gateway (moved from OSP phase 2)
status: proposed
priority: P2
area: fgos-gateway
dependsOn:
  - p-i33nf2avje
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Moved out of plan 261125-1125-orchestration-skeleton-players (its phase 2) by the owner on 2026-12-18 to the gateway-cluster work (p-i33nf2avje). Builds decisions OS-D8 (every outside entry goes through the one raise door and becomes an event first; a wake carries a trigger and a ref; the gateway has one signed webhook route that only calls the raise door; payload untrusted), OS-D16 (an outside party's answer enters through the raise door) and OS-D20 port 1 (the wake door of an outside UI), from discussion ds-yb4uz2p6hz-orchestration-skeleton. Scope: `fgos supervisor wake --trigger <kind> --ref <id>`; event kind `signal` raised only through `fgos supervisor raise --kind signal`; route `POST /v1/signals/{source}` outside the bearer token, inside the in-flight limit; config `gateway.signalSources` (default empty); an inbound adapter in the tick turning `{question, answer}` into `answer_external` with channel `signal:<source>`; a readiness doctor row; the route in the gateway API contract. No source adapter for a real product.

# Done when

A signed delivery raises exactly one event, also when sent twice or resent with a new delivery header; a bad signature raises nothing and returns 401; an unconfigured source, or one naming another project, returns 404; a body over 8 KiB returns 413; a signed answer from the asked party becomes `questions.answered` and one from another party is refused `answerer-mismatch`; a signal raised by another machine's store is left alone by this machine's adapter; `fgos supervisor wake --trigger x --ref y` records x and y on the wake; the gateway token still reads through the generalized reader. Proofs: `cargo test -p fgos-gateway webhook`, `cargo test -p fgos-supervision --test all queue`, `cargo test -p fgos --test supervision_verbs wake`, `cargo test -p fgos-config --test machine_files`, plus `fgos coding test run --base <branch point>`.

# Notes

Five changes from plans/reports/research-261218-1003-gateway-crossmachine-vs-osp-signals.md §5 (research on main 2a7676904b), folded in: (1) replay hole: the event id is `event_id("signal", source, sha256(raw body))`, the delivery id is data only (the delivery header is not covered by the HMAC); (2) generalize `fgos_config::machine::token::read` (packages/config/rust/src/machine.rs, hard-wired to TOKEN_FILE) into one named private-file reader under ~/.fgos/private/ with the same 0600/no-symlink/one-line checks; the token reads through it; secret file `gateway-signal-<name>`; no copy in webhook.rs, no wiring to the unsigned Secrets spec (note it there as a second machine-private secret file); (3) only the raising machine acts: the inbound adapter takes only `signal` events whose Event Store envelope `origin` is its own store (gateway-cluster D13, D19); (4) each `gateway.signalSources` entry names its Identity `project` id (D25) and the route refuses a source whose project this gateway does not serve; (5) the route is for non-fgOS sources only and is never used between fgOS machines (they use the Event Store and the connector, D10, D23); the HMAC check lives in one admission function that the future `gateway-admits-callers` module (D12) takes over. Placement under gateway-cluster (ds-64l3h22msc D1-D27): the route and webhook.rs belong to the gateway child of `fgosd` (crate apps/fgos-gateway kept), started by `fgos daemon start` once it replaces `fgos gateway` (D9); the inbound adapter runs in every serving machine's watcher tick and, once the event bus exists, is woken by the bus on a new `signal` event (D15) with the OS timer as floor (D8). Can be built on today's gateway and tick before the cluster lands, shaped so the split moves it without rework. The owner's earlier grant question (part a of the OSP plan's question) was never filed; opening this outside entry still needs its own owner grant before ready. Full refreshed phase text: git history of plans/261125-1125-orchestration-skeleton-players/phase-02-signal-entry.md (deleted when moved).
