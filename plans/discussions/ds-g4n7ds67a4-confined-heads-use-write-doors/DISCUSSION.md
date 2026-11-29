---
id: ds-g4n7ds67a4
title: "Confined heads reach the write doors through the request socket"
status: settled
source:
  - p-fazk3xuzie
  - p-fuys25q5fm
  - p-xsanjnbe4x
created: 2026-11-29
---

discussion: settled

## Hand-off {#handoff}

**Outcome.** A confined head reaches every write door its row in `session-host/head-permissions.v1` allows, through
its own request socket. Every head, a lead included, can be reached by mail and by `session type`. Nobody (the owner
or an unconfined session) runs a widen, a raise, or a land for a head by hand, and nobody relays mail by hand.

**Constraints.** The permission table stays the only authority for which persona may run what. No row is added and
no decision is widened (D1). The hand-kept client list is deleted in the same change (L10, RUL104). One owning proof
per behaviour (design principle 8). `src/runner/dispatch/confinement/**` belongs to plan 261124-1853 (its rule R6):
this plan does not edit the bind code there (D3). No new trust boundary: mail writes move from a cage bind to the
socket, and no grant gains a path (D4).

**Non-goals.** No new verbs, personas or grants. No port of the confinement code to Rust. `session type` gains no
right to type into a pane whose cli profile is unknown. The routing-handoff contract is not changed.

**Acceptance criteria.**

1. `[core]` Inside a head, every argv whose longest prefix is a row of the table goes to the request socket in the
   frame that row's policy names; any other argv keeps its local route. One test walks every row of every persona and
   proves the client sends it, so a row with no route fails the build. The hand-kept verb list in
   `confined_head_call` and its doc comment are gone.
2. `[core]` A confined lead's `fgos supervisor widen <own-plan> --phase N --path a --path b --criterion K` lands both
   paths in one commit through the socket. A widen of another plan is refused `plan-not-own`. The confined
   supervisor's widen also goes through its socket. The verb's help and schema agree that `--path` repeats.
3. `[core]` From a head whose cwd is a linked worktree, `supervisor raise` writes to the project's shared store and
   returns the event id; `supervisor wake` and `queue` answer, or refuse with their own code, never `ref-invalid` on
   the case ref the door minted. Mail to the supervisor is recorded, or refused with the host's real reason, never a
   bare `host-failed`.
4. `[core]` Every head started by `fgos session start`, a lead included, is bound in Identity with its cli profile and
   mailbox name, without a writable mailbox bind: the mailbox hook registers the name and drains the inbox through
   the socket when `FGOS_HEAD_REQUEST_SOCKET` is set. One test proves the round trip: a lead parks a host step on the
   supervisor, the supervisor mails the result, and the lead reads it.
5. `[core]` A confined shaper's `fgos land --branch discussion/<ds-id-slug>` lands a discussion that exists only on
   its branch, resolved from the branch tip by its full name.
6. `[core]` When `session write` has written the file and its publish is refused as Busy, the next `session write`
   is not refused `write-path-dirty`. One test drives a Busy publish and a following write.
7. `[core]` `docs/platform/session-host/spec.md` and `docs/platform/agent-confinement/spec.md` say that the table
   decides the route and that mail goes through the socket. A changelog fragment names the user-visible change.
8. `[core]` After the release with this change is activated, one live call from a real confined lead head (a widen
   with two paths) and one supervisor-to-lead mail succeed. The evidence goes in the closing report.
9. `[debt-ok]` The cage no longer binds `mailbox.lock` and `runtime/mailbox` writable for any persona. Gated on plan
   261124-1853 reaching `done`. If it is not done when this plan closes, this criterion is named debt on p-fuys25q5fm.

**Open points that block only some parts.** Criterion 9 waits on plan 261124-1853. F6 (why the lead of 261128-2236
had no cli profile) is to be reproduced first by the phase that owns criterion 4.

**Source ids.** p-fazk3xuzie, p-fuys25q5fm, p-xsanjnbe4x; taken in by D2: p-3w52u3aw72, p-j34i2oxhkr, p-lerdf5mjjp,
p-nl4upzcvyh, p-b4bf2p4iv7, p-uqanurjt42. Authority: contracts `session-host/head-permissions.v1` and
`run-supervisor/head-request.v1` own the shape (`fgos authority locate`, 2026-11-29); no `authority declare` needed.

