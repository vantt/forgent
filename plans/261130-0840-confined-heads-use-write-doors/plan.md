---
contract: plan-v1
title: "Confined heads reach the write doors through the request socket"
status: running
priority: P1
blockedBy: []
base: 3e5b418e6e68528f736dcd60fd93d08134c7eb6a
footprint:
  - apps/fgos/src/routing.rs
  - apps/fgos/src/main.rs
  - packages/session-host/rust/src/permissions.rs
  - packages/session-host/rust/tests/permissions.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/run-supervisor/contracts/head-request.v1.json
  - src/session-host/head-request.mjs
  - test/session-host/head-request.test.mjs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/portfolio.rs
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-manifest.json
  - test/cli/subcommand-flag-drift.test.mjs
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/forwarder.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/questions/rust/src/refcheck.rs
  - packages/questions/rust/tests/**
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/session_write_publish.rs
  - src/session-host/head-plan.mjs
  - test/session-host/head-plan.test.mjs
  - apps/fgos/src/wiring/mailbox_identity.rs
  - apps/fgos/src/wiring/mailbox_hook.rs
  - packages/mailbox/rust/store/src/hook/**
  - apps/fgos/tests/mailbox_routes.rs
  - src/session-host/head-start.mjs
  - test/session-host/head-start.test.mjs
  - docs/platform/session-host/spec.md
  - docs/platform/agent-confinement/spec.md
  - changelog.d/261130-0840-confined-heads-use-write-doors.md
  - src/runner/dispatch/confinement/**
  - plans/261130-0840-confined-heads-use-write-doors/**
  - apps/fgos/src/wiring/mailbox_verbs.rs
source:
  - plans/discussions/ds-g4n7ds67a4-confined-heads-use-write-doors/DISCUSSION.md
  - p-fazk3xuzie
  - p-fuys25q5fm
  - p-xsanjnbe4x
  - p-3w52u3aw72
  - p-j34i2oxhkr
  - p-lerdf5mjjp
  - p-nl4upzcvyh
  - p-b4bf2p4iv7
  - p-uqanurjt42
created: 2026-11-30
lead: head:lead-forgent-261130-0840-confin-501d8
host: fg-server2-jdp2bv
---

# Confined heads reach the write doors through the request socket

Answers the settled discussion `ds-g4n7ds67a4` (decisions D1-D4, hand-off section). Nothing here reopens D1-D4.

## Outcome

A confined head (lead, planner, shaper, supervisor, secretary) reaches every write door its row in
`session-host/head-permissions.v1` allows, through its own request socket. Which argv goes to the socket is read
from the table, not from a hand-kept client list (D1). Every head, a lead included, is bound in Identity with its
cli profile and mailbox name, so supervisor mail and `session type` reach it (D4). The six sibling defects with the
same symptom are fixed (D2). Nobody runs a widen, a raise or a land for a head by hand, and nobody relays mail by hand.

## Acceptance criteria

1. [core] Inside a head, every argv whose longest prefix is a row of the table goes to the request socket in the
   frame that row's policy names; any other argv keeps its local route. One test walks every row of every persona and
   proves the client sends it, so a row with no route fails the build. The hand-kept verb list in
   `confined_head_call` and its doc comment are gone. Proof: `cargo test -p fgos routing` (the table-walk test in
   `apps/fgos/src/routing.rs`).
2. [core] A confined lead's `fgos supervisor widen <own-plan> --phase N --path a --path b --criterion K` lands both
   paths in one commit through the socket. A widen of another plan is refused `plan-not-own`. The confined
   supervisor's widen also goes through its socket. The verb's help and schema agree that `--path` repeats. Proof:
   `cargo test -p fgos --test supervision_verbs`, `node --test test/session-host/head-request.test.mjs`,
   `node --test test/cli/subcommand-flag-drift.test.mjs`.
3. [core] From a head whose cwd is a linked worktree, `supervisor raise` writes to the project's shared store and
   returns the event id; `supervisor wake` and `queue` answer, or refuse with their own code, never `ref-invalid` on
   the case ref the door minted. Mail to the supervisor is recorded, or refused with the host's real reason, never a
   bare `host-failed`. Proof: `cargo test -p fgos-session-host --test forwarder`,
   `cargo test -p fgos-run-supervisor --test head_request`, `cargo test -p fgos-questions`.
4. [core] Every head started by `fgos session start`, a lead included, is bound in Identity with its cli profile
   and mailbox name, without a writable mailbox bind: the mailbox hook registers the name and drains the inbox
   through the socket when `FGOS_HEAD_REQUEST_SOCKET` is set. One test proves the round trip: a lead parks a host step
   on the supervisor, the supervisor mails the result, and the lead reads it. Proof:
   `cargo test -p fgos --test mailbox_routes`.
5. [core] A confined shaper's `fgos land --branch discussion/<ds-id-slug>` lands a discussion that exists only on
   its branch, resolved from the branch tip by its full name. Proof: `node --test test/session-host/head-plan.test.mjs`.
6. [core] When `session write` has written the file and its publish is refused as Busy, the next `session write`
   is not refused `write-path-dirty`. One test drives a Busy publish and a following write. Proof:
   `cargo test -p fgos --test session_write_publish`.
7. [core] `docs/platform/session-host/spec.md` and `docs/platform/agent-confinement/spec.md` say that the table
   decides the route and that mail goes through the socket. A changelog fragment
   `changelog.d/261130-0840-confined-heads-use-write-doors.md` names the user-visible change.
8. [core] After the release with this change is activated, one live call from a real confined lead head (a widen
   with two paths) and one supervisor-to-lead mail succeed. The evidence goes in
   `plans/261130-0840-confined-heads-use-write-doors/reports/` (closing report).
9. [debt-ok] The cage no longer binds `mailbox.lock` and `runtime/mailbox` writable for any persona. Gated on plan
   261124-1853 reaching `done`. If it is not done when this plan closes, this criterion is named debt on p-fuys25q5fm.

## Non-goals

No new verbs, personas or grants. No row is added to the table and no decision is widened (D1). No port of the
confinement code to Rust. `session type` gains no right to type into a pane whose cli profile is unknown. The
routing-handoff contract is not changed. No edit of `src/runner/dispatch/confinement/**` before plan 261124-1853 is
`done` (D3, that plan's rule R6).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The client route derived from the table (longest prefix over every persona's rows; the row's policy names the frame) | session-host/head-permissions.v1 | overlaps the hand-kept list in `confined_head_call`; survivor: session-host/head-permissions.v1; retired: the `window` / `verb` match arms of `apps/fgos/src/routing.rs` that name verbs by hand |
| A read of every row of every persona from the table (one accessor in `permissions.rs`) | session-host/head-permissions.v1 | extends the existing table reader; no second parser |
| One policy per prefix across personas (table invariant checked by the table-walk test) | session-host/head-permissions.v1 | the `supervisor widen` row of the supervisor moves from `forward` to `node`; no row added, no decision widened |
| `supervisor widen` frame accepts the supervisor (any plan) as well as a lead (own plan only) | run-supervisor/head-request.v1 | extends the existing widen verb's caller check |
| `supervisor widen --path` repeats in the host verb | supervision | help and schema already say so for the socket frame; the host verb is brought in line |
| A head binds its mailbox name through `session bind session` without a writable mailbox record | run-supervisor/head-request.v1 | extends the existing native bind verb's args; agent-mailbox owns the name |
| A branch-only discussion resolved from the branch tip | session-host | extends `discussionOfHead`; no new resolver |

All rows were returned by `fgos authority locate` on 2026-11-30 (`session-host/head-permissions.v1`,
`run-supervisor/head-request.v1`, components `supervision`, `session-host`, `agent-mailbox`). No `declare` needed.

## Approach

Chosen shape, per D1: the confined client stops naming verbs. Inside a head, it reads every row of every persona
from the embedded table (`fgos_session_host::permissions`, already linked by `apps/fgos`), finds the longest
matching prefix, and sends a `forward` row's argv in the `fgos` window frame and a `node` or `native` row in the
frame named by the prefix, built by the per-frame argument builder that already exists. The client does not know its
persona, so the table must give one policy per prefix across personas. Today only `supervisor widen` breaks that
(lead `node`, supervisor `forward`). Rejected: having the client read its persona (it is held in the run supervisor's
digest-protected envelope, not by the client), and moving all argument building to the server (a contract rewrite
beyond D1). Chosen: the supervisor's widen row becomes `node`, and the widen frame accepts a supervisor on any plan.
This widens no decision: the supervisor is already allowed to widen.

Order: the route (phase 1) and the five door fixes (phases 2-4 in wave 1, phase 5 after the run-supervisor fixes)
run in parallel where files allow; docs, the gated bind removal and the integration with the live check follow.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Table-driven client route](phase-01-table-route.md) | - | apps/fgos/src/routing.rs, apps/fgos/src/main.rs, packages/session-host/rust/src/permissions.rs, packages/session-host/rust/tests/permissions.rs, packages/session-host/contracts/head-permissions.v1.json, packages/run-supervisor/contracts/head-request.v1.json, src/session-host/head-request.mjs, test/session-host/head-request.test.mjs | 1 | done |
| 2 | [Widen keeps every path](phase-02-widen-paths.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/tests/portfolio.rs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-manifest.json, test/cli/subcommand-flag-drift.test.mjs | 1 | done |
| 3 | [Run-supervisor door fixes](phase-03-door-fixes.md) | - | packages/session-host/rust/src/forwarder.rs, packages/session-host/rust/tests/forwarder.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/questions/rust/src/refcheck.rs, packages/questions/rust/tests/**, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs | 1 | done |
| 4 | [Shaper lands a branch-only discussion](phase-04-branch-discussion.md) | - | src/session-host/head-plan.mjs, test/session-host/head-plan.test.mjs | 1 | done |
| 5 | [Every head reachable by mail](phase-05-head-mail.md) | 1, 3 | apps/fgos/src/wiring/mailbox_identity.rs, apps/fgos/src/wiring/mailbox_hook.rs, packages/mailbox/rust/store/src/hook/**, apps/fgos/tests/mailbox_routes.rs, src/session-host/head-start.mjs, test/session-host/head-start.test.mjs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, `apps/fgos/src/wiring/mailbox_verbs.rs` | 2 | done |
| 6 | [Specs and changelog](phase-06-docs.md) | 1, 2, 3, 4, 5 | docs/platform/session-host/spec.md, docs/platform/agent-confinement/spec.md, changelog.d/261130-0840-confined-heads-use-write-doors.md | 3 | done |
| 7 | [Drop writable mailbox binds (gated)](phase-07-mail-binds.md) | 5 | src/runner/dispatch/confinement/** | 3 | parked |
| 8 | [Integration, release and live check](phase-08-integration-live.md) | 1, 2, 3, 4, 5, 6, 7 | plans/261130-0840-confined-heads-use-write-doors/reports/**, `plans/261130-0840-confined-heads-use-write-doors/reports/live-a.md`, `plans/261130-0840-confined-heads-use-write-doors/reports/live-b.md` | 4 | parked |

Overlap check: phases in one wave have disjoint footprints (wave 1: phases 1-4; wave 3: phases 6 and 7). Phase 5
shares `head_request.rs` and its test with phase 3 and sits in a later wave. Phase 7 overlaps plan 261124-1853's
footprint by design and runs only after that plan is `done` (see its file). Phase 8 merges the branches and re-runs
the full gate on the combined tree.

Capability: every phase is `code:implement`; phase 8 adds `code:test` for the gate and the live check.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree, before land | fgos release check --worktree <integration worktree> | lead |
| land the integrated branch | fgos land --branch <integration branch> | lead |
| build and activate the landed release so live heads run the new code | fgos release run | supervisor |
| live check, widen with two paths from this plan's own confined lead | fgos supervisor widen 261130-0840-confined-heads-use-write-doors --phase 8 --path plans/261130-0840-confined-heads-use-write-doors/reports/live-a.md --path plans/261130-0840-confined-heads-use-write-doors/reports/live-b.md --criterion 8 | lead |
| live check, mail from the supervisor to this plan's lead | fgos mailbox send --to <this plan's lead role> "live check: mail reaches a lead" | supervisor |
| live check, the lead reads the mail | fgos mailbox inbox | lead |
| park the mail step on the supervisor | fgos supervisor raise --kind coordination-help --ref plan:261130-0840-confined-heads-use-write-doors --reason "send the live-check mail to <lead role>" | lead |

Each argv was matched against the executor's row of `session-host/head-permissions.v1` on 2026-11-30: lead
`release check` (native, allow), lead `land`, `supervisor widen`, `supervisor raise --kind coordination-help` (allow),
head `mailbox inbox` (allow); supervisor `release run` (native, allow) and `mailbox send` (allow, any recipient).
The live widen depends on phase 1 being active, which is the point of the check; if the activated release does not
carry it, the lead records the refusal as the finding and asks the supervisor through `supervisor raise`.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Smallest parallel pieces (four phases in wave 1, split by owning file), and one big step per piece rather than
staged releases: every fix is local to its door, and the reverse path is reverting the land commit before the
release is activated, or `fgos release run --rollback` after.

## Owner questions

None. D1-D4 settle every choice; the one shape choice left (one policy per prefix, supervisor widen row to `node`)
follows from D1 and widens no decision.

## Outstanding questions

None

## Risks and rollback

| Risk | Proof point (validating) |
|---|---|
| A verb that today keeps a local route inside a head (a read the cage can serve) moves to the socket because some persona has a row for it, and slows or breaks a worker | phase 1: the route applies only with `FGOS_HEAD_REQUEST_SOCKET` set; a worker without a socket is unchanged; the table-walk test plus the existing `confined_head_call` cases |
| Two personas give one prefix different policies after a future table edit | the table-walk test fails the build on it |
| The supervisor's widen moving to the `node` branch changes its behaviour (plan check, ticket) | phase 1 test: the supervisor widens another plan through the frame and the commit lands |
| F6 has another cause than the unwritable mailbox record | phase 5 reproduces F6 first and records the cause in its report before changing code |
| The live check runs on a release that does not carry the change | phase 8 checks the activated release id against the landed commit before the live calls |
| Criterion 9 waits on plan 261124-1853 | `[debt-ok]`: named debt on p-fuys25q5fm, the plan still reaches `done` |

Rollback: revert the land commit of the integrated branch; after activation, `fgos release run --rollback` by the
supervisor.
