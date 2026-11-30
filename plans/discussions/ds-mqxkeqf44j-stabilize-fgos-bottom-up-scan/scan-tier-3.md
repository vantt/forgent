# Tier-3 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3). Spot-checked by the shaper: G1 (packages/session-host absent from components.yaml), branch fix/codex-hook-trust landed as 280abf6842, D1 questions crate imports infra crates.

## Tier-3 scan results (read-only, nothing changed)

**Scope used.** I took the seven tier-3 components from `packages/component-authority/model/components.yaml`, using their `paths` plus `source`. I added one directory the model leaves out: `packages/session-host/`. No component's `paths` or `source` covers it, but the session-host spec (`docs/platform/session-host/spec.md:8`) names it as session-host's code (see G1).

Five files in `src/session-host/` are per-file exceptions moved to tier 5: `head-start`, `head-request`, `head-list` and `head-stop` (use-case), and `head-grants` (kernel). Rows that only change those files belong to tier 5 and are left out here. The only tier-3 files left in `src/session-host/` are `client.mjs`, `head-plan.mjs`, `head-request-client.mjs` and `head-grants.mjs`. Nothing below repeats the tier-0 scan.

Lens tags in the table use these short forms:
- event-store, observe, agent-context-engine (ACE): `3/infra/none*/core`
- session-host: `3/infra/launcher*/core`
- questions: `3/domain/router*/core`
- agent-protocol: `3/infra/driver*/core`
- agent-start-context (ASC): `3/infra/launcher*/core`

`*` means the ring is inferred, because the model has no ring field yet.

## Items