**Beyond the rule:** none. No new grant, trust boundary, component, decision kind or locked-law change.

# Confined heads reach the write doors through the request socket

## 1. Trạng thái hiện tại

Settled 2026-11-29 after two rounds. Root cause: the confined client keeps its own hand-kept list of the verbs it sends
to the request socket, a copy of the permission table that has drifted (F1, F2). Shape (D1): the table decides the
route, and one test walks it. D2 takes in six sibling rows with the same symptom. D3 does the mail move now and leaves
the bind removal as `debt-ok`, gated on 261124-1853. D4 makes every head, a lead included, bind a mailbox name and cli
profile through the socket. No owner question is open. Next: a planner takes the hand-off above.

## 2. Mục tiêu & đề bài

Owner order, 2026-11-29 18:10, relayed by lead:SUPERVISOR, priority P1. On that day lead:SUPERVISOR ran about 20
`supervisor widen` calls by hand and relayed every supervisor mail by hand, because confined heads could not reach
those write doors themselves. The outcome: a confined head (lead, planner, shaper, supervisor, secretary) reaches every
write door its permission row allows through its own request socket, and a supervisor can deliver a result to any lead.
Then nobody, owner or unconfined session, runs these doors or relays this mail by hand. The three source rows are
widen from a cage (p-fazk3xuzie), confined-head mail through the socket (p-fuys25q5fm), and a lead in a bare worker pane
that no door can reach (p-xsanjnbe4x). The rows were asked to be shaped to a settled hand-off: outcome, constraints,
non-goals, and acceptance criteria marked `core` or `debt-ok`.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|---|---|---|
| F1 | `supervisor widen` is allowed for lead (`policy: node`) and supervisor (`forward`) in the table, and `widenVerb` serves it on the socket side, but `confined_head_call` names neither a window entry nor a policy frame for it, so the call runs in place and fails `lock-acquire-unavailable` on the read-only merge slot. | clear | `packages/session-host/contracts/head-permissions.v1.json` (lead and supervisor rules); `src/session-host/head-request.mjs:333` `widenVerb`; `apps/fgos/src/routing.rs:643-686` (no `widen` arm) |
| F2 | The client route list and the table are two hand-kept lists of the same fact. Table rows with no client route today: `supervisor widen` (lead, supervisor), `session write`/`session start` (served by other client paths; to verify). Any new row repeats the drift. | clear (root cause) | Same files; the doc comment on `confined_head_call` lists the verbs by hand |
| F3 | `supervisor widen --path a --path b` keeps only `b`: the Rust flag parser keeps the last use of a flag unless the verb lists it as repeatable, and the Node schema says `path` is a `string`. | clear | `packages/host-runtime/rust/src/cli_args.rs:5,83-138`; `apps/fgos/src/wiring/supervision.rs:254-262`; `src/cli/command-registry.mjs` (`supervisor.widen`); row p-3w52u3aw72 |
| F4 | A head's `mailbox send` and `mailbox inbox` already go through the window (`routing.rs:660`). What is left of p-fuys25q5fm: the inbox drain of the mailbox hook still writes through the cage's writable `mailbox.lock` / `runtime/mailbox` binds, and those binds are still there. | clear | `routing.rs:659-660`; `plans/261129-0800-confined-heads-locks/reports/mailbox-socket-debt.md` |
| F5 | Removing the binds touches `src/runner/dispatch/confinement/**`, which belongs to plan 261124-1853-confinement-to-rust (rule R6), still `draft`. | clear | `plans/261124-1853-confinement-to-rust/plan.md` (status draft) |
| F6 | Every head is registered as cli `worker` until its mailbox hook binds its session (`session bind session`); only then does Identity carry its cli profile and mailbox name. The lead persona has `mailbox: false`. This likely explains why `session type` answered `no-cli-profile` and `mailbox send` answered `unknown-name` for the lead of plan 261128-2236. Round 2: the hook reads the head's mailbox name from the mailbox record (`mailbox_of`, `apps/fgos/src/wiring/mailbox_identity.rs:180-215`), and only a grant with `mailbox: true` gets that record writable (`requirement_of`, `packages/execution/engine/src/transport_round/session_attempt.rs:99`), so a lead never registers a name. | likely; round 2 found the mechanism, planner reproduces the case | `docs/platform/session-host/spec.md` (one Identity record per head, bind); table `lead.mailbox: false`; p-xsanjnbe4x evidence |
| F7 | Siblings with the same symptom (a confined head refused at a door its row allows): raise from a linked worktree reads the worktree store (p-j34i2oxhkr); `supervisor wake`/`queue` refused `ref-invalid` on the case ref the door minted itself (p-lerdf5mjjp, p-nl4upzcvyh, which also has mail to the supervisor answered bare `host-failed`); a shaper cannot land a branch-only discussion (p-b4bf2p4iv7); a Busy publish leaves `session write` dirty (p-uqanurjt42); widen keeps the last path (p-3w52u3aw72). | clear | the backlog rows named |
| P1 | Scope: take the F7 siblings into this discussion. | settled → D2 | Same outcome (a head reaches a door its row allows) and the same places (client route, socket route child, store resolution). RUL11: in-scope clutter is gathered. Leaving them means the owner keeps relaying by hand. |
| P2 | Mail gate (F4/F5): this plan moves the hook drain to the socket; removing the binds stays gated on 261124-1853 as a `debt-ok` criterion. | settled → D3 | The owner's pain (hand-relayed mail) comes from F6, not from the binds; the binds are hardening. Taking the bind code now would make two owners of it (R6). |
| P3 | Delivery door for a lead (p-xsanjnbe4x): every head binds a mailbox name and cli profile at start, the lead included, so supervisor mail and `session type` both reach it. Not chosen: a granted supervisor write into the plan's reports dir (a second channel, and the lead still learns of it only by polling); `session type` into a profile-less pane (types blind into an unknown CLI). | settled → D4 | The mailbox is the agent-to-agent door (`docs/platform/runner/contracts/routing-handoff.md`); the lead's table already lets it send to the supervisor and read its inbox. No new write grant: with P2 the mail write goes through the socket, not a bind. |

