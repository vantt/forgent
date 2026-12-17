# Phase 2: Signal entry: wake reasons and the signed webhook route

Decisions: OS-D8 (one raise door; wake carries `--trigger <kind> --ref <id>`; the gateway has one signed webhook
route that only calls the raise door; event id from source plus delivery id; payload is untrusted), OS-D16 (an
outside answer enters through the raise door), OS-D20 port 1 (the wake door of an outside UI). Waits on part a of the plan's owner question.
Runs after phase 8 (shared files).

## Inputs

- `packages/supervision/rust/src/queue.rs`: `RaisedEvent`, `COORDINATION_KINDS`, `Queue::raise` (a known id answers
  `Raised::Duplicate`), `watcher::event_id`.
- `apps/fgos/src/wiring/supervision.rs`: `Verb::Wake` calls `run_wake(root, payload_root, "manual", "")`;
  `run_wake(root, payload_root, trigger, subject)` already passes `wake::Trigger { trigger, subject }`; the raise verb's
  parser; the tick and its tend steps.
- `apps/fgos-gateway/src/gateway.rs`: `build_router_with_cap` (routes nested under `/v1`; the `authenticated` router
  sits behind `require_token`), `run_verb_blocking`, `load_gateway_config` (the 0600 token-file loader under
  `~/.fgos/private/`).
- `packages/questions/rust/src/usecase.rs` `answer_external(id, answerer, payload, channel)` and
  `docs/platform/questions/spec.md` §5.1.
- `core/config-standard/gateway.yaml`, `core/config-schema/gateway.schema.yaml`,
  `packages/distribution/contracts/doctor-registry.v1.json`, `docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/questions.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/queue.rs`, `packages/supervision/rust/tests/queue.rs`,
`apps/fgos-gateway/src/gateway.rs`, `apps/fgos-gateway/src/webhook.rs` (new), `apps/fgos-gateway/src/lib.rs`,
`core/config-standard/gateway.yaml`, `core/config-schema/gateway.schema.yaml`,
`packages/distribution/contracts/doctor-registry.v1.json`, `packages/host-runtime/contracts/command-manifest.json`,
`docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml`.

## Steps

1. `fgos supervisor wake --trigger <kind> --ref <id>`: pass both to `run_wake`; `manual` and an empty ref when absent,
   as today. Add the flags to the command manifest.
2. Raise door: event kind `signal`, raised only through `fgos supervisor raise --kind signal --ref <source>
   --delivery <id> --reason <body>`; its id is `event_id("signal", source, delivery)`, so a replay is a duplicate.
   No head permission row allows `--kind signal` (the existing `args` allowlists already exclude it).
3. Gateway route `POST /v1/signals/{source}` in `webhook.rs`, mounted outside `require_token` (the signature is its
   authentication) but inside the in-flight limit. Config `gateway.signalSources`: a list of `{ name, party,
   deliveryHeader, signatureHeader }`, default empty, so no source is open until configured. The secret of source
   `<name>` is the file `~/.fgos/private/gateway-signal-<name>`, read with the same loader and checks as the gateway
   token. Verify HMAC-SHA256 over the raw body in constant time; a missing or bad signature is 401 and raises
   nothing; an unknown source is 404; a body over 8 KiB is 413. Then run the raise verb of step 2 as discrete argv
   (never a shell string); `Duplicate` answers 200 like `New`.
4. Inbound adapter in `wiring/questions.rs`, called by the tick: an unhandled `signal` whose body parses as
   `{ "question": "q-...", "answer": {...} }` calls `answer_external` with channel `signal:<source>` and the answerer
   the source's configured `party` attests; accepted or refused, the event is marked handled with the outcome in its
   handled note. Any other body stays for the supervisor as data. No source adapter for a real product is built.
5. Doctor row (readiness, warning, no repair), judged by the gateway's own check: a configured source whose secret
   file is missing or too open.
6. Document the route in the gateway API contract.

## Verify

`cargo test -p fgos-gateway webhook`, `cargo test -p fgos-supervision --test all queue`,
`cargo test -p fgos --test supervision_verbs wake`, plus `fgos coding test run --base <branch point>`. Pass: a signed
delivery raises exactly one event, the same delivery twice raises one; a bad signature raises nothing and returns 401;
an unconfigured source returns 404; a signed answer from the asked party becomes `questions.answered` and one from
another party is refused (`answerer-mismatch`); `wake --trigger x --ref y` records `x` and `y` on the wake.

## Rollback

Revert the phase commit. No source is configured by default, so the route is closed until one is added.
