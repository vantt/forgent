---
id: ds-g4n7ds67a4
title: "Confined heads reach the write doors through the request socket"
status: open
source:
  - p-fazk3xuzie
  - p-fuys25q5fm
  - p-xsanjnbe4x
created: 2026-11-29
---

discussion: open

# Confined heads reach the write doors through the request socket

## 1. Trạng thái hiện tại

Round 1 (2026-11-29, shaper head). The source rows are scouted and the root cause is named: the confined client has
its own hand-kept list of the verbs it sends to the request socket (`confined_head_call`,
`apps/fgos/src/routing.rs`). This list is a copy of the permission table (`head-permissions.v1.json`), and it has
drifted. `supervisor widen` is allowed in the table and served by a Node policy branch, but the client never sends it,
so it runs in place in the cage and fails. The draft shape (§6) is one decision: the table decides which verbs go to
the socket. Three choices are proposed in §3 (scope, the mail gate, the lead's delivery door). No owner question is
open. Next: round 2 re-checks the three choices against code and, if they hold, records them as D-IDs and settles.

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
| F6 | Every head is registered as cli `worker` until its mailbox hook binds its session (`session bind session`); only then does Identity carry its cli profile and mailbox name. The lead persona has `mailbox: false`. This likely explains why `session type` answered `no-cli-profile` and `mailbox send` answered `unknown-name` for the lead of plan 261128-2236. | likely; planner reproduces first | `docs/platform/session-host/spec.md` (one Identity record per head, bind); table `lead.mailbox: false`; p-xsanjnbe4x evidence |
| F7 | Siblings with the same symptom (a confined head refused at a door its row allows): raise from a linked worktree reads the worktree store (p-j34i2oxhkr); `supervisor wake`/`queue` refused `ref-invalid` on the case ref the door minted itself (p-lerdf5mjjp, p-nl4upzcvyh, which also has mail to the supervisor answered bare `host-failed`); a shaper cannot land a branch-only discussion (p-b4bf2p4iv7); a Busy publish leaves `session write` dirty (p-uqanurjt42); widen keeps the last path (p-3w52u3aw72). | clear | the backlog rows named |
| P1 | Scope: take the F7 siblings into this discussion. | proposed: yes, all six | Same outcome (a head reaches a door its row allows) and the same places (client route, socket route child, store resolution). RUL11: in-scope clutter is gathered. Leaving them means the owner keeps relaying by hand. |
| P2 | Mail gate (F4/F5): this plan moves the hook drain to the socket; removing the binds stays gated on 261124-1853 as a `debt-ok` criterion. | proposed | The owner's pain (hand-relayed mail) comes from F6, not from the binds; the binds are hardening. Taking the bind code now would make two owners of it (R6). |
| P3 | Delivery door for a lead (p-xsanjnbe4x): every head binds a mailbox name and cli profile at start, the lead included, so supervisor mail and `session type` both reach it. Not chosen: a granted supervisor write into the plan's reports dir (a second channel, and the lead still learns of it only by polling); `session type` into a profile-less pane (types blind into an unknown CLI). | proposed | The mailbox is the agent-to-agent door (`docs/platform/runner/contracts/routing-handoff.md`); the lead's table already lets it send to the supervisor and read its inbox. No new write grant: with P2 the mail write goes through the socket, not a bind. |

## 4. Quyết định đã chốt

| D-ID | Decision | Since | Source |
|---|---|---|---|

## 5. Q&A log

- 2026-11-29 18:12, opened by owner order (relayed by lead:SUPERVISOR), priority P1, source rows p-fazk3xuzie,
  p-fuys25q5fm, p-xsanjnbe4x. (The opening commit 59c72a0004 pasted the "Why open" block twice; this rewrite keeps one copy.)
- 2026-11-29 round 1, shaper: scouted the client route, the permission table, the Node policy branches, the flag
  parser and the sibling rows (F1-F7). Proposed P1-P3. No owner question: each choice follows from the evidence,
  inside the owner's stated outcome.

## 6. Thiết kế đã chốt {#design}

Draft (round 1), not yet settled.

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

**Every head is reachable.** At start every head binds its session and mailbox name, the lead included, so Identity
carries its cli profile: supervisor mail and `session type` both reach it. The hook's inbox drain goes through the
socket. The cage's writable mailbox binds are removed once 261124-1853 has moved the bind code (`debt-ok`).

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

Draft; the planner splits and orders.

### Table-driven client route {#task-table-route}

Goal: F1, F2. The client sends every argv the table names to the socket; one test walks the table. Siblings: all
others depend on it. Draft verify: `cargo test -p fgos routing` plus the table-walk test.

### Widen from a cage, every path {#task-widen}

Goal: F1, F3 (p-fazk3xuzie, p-3w52u3aw72). Draft verify: a lead-persona socket test widens its own plan with two
paths and finds both in the footprint in one commit.

### Supervisor verbs from a linked-worktree head {#task-supervisor-verbs}

Goal: p-j34i2oxhkr, p-lerdf5mjjp, p-nl4upzcvyh. Draft verify: raise, wake and queue from a head whose cwd is a linked
worktree answer with their own data or code.

### Shaper lands a branch-only discussion {#task-shaper-land}

Goal: p-b4bf2p4iv7. Draft verify: resolution of a discussion present only on the branch tip.

### Session write after a Busy publish {#task-session-write-busy}

Goal: p-uqanurjt42. Draft verify: a Busy publish, then a second write succeeds.

### Every head reachable; mail drain through the socket {#task-head-mail}

Goal: F4, F6, P2, P3 (p-xsanjnbe4x, p-fuys25q5fm minus the binds). Draft verify: a lead started by `session start`
is bound with a cli profile and mailbox name; a supervisor mail to it is drained through the socket and read.

### Remove writable mailbox binds (gated) {#task-mail-binds}

Goal: the rest of p-fuys25q5fm, after 261124-1853 is `done`. `debt-ok`.