| id | kind | component | stack/hex/ring/domain | origin (+how) | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-cz7myhbnxu | row | event-store (dead entries sat in `packages/git/node-addon`, tier 2) | 3/infra/none*/core | 2026-11 (-S → 11-15) | already-done-on-main | `0ca974fa3f` (11-15) deleted `sync`/`exportJsonl` from `node-addon/src/event_store.rs` and `src/event-store/native.mjs`. `38815ffc98` (11-15) retired `hotRecordClear`. `rg exportJsonl\|hotRecordClear` finds nothing. Proof file: `test/event-store/facade.test.mjs` | lowest tier is really git (2) | – | close-with-evidence |
| p-duxnm52lzh | row | event-store (+observe) | 3/infra/none*/core | 2026-10 (-S → 10-25; the 11-25 date in the row is an update note) | half-done | Part 1 is done: `42ec122c5a`, `src/event-store/maintenance.mjs:65-72,105-106`, test `triggers.test.mjs:248` "a seal child with no host…". Part 2 (throttle) is missing: `src/observe/invocation-fault-log.mjs` only caps the log, and the row's own update counts 2740 records | – | – | real-work S |
| p-nhbmjkc4nu | row | event-store | 3/infra/none*/core | 2026-11 (created 11-29) | open | `run-supervisor/contracts/head-request.v1.json:243` says "questions answer is not retried". `apps/fgos/src/wiring/questions.rs:1034` maps `event-store-lock-timeout` to exit 7 | spans tier 4 (busyTickets) | owner answers typed during lock contention | real-work S |
| p-pn4q63tcf5 | row | event-store | 3/infra/none*/core | 2026-11 (created 11-19) | open | `event-store/rust/src/identity.rs:71-73` calls `durable-file/rust/src/lib.rs:442-453` `sweep_stale_temps`. At `:452`, `remove_file` does not tolerate NotFound. That this is the race is unverified | if confirmed, tier 0 owns the fix | – | real-work S |
| p-zsy3fmbcpd | row | event-store | 3/infra/none*/core | 2026-10 (-S → 10-25) | open | `src/event-store/native.mjs:11` is Linux-only. `lifecycle.rs:20` defines `UNSUPPORTED_PLATFORM`. No `F_FULLFSYNC` anywhere | – | Work verbs on macOS | real-work L |
| p-nykfevjxqf | row | event-store | 3/infra/none*/core | 2026-10 (created 10-25) | open | The event-store crate does not depend on fgos-secrets. No `RedactionSet` or masking in `packages/event-store/rust/src` | may touch secrets (tier 1) | – | real-work M |
| p-uys2d2jgrm | row | event-store | 3/infra/none*/core | 2026-11 (-S → 11-15) | open | `apps/fgos/src/wiring/events.rs:484-494` still matches on a substring | – | – | real-work S |
| p-3sy6timboa | row | observe | 3/infra/none*/core | 2026-11 (-S → 11-18) | open | `observe/rust/src/sources/invocation_faults.rs:3,31` still reads `.fgos/logs/invocation-faults.jsonl` | – | – | real-work M |
| p-6aljlkph2p | row | observe | 〃 | 2026-11 (-S → 11-18) | open | `metrics_cli/snapshot.rs:5` still writes `observe.snapshot.v1` shards | – | – | real-work M |
| p-o4uzgelsb5 | row | observe | 〃 | 2026-11 (-S → 11-18) | open | `case_journal.rs:3` still writes `.fgos/observe/cases/*.jsonl` | – | – | real-work M |
| p-w7xxmhttze | row | observe | 〃 | 2026-11 (-S → 11-18) | open | `eval_journal.rs:1` still writes `.fgos/observe/evals/` | – | – | real-work M |
| p-l5qm6qo5zu | row | observe | 〃 | 2026-11 (-S → 11-18) | open | `contract.rs:57` `Observation` and `:86` `ObservationSource` are still there. `WorkSource` lives in `work-state/rust/src/event_reader.rs` | waits on tier 7 | – | real-work M |
| p-aq4i5usrzn | row | observe | 〃 | 2026-11 (-S → 11-18) | open | `metrics_cli/runs.rs` (89 lines) and `discussions.rs` (460 lines) never call the query engine | – | – | real-work M |
| p-opi2umm5iy | row | observe | 〃 | 2026-11 (created 11-18) | open | `friction_cli.rs` has no `--check` | – | – | real-work S |
| p-slkn4zybwm | row | observe | 〃 | 2026-11 (created 11-18) | open | `friction.rs:86,502-520` only truncates the detail, it does not redact it. `.fgos/observe/friction/pid-2016389.jsonl` is tracked by git. Plan 261122-2110 phase 3 may cover this (unverified) | – | – | real-work M (or merge into plan 261122-2110) |
| p-sx2aps3heh | row | observe | 〃 | 2026-11 (created 11-18) | open (the owner deferred it) | No price table found in observe | – | owner decision | real-work M |
| p-wyxefmikmt | row | observe | 〃 | 2026-11 (-S → 11-18) | open | No OTLP or OpenTelemetry code in observe | – | – | real-work L |
| p-mqxnwwhnf4 | row | observe (ownership unverified) | 〃 | 2026-11 (created 11-26) | open | No per-cause time report exists | – | – | real-work L |
| p-kmavlfevvu | row | observe | 〃 | 2026-11 (created 11-22) | already-done-on-main (its Done-when only asks for a shaped discussion) | `ds-abplbwphmm` is `status: settled`. Plan 261122-2110 was written in `0415a2f356` | – | – | close-with-evidence (the work lives in plan 261122-2110) |
| p-fgnwt6jtns | row | session-host | 3/infra/launcher*/core | 2026-11 (created 11-29) | open | No capture recorded in the session-host spec | the spec directory is outside the model's paths | – | real-work S |
| p-tep6reiuef | row | session-host | 〃 | 2026-11 (created 11-26) | open | Diagnosis only. The socket is served by run-supervisor (tier 4), so the owning component is unverified | – | shapers who lose the socket write in the main checkout | real-work M |
| p-lkbkcthzmi | row | session-host (+session-rotation, tier 2) | 〃 | 2026-11 (created 11-23) | half-done | The threshold is in the spec (`:146,172`) and in `core/config-standard/sessionRotation.yaml:9`. The stop trace records the measured context level. Commit `cb2757d10b`. Still missing: the token cost of one rotation, and the owner's decision | – | owner decision | real-work S |
| p-auypprszfz | row | session-host (rotation code: uncovered crate and tier-2 `rotate.mjs`) | 〃 | 2026-11 (created 11-22) | half-done | Rotation at a weekly quota near the limit, plus quarantine, exists: `cb2757d10b`, `rotation/decide.rs:12-38`, spec `:172`. Still missing: rotating on a provider quota stop, and one pool shared by heads and workers (seat-binding, tier 5) | may be owned by tier 2 | waits on p-kghvlvmj6s and p-hzzcgzhrv6 | real-work M |
| p-b4bf2p4iv7 | row | session-host (`head-plan.mjs`) | 〃 | 2026-11 (created 11-29) | already-done-on-main | `cbfe96b1b8` and `a629b73880` (11-30). `src/session-host/head-plan.mjs:200-230`. Test `head-plan.test.mjs:133` | – | – | close-with-evidence |
| p-7voq66pfrn | row | session-host (`head-plan.mjs`) | 〃 | 2026-11 (created 11-22) | open | `head-plan.mjs:239-255`: `discussionOfHead` binds a planner to discussions only | – | owner pick | real-work M |
| p-ufv3u65p3s | row | session-host (`head-plan.mjs`) | 〃 | 2026-11 (created 11-29) | open | `head-plan.mjs:240` refuses any head bound to a plan directory | – | drafts reaching ready | real-work M (could merge with p-7voq66pfrn) |
| p-wgbzcazoak | row | questions | 3/domain/router*/core | 2026-11 (-S → 11-18) | open | `src/state/decision-question.mjs` still exists. `work-questions` is still in `apps/fgos/src/wiring/questions.rs` and `doctor/bridge.rs` | spans tier 7 | – | real-work L |
| p-hmgeirtvfb | row | agent-protocol (+runner) | 3/infra/driver*/core | 2026-11 (created 11-17) | open | `terminal/codex.rs:19` `start_banners: &[]`: there is no update-banner marker. The runner parts are unverified | – | – | real-work M |
| p-s3wbwcczts | row | agent-protocol (+run-supervisor) | 〃 | 2026-11 (created 11-17) | half-done | `280abf6842` (11-17): `codex.rs:20` `setup_markers: &["hooks need review"]`, vector at `codex/vectors.json:707`, `trust_store.rs:1011-1013` handles `commandWindows`, test `controller_trust_store.rs:139`. The live fg-server2 run is unverified | – | – | close-with-evidence once the live run is recorded |
| p-lbmjxsrhaq | row | agent-protocol | 〃 | 2026-11 (created 11-29) | open | The claude fixtures for 2.1.332 include no multi-line draft cut off with an ellipsis | – | – | real-work S |
| p-y3umlovk73 | row | ACE | 3/infra/none*/core | 2026-11 (created 11-25) | already-done-on-main (the "ASC is ACE's only reader" clause is unverified) | Plans 261125-1631 and 261125-2041 are `done` (`d32c5cc278`). `506994da28`. Tests `check.rs:324` and `store.rs:519` (NearDuplicate), `repository_units.rs:31` | – | – | close-with-evidence |
| p-pwk2jfpvqv | row | ACE (+ASC) | 〃 | 2026-11 (created 11-28) | open | Discussion `ds-2la64d7syu` is still open | – | – | real-work L |
| p-qu6inz54uz | row | ACE (contracts across tiers) | 〃 | 2026-11 (created 11-26) | open | Needs a shaped decision first | spans tier 7 | – | real-work M |
| p-25q7tz6jtt | row | ASC | 3/infra/launcher*/core | 2026-11 (created 11-22) | already-done-on-main | `ds-2d55ty37zz` is settled. Plan 261122-1946 is `done`. Crate added in `1c68c51160` (11-27). Test `agent-start-context/rust/tests/compose_vectors.rs` | – | – | close-with-evidence |
| p-yrhsr6wf7v | row | ASC (+ACE) | 〃 | 2026-11 (created 11-27) | open | Waits on the measurement in p-oisgk74z6a | – | – | real-work M |
| 261130-0840 | plan (running) | session-host, questions | 3/infra/… | 2026-11 | half-done | Phases 1 and 3 landed (`22d256bf51`, `db31566826`, `9576d9431d`). Phase 4 is still marked "running" but already landed (`a629b73880`). Phase 6, the session-host spec, is still a draft | – | p-b4bf2p4iv7 | real-work S (finish phase 6, fix the phase table) |
| 261130-0940 | plan (running) | ACE | 3/infra | 2026-11 | half-done | Phase 1 (`store.rs`) is `ready`. Branch p01 holds 2 commits not on main (`bd54bb0168`, `5aa1ac01b2`) | – | phase 3 | real-work S (in flight) |
| 261122-2110 | plan (draft) | observe (+session-host grants) | 3/infra | 2026-11 | open | `observe/rust/src/private_detail.rs` does not exist | – | p-slkn4zybwm | real-work L |
| 261125-2137 | plan (draft) | session-host (phase 7, `head-grants`) | 3/infra | 2026-11 | open | Footprint is `src/session-host/**` and `packages/session-host/**`. Nothing has landed | – | – | real-work S for the tier-3 part |
| 261016-1306 | plan (draft) | observe | 3/infra | 2026-10 | already-done-on-main (tier-3 part) | `8549e77f1d` (10-17): `store_lock.rs:59-67` uses `fgos_holder_lock` | stale draft | – | close the tier-3 part with evidence |
| 261106-1216 | plan (running) | event-store | 3/infra | 2026-11 | already-done-on-main (tier-3 part) | Phase 01 landed in `26cac4ef4`. Only phase 09 (WORK, tier 7) is open | – | – | none in tier 3 |
| 261114-2051 | plan (running) | event-store, observe | 3/infra | 2026-11 | already-done-on-main (tier-3 part) | Step S3 (`events`) landed in `5723d8453`. What remains is S6b and S7 (tiers 6-7) | – | – | none in tier 3 |
| 261125-1125 | plan (draft) | questions, session-host (specs only) | 3 | 2026-11 | open | Its footprint is only the two specs | – | – | real-work S (unverified) |
| ds-e26zcar63f | discussion (open) | ACE | 3/infra | 2026-11 | stale | §1 says both plans "stay draft", but plans 261125-1631 and 261125-2041 are `done` | – | – | close-with-evidence (settle it) |
| ds-2la64d7syu | discussion (open) | ACE/ASC | 3/infra | 2026-11 | open | Source of p-pwk2jfpvqv | – | p-pwk2jfpvqv | merge into p-pwk2jfpvqv |
| ds-fxk42e32f4 | discussion (open) | event-store | 3/infra | 2026-08 | stale | About the old `.fgos/events.jsonl` log. `legacy_import.rs:1-2` now treats it as a "legacy fence" | – | – | drop (superseded by the Event Store; unverified) |
| ds-3c3n4rgrmj | discussion (open) | event-store | 3/infra | 2026-08 | stale | Workers writing to the old `.fgos/events/` layer, made obsolete by `refs/fgos` | – | – | drop (unverified) |
| ds-liu5g4k3gh | discussion (open) | session-host (grants) | 3/infra | 2026-11 | half-done | Handed off: plan 261124-0004 is `done`, plan 261124-1853 is a draft | – | 261124-1853 | close or settle; its work lives in the plan |
| any-agent-row-and-planner-claim/p01 | branch | ACE | 3/infra | 2026-11 | half-done | `git cherry` shows `+` for `bd54bb0168` and `5aa1ac01b2`. No subject match on main | – | – | merge into plan 261130-0940 |
| delete-dead-node-execution-closure/p04 (+p04r, p05r, p07r) | branch | observe (spec) | 3 | 2026-11 | stale | p04r and the others landed as `d2cfec797c`. The p04 change is already in `observe/spec.md:169` | – | – | drop |
| fix/codex-hook-trust | branch | agent-protocol | 3 | 2026-11 | stale | Landed as `280abf6842` (same subject) | – | – | drop |
| heads-stable-and-able/p02, p02b, p02c, p05, p06, p06b, p06f | branch | session-host | 3 | 2026-11 | stale | `friction record` and `config patch` are on main (`head-request-client.mjs:37`, `head-permissions.v1.json:23,103`). Orphan resolution is on main (`rotate.mjs:257,350`). p02c, p05 and p06 show `-` in `git cherry` | – | – | drop |
| sv/p03, sv/p10 | branch | event-store contracts, session-host | 3 | 2026-11 | stale | Landed as `cbfd2d83a9`, `e28f71949c`, `c472c1c1d9` and `b19b3071e7` | – | – | drop |
| work-data-model/p05h | branch | session-host | 3 | 2026-11 | stale | Landed as `a1022572a8` | – | – | drop |
| work/es-ab-head (+es-cutover, es-dedupe) | branch | event-store | 3 | 2026-10 | stale | `work/es-cutover` and `work/es-dedupe` are 0 commits ahead of main. es-ab-head holds only merge commits | – | – | drop |
| opc/scan-lows | branch | event-store, observe | 3 | 2026-10 | stale | Its only commits touching tier 3 are merges of main (`eb161da46e`, `bc5589ed75`) | – | – | drop |
| D1 | defect | questions | 3/domain | unknown | open | A domain-layer crate depends on infra crates: `caller.rs:5-6` (identity), `refcheck.rs:7` (git), `source.rs:7-10` (observe, host-runtime), `caller.rs:95` (process). This breaks `layers.yaml` `one-directional-layer` | hexagon-violation | – | real-work M (ports) or reclassify the layer |
| D2 | defect | questions, ACE, ASC | 3 | unknown | open | Model status is `designed` and the specs' Implementation lines (`questions/spec.md:8` "No crate…", `agent-context-engine/spec.md:8` and `agent-start-context/spec.md:8` "Not built") say nothing is built. In fact the crates are wired in `apps/fgos/src/wiring/{questions,context_engine,start_context}.rs`, and plans 261118-1159, 261125-1631 and 261122-1946 are `done` | – | – | real-work S |
| D3 | defect | session-host | 3 | unknown | open | No component covers `packages/session-host/` (the Rust crate and its contracts); `contracts.yaml:1587` says "path prefix did not cover". Model status is `designed` but spec `:7` says "Built". Spec `:8` claims `src/session-rotation/` as its own code, but the model gives that to session-rotation (tier 2) | – | correct row mapping for tier 3 | real-work S |
| D4 | defect | event-store | 3 | unknown | open | Spec `:8` cites the `work/es-cutover` branch (already merged) and `fgos events migrate` (removed in `b6927cce91`). Spec §23.2 gate items 1-8 and 10-11 are listed as open, but plan 261018-0945 is `done` and no backlog row records them | – | – | real-work S (spec) plus a decision on the gate |
| D5 | defect | event-store, observe, session-host, agent-protocol | 3 | unknown | open | `packages/{event-store,observe}/contracts/` are uncovered (`contracts.yaml:662`, `:1158`). `docs/platform/{event-store,observe,session-host,agent-protocol}/` are not in `paths`, although the questions, ACE and ASC rows do include their own docs directories | – | – | real-work S |

