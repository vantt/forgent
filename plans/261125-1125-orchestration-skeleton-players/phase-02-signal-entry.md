# Phase 2: Signal entry: wake reasons and the signed webhook route

Decisions: OS-D8 (one raise door; wake carries `--trigger <kind> --ref <id>`; the gateway has one signed webhook
route that only calls the raise door; payload is untrusted), OS-D16 (an outside answer enters through the raise door),
OS-D20 port 1 (the wake door of an outside UI). Aligned on 2026-12-18 with the paused gateway-cluster discussion
`ds-64l3h22msc` (D1-D27, not planned yet) and with the five changes of
`plans/reports/research-261218-1003-gateway-crossmachine-vs-osp-signals.md` §5. Waits on part a of the plan's owner
question. Runs after phase 8 (shared files).

## What this route is, and is not

The route is for **non-fgOS sources only** (an outside product, a portal, a CI service that cannot hold an fgOS
machine key). It is **never used between fgOS machines**: they exchange through the Event Store and, once built, the
gateway-cluster connector trusted by Identity pins (D10, D23). The HMAC check lives in **one admission function**,
which the future `gateway-admits-callers` module of the gateway (D12) takes over beside the bearer token and
Cloudflare Access, unchanged.

## Built today, shaped for the `fgosd` split

This phase builds on what exists (`apps/fgos-gateway`, the `fgos gateway` verb, the watcher tick and its OS timer). No
bus, connector or daemon work is done here. Where each piece goes when gateway-cluster is built:

| Piece built here | Today | Future home (gateway-cluster) |
|---|---|---|
| Route `POST /v1/signals/{source}`, `webhook.rs` | `apps/fgos-gateway`, started by `fgos gateway start` | the **gateway** child of `fgosd` (same crate, D7, D12); started by `fgos daemon start` (D9), no code move |
| HMAC admission function | `webhook.rs`, one function | the gateway's auth module, door `gateway-admits-callers` (D12) |
| `gateway.signalSources[].project` and the served-project check | compared with the one root this gateway serves (`.fgos/project.json` `projectId`) | the gateway's relay by project id (D25): the source's project picks the clone from `fgosd`'s registry |
| Named private-file reader | `packages/config` machine files (`~/.fgos/private/`) | unchanged: machine-scope config, read by the gateway child |
| Event kind `signal`, raised through `fgos supervisor raise` | Supervision raise door, Event Store | unchanged: the Event Store is the durable truth (D5) |
| Inbound answer adapter | `wiring/questions.rs`, run by the watcher tick on its timer | unchanged, run by every serving machine's tick (D19); acts only on its own machine's signals (D13); when the event bus exists, the bus wakes the tick on a new `signal` event (D15) instead of waiting for the timer, and the timer stays the floor (D8) |
| Doctor row | judged by the gateway's own check | moves with the gateway child |

## Inputs