## 4. Quyết định đã chốt

| D-ID | Decision | Since | Source |
|---|---|---|---|
| D1 | The permission table `session-host/head-permissions.v1` is the one authority for which argv a head sends to its request socket: an argv whose longest prefix is a row goes in that row's policy frame; the hand-kept client list is deleted; one test walks the table. | 2026-11-29 r1→r2 | F1, F2 |
| D2 | Scope takes in the six sibling rows with the same symptom: p-3w52u3aw72, p-j34i2oxhkr, p-lerdf5mjjp, p-nl4upzcvyh, p-b4bf2p4iv7, p-uqanurjt42. | 2026-11-29 r1→r2 | F7, P1, RUL11 |
| D3 | The mailbox hook's name registration and inbox drain move to the socket in this plan; removing the cage's writable mailbox binds stays gated on plan 261124-1853 and is `debt-ok`. | 2026-11-29 r1→r2 | F4, F5, P2 |
| D4 | The door that makes a lead reachable is its mailbox: every head binds its session and mailbox name at start, through the socket (D3), so Identity carries its cli profile and mailbox name. No supervisor write into plan report dirs, and no typing into profile-less panes. | 2026-11-29 r1→r2 | F6, P3 |

## 5. Q&A log

- 2026-11-29 18:12, opened by owner order (relayed by lead:SUPERVISOR), priority P1, source rows p-fazk3xuzie,
  p-fuys25q5fm, p-xsanjnbe4x. (The opening commit 59c72a0004 pasted the "Why open" block twice; this rewrite keeps one copy.)
- 2026-11-29 round 1, shaper: scouted the client route, the permission table, the Node policy branches, the flag
  parser and the sibling rows (F1-F7). Proposed P1-P3. No owner question: each choice follows from the evidence,
  inside the owner's stated outcome.
- 2026-11-29 round 2, shaper: re-checked P1-P3 against code. P3 found the mechanism of F6: a lead cannot write
  the mailbox record, so it never registers a mailbox name. P2 and P3 are therefore one change, and neither needs
  the gated bind removal. Recorded D1-D4 and wrote the hand-off. Settled with no owner question: no choice was a
  real tie, and none goes beyond the rule.