There are no TODO, FIXME, `todo!` or `unimplemented!` markers in any tier-3 path, including `packages/session-host`. No Node file in tier 3 imports from a higher tier, and I found no domain-specific code in core tier-3 code (`domain-leak`).

## Unmapped
- **p-i3wtdpfeyk** (open): the fix is in `apps/fgos/src/routing.rs:829-836`, where `session stop` forwards only `name` and `reason`. No component covers `apps/fgos/`.
- **p-fllz2aajji**: the change is in `apps/fgos/src/wiring/questions.rs`, which is also outside every component's paths.
- **p-3xlj2ihxxu**: the record is written when a plan reaches `done`, which is outside observe, and I could not find who owns the driving definitions.
- **p-oisgk74z6a**: a measurement of ACE and ASC only; its Done-when changes no code.
- **p-hbpacxb3mw**: a checklist of 9 claims spread over packaging, agent projection, execution and rotation.
- **ds-64l3h22msc** (gateway cluster): it consumes Event Store open logs (D15). Whether the event-store code would have to change is unverified.

## Model gaps
- **G1:** `packages/session-host/` (crate and contracts) is in no component's paths or source.
- **G2:** `packages/event-store/contracts/` and `packages/observe/contracts/` are uncovered.
- **G3:** whether docs directories belong in `paths` is handled differently from component to component.
- **G4:** questions, ACE, ASC and session-host have `status: designed`, but their code is built and wired.
- **G5:** the event-store spec's Implementation line is stale.
- **G6:** the session-host spec and the model disagree on who owns `src/session-rotation/`.
- **G7:** `src/util/start-context.mjs`, the Node client for ASC, sits in platform-foundations (tier 0).
- **G8:** `packages/host-runtime/` is uncovered, yet observe, session-host and questions depend on it. Its tier is unknown, so a possible `upward-dependency` is unverified.
- **G9:** `layers.yaml` `tierNames."3"` lists only agent-protocol, observe and event-store. It leaves out session-host, questions, ACE and ASC.
- **G10:** most of `src/session-host/` is at tier 5 through exceptions, so in practice the session-host component's tier-3 Node code is only four files.