- `packages/supervision/rust/src/queue.rs`: `RaisedEvent`, `COORDINATION_KINDS`, `Queue::raise` (a known id answers
  `Raised::Duplicate`), `Queue::fold` (computes this clone's store `origin`), `watcher::event_id`.
- `packages/event-store/rust/src/envelope.rs`: `Envelope.origin` names the store that wrote each event.
- `apps/fgos/src/wiring/supervision.rs`: `Verb::Wake` calls `run_wake(root, payload_root, "manual", "")`;
  `run_wake(root, payload_root, trigger, subject)` already passes `wake::Trigger { trigger, subject }`; the raise verb's
  parser; the tick and its tend steps.
- `apps/fgos-gateway/src/gateway.rs`: `build_router_with_cap` (routes nested under `/v1`; the `authenticated` router
  sits behind `require_token`), `run_verb_blocking`, `load_gateway_config`, which calls
  `fgos_config::machine::token::read`.
- `packages/config/rust/src/machine.rs`: `token::read` is hard-wired to `TOKEN_FILE` (0600, owner, no symlink, one
  line); its callers are `gateway.rs`, `relocate.rs` and `machine.rs` itself.
- `packages/questions/rust/src/usecase.rs` `answer_external(id, answerer, payload, channel)` and
  `docs/platform/questions/spec.md` §5.1.
- `core/config-standard/gateway.yaml`, `core/config-schema/gateway.schema.yaml`,
  `packages/distribution/contracts/doctor-registry.v1.json`, `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/questions.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/queue.rs`, `packages/supervision/rust/tests/queue.rs`,
`apps/fgos-gateway/src/gateway.rs`, `apps/fgos-gateway/src/webhook.rs` (new), `apps/fgos-gateway/src/lib.rs`,
`packages/config/rust/src/machine.rs`, `packages/config/rust/tests/machine_files.rs`,
`core/config-standard/gateway.yaml`, `core/config-schema/gateway.schema.yaml`,
`packages/distribution/contracts/doctor-registry.v1.json`, `packages/host-runtime/contracts/command-manifest.json`,
`docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`.

## Steps

1. `fgos supervisor wake --trigger <kind> --ref <id>`: pass both to `run_wake`; `manual` and an empty ref when absent,
   as today. Add the flags to the command manifest.
2. Raise door: event kind `signal`, raised only through `fgos supervisor raise --kind signal --ref <source>
   --body-hash <sha256 of the raw body> --delivery <id> --reason <body>`. Its id is
   `event_id("signal", source, body-hash)`: it comes from the signed bytes, so a captured delivery resent with a new
   delivery header is a `Duplicate`. The delivery id is kept as data on the event, never in the id. No head permission
   row allows `--kind signal` (the existing `args` allowlists already exclude it).
3. Named private-file reader: generalize `machine::token::read` into one reader of a named file under
   `~/.fgos/private/` with the same checks (regular file, 0600, no symlink, one valid line, value never in a
   refusal). `token::read` becomes that reader called with `TOKEN_FILE` and keeps its refusal code; no copy of the
   checks in `webhook.rs`, no wiring to the unsigned Secrets design.
4. Gateway route `POST /v1/signals/{source}` in `webhook.rs`, mounted outside `require_token` (the signature is its
   authentication) but inside the in-flight limit. Config `gateway.signalSources`: a list of `{ name, project, party,
   deliveryHeader, signatureHeader }`, default empty, so no source is open until configured; `project` is the
   Identity project id the source signals (D25). The secret of source `<name>` is `~/.fgos/private/gateway-signal-<name>`,
   read through step 3's reader. One admission function decides: an unknown source, or one whose `project` is not the
   project this gateway serves, is 404; a body over 8 KiB is 413; a missing or bad HMAC-SHA256 over the raw body
   (constant-time compare) is 401 and raises nothing. Then run the raise verb of step 2 as discrete argv (never a
   shell string); `Duplicate` answers 200 like `New`.
5. Inbound adapter in `wiring/questions.rs`, called by the tick: it takes only unhandled `signal` events whose
   envelope `origin` is this clone's own store (the machine that took the delivery acts; other machines see the
   folded event and leave it, D13). A body that parses as `{ "question": "q-...", "answer": {...} }` calls
   `answer_external` with channel `signal:<source>` and the answerer the source's configured `party` attests;
   accepted or refused, the event is marked handled with the outcome in its handled note. Any other body stays for
   the supervisor as data. No source adapter for a real product is built.
6. Doctor row (readiness, warning, no repair), judged by the gateway's own check: a configured source whose secret
   file is missing or too open, or whose `project` is not this project's id.
7. Document the route in the gateway API contract, with the two sentences of "What this route is, and is not".

## Verify

`cargo test -p fgos-gateway webhook`, `cargo test -p fgos-supervision --test all queue`,
`cargo test -p fgos --test supervision_verbs wake`, `cargo test -p fgos --test supervision_verbs signal`,
`cargo test -p fgos-config --test machine_files`, plus
`fgos coding test run --base <branch point>`. Pass: a signed delivery raises exactly one event; the same delivery
twice raises one; the same body with a new delivery header raises one (`Duplicate`); a bad signature raises nothing
and returns 401; an unconfigured source, or one naming another project, returns 404; a signed answer from the asked
party becomes `questions.answered` and one from another party is refused (`answerer-mismatch`); a `signal` event whose
origin is another store is left unhandled by this machine's adapter; the token reader's existing cases still pass
through the named reader; `wake --trigger x --ref y` records `x` and `y` on the wake.

## Rollback

Revert the phase commit. No source is configured by default, so the route is closed until one is added.