## 6. Thiết kế đã chốt {#design}

Settled (D1-D4).

**One authority for "this verb goes to the socket".** The permission table `session-host/head-permissions.v1` already
says, per persona, which argv prefixes a head may run and how (`forward`, `node`, `native`). The confined client
stops keeping its own list: inside a head (`FGOS_HEAD_REQUEST_SOCKET` set), an argv whose longest prefix matches a row
of any persona goes to the socket in the frame that row's policy names, and the table decides allow, ask or deny
there. An argv no row names keeps its local route, as today. A worker without a socket is unchanged. One test walks
every row of the table and proves the client sends it to the socket. A row with no route then fails the build
instead of failing a head at run time.

**The doors this closes.** `supervisor widen` from a lead (policy `node`, its own plan only) and from the supervisor
(`forward`), carrying every `--path` in one call and one commit. `supervisor raise` from a head in a linked
worktree writes to the project's shared store. `supervisor wake`/`queue` accept the case ref the door minted.
Mail to the supervisor is recorded, or refused with its real reason. A shaper lands a branch-only discussion,
resolved from the branch by its full `ds-<id>-<slug>` name. A Busy publish in `session write` leaves the next write
possible.

**Every head is reachable.** At start every head binds its session and mailbox name, the lead included, through the
socket, not through a writable mailbox bind, so Identity carries its cli profile and mailbox name: supervisor mail and
`session type` both reach it. The hook's name registration and inbox drain go through the socket. The cage's writable mailbox binds are removed once 261124-1853 has moved the bind code (`debt-ok`).

```mermaid
flowchart LR
  H[confined head: fgos argv] --> C{client: longest prefix in head-permissions.v1?}
  C -- no row --> L[local route, unchanged]
  C -- row --> S[request socket]
  S --> T{table: persona row}
  T -- allow forward --> F[host fgos argv]
  T -- allow node --> N[policy branch: widen, land, run ...]
  T -- allow native --> V[supervisor answers: session write, save ...]
  T -- ask --> Q[owner question]
  T -- deny --> R[refused by name]
```

## 7. Danh mục hạng mục / task {#tasks}

The planner splits and orders. Criteria numbers refer to the hand-off.

### Table-driven client route {#task-table-route}

Criterion 1, D1. Goal: F1, F2. The client sends every argv the table names to the socket; one test walks the table. Siblings: all
others depend on it. Draft verify: `cargo test -p fgos routing` plus the table-walk test.

### Widen from a cage, every path {#task-widen}

Criterion 2. Goal: F1, F3 (p-fazk3xuzie, p-3w52u3aw72). Draft verify: a lead-persona socket test widens its own plan with two
paths and finds both in the footprint in one commit.

### Supervisor verbs from a linked-worktree head {#task-supervisor-verbs}

Criterion 3, D2. Goal: p-j34i2oxhkr, p-lerdf5mjjp, p-nl4upzcvyh. Draft verify: raise, wake and queue from a head whose cwd is a linked
worktree answer with their own data or code.

### Shaper lands a branch-only discussion {#task-shaper-land}

Criterion 5, D2. Goal: p-b4bf2p4iv7. Draft verify: resolution of a discussion present only on the branch tip.

### Session write after a Busy publish {#task-session-write-busy}

Criterion 6, D2. Goal: p-uqanurjt42. Draft verify: a Busy publish, then a second write succeeds.

### Every head reachable; mail drain through the socket {#task-head-mail}

Criterion 4, D3, D4. Goal: F4, F6 (p-xsanjnbe4x, p-fuys25q5fm minus the binds). Reproduce F6 first. Draft verify: a lead started by `session start`
is bound with a cli profile and mailbox name; a supervisor mail to it is drained through the socket and read.

### Remove writable mailbox binds (gated) {#task-mail-binds}

Criterion 9, D3. Goal: the rest of p-fuys25q5fm, after 261124-1853 is `done`. `debt-ok`.

### Docs and live check {#task-docs-live}

Criteria 7 and 8. Spec and changelog updates; one live widen and one supervisor-to-lead mail after activation.