## Method notes
- I first narrowed the 409 proposed rows with keyword and crate-name greps on their Done-when and title. I then checked about 70 candidates by hand.
- These rows carry a tier-3 `area` but change other tiers' code, so I left them out:
  - p-2la4xozwby, p-asahmbn2zs, p-radcgp44uv: "no Observe source file changes".
  - p-ficygecgfb, p-nyhaakrsvz, p-rruuyqwz3o, p-ucnc6j52qk, p-v5qrb4kymb, p-2wb2lfgky3: `head-start.mjs` / `head-stop.mjs`, tier 5.
  - p-v4bz62azhu: tier 5, and already done at `head-start.mjs:322-340`.
  - p-gfdhojihyf, p-uqanurjt42, p-vwaujnak4j: run-supervisor, tier 4. For p-vwaujnak4j, `write-base-stale` is on main (`head_request.rs` tests `:2586`).
  - p-gu5u2zrj35, p-fuys25q5fm: mailbox or confinement. The mailbox rows already exist at `head-permissions.v1.json:24,44`.
  - p-nl4upzcvyh: tier 4/8.
  - p-kkkgpg6dzc: lowest tier is 2 (session-rotation).
  - p-6tmbvyt2zx: tier 9, `distribution/contracts/agent-hooks.v1.json`.
  - p-dgsxugpdgd, p-ip5m4sbzyd, p-32aibvgmma, p-kum6n4k3wf: git, tier 2.
  - p-7vhbq46shs: tier 5.
- Plan 261129-0719 (running) changes only tier-5 files plus the session-host and questions specs, so it is left to tier 5.
- Plan 261115-1501 is still `draft` although program 261114-2051 says S4 landed in `ec27d2be8`. That is a stale plan status in tier 9.
- Most plans have no footprint, so I detected them by grepping plan and phase bodies. Plans that only mention tier-3 paths as references may still be missed.
- Ambiguous: whether `apps/fgos` belongs to host-surface (it is uncovered), and where the rotation code's tier really sits (tier 2 `rotate.mjs` vs the uncovered crate).

## Not reached
- The live-run proofs (p-s3wbwcczts, p-hmgeirtvfb runner parts).
- The proposed rows that matched none of my keywords. They were not each read.

tier-3 scan: 61 items (35 rows/8 plans/5 discussions/8 branches/5 defects), 8 already done, 39 real work