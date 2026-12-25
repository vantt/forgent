---
contract: plan-v1
title: "A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence"
status: running
lead: head:lead-forgent-261223-2330-lead-v-9a60c
host: fg-server2-jdp2bv
base: c150c7d43871e7a97a30e0b645efefb7116ebc04
blockedBy: []
footprint:
  - domains/coding/pack.yaml
  - domains/coding/AGENTS.md
  - domains/coding/rust/src/cli.rs
  - domains/coding/rust/src/verify.rs
  - domains/coding/rust/src/test/run.rs
  - domains/coding/rust/src/test/node.rs
  - domains/coding/rust/src/test/cargo.rs
  - domains/coding/rust/tests/**
  - apps/fgos/src/help.rs
  - apps/fgos/src/wiring/head_relay.rs
  - apps/fgos/src/wiring/supervision.rs
  - packages/host-runtime/contracts/domain-pack.v1.json
  - packages/host-runtime/rust/src/packs.rs
  - packages/host-runtime/rust/tests/packs.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/src/permissions.rs
  - packages/session-host/rust/src/forwarder.rs
  - packages/session-host/rust/tests/permissions_packs.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/rust/Cargo.toml
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/head_request_unsupported.rs
  - packages/run-supervisor/rust/src/head_ticket.rs
  - packages/run-supervisor/rust/tests/**
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/run-supervisor/spec.md
  - docs/platform/session-host/spec.md
  - changelog.d/261223-2330-lead-verify-ticket.md
  - plans/261223-2330-lead-verify-ticket/**
  - scripts/lib/git-one-door-declarations.v1.json
source:
  - p-mody4fx3wq
created: 2026-12-23
---

# A confined lead runs fgos coding verify through the supervisor, so pre-land verification records evidence

The fast-lane plan `261223-2321-fast-p-mody4fx3wq` for the same row was withdrawn; this is the full path. It widens what
a lead may run outside its cage and changes three contracts, which the fast lane does not carry.

## Outcome

Before a land, a lead runs `fgos coding verify --base <ref> --worktree <path>` itself. Its run supervisor runs the
project's checks outside the cage and answers with a ticket. The evidence file is on disk under the main checkout, and
the ticket says which checks ran and whether verify passed. Nobody is asked.

## Acceptance criteria

1. [core] A lead runs `fgos coding verify --base <ref> --worktree <path>` for a registered linked worktree with no owner
   question: the run supervisor runs it outside the cage and answers with a ticket that `fgos request result` reads, the
   same way it answers `release check`. No shell; the checks come from the trusted main checkout config as today.
   Proof: the new `packages/run-supervisor/rust/tests/` test file of phase 1.
2. [core] The evidence file is written under the main checkout's `.fgos/runtime/coding/verify/<tree>/`, and the ticket
   result names each check and whether verify passed. Proof: `domains/coding/rust/tests/test_verbs.rs` (the evidence and
   the one JSON answer) and the run-supervisor test file (the answer becomes the ticket's `result`).
3. [core] Refusals: any persona other than the lead, the main checkout or an unregistered path as the worktree, and any
   flag beyond `--base` and `--worktree`. No refusal files an owner question or writes a ticket. Proof: the
   run-supervisor test file, and `packages/host-runtime/rust/tests/packs.rs` for the rows the shipped coding pack
   declares.
4. [core] `docs/platform/run-supervisor/spec.md` records the grant, why it differs from the 2026-12-18 decision that a
   lead's `run` carries no `--verify` (owner answer `q-kvrn4kccs2`: an arbitrary shell string), and that the checks
   execute the worktree's code unconfined, as `release check` already does.
5. [core][live-proof: supervisor] On the activated release, one lead run records verify evidence.

## Non-goals

- The wording of the `fgos-lead` skill (the second proposal of the same session) and the lead-reproduces-a-bug habit.
- A `--verify` on a lead's `run`: it stays refused.
- Verify for any other persona, or without a named worktree.
- Changing `verify.checks`, `release.checks` or the gate pool's size.

## Design

**The coding pack grants its own verb.** `verify` belongs to the coding pack, and a pack already adds head permission
rows through `permissions` in its `pack.yaml` (empty for coding today). The rows are `head`: deny, and `lead`: allow with
one new optional key, `ticket: { flags: [base] }`. The key means: this verb outlives the 60 s verb bound, so the
supervisor runs it as a ticket in a linked worktree the caller names; the caller may pass `--worktree` and the listed
flags, each with a value, and nothing else. The `head` deny gives every other persona a refusal: without it, a request that
reaches the supervisor with no matching row is asked of the owner. It also means a head that is not a lead can no longer
start verify inside its own cage, where it could not write evidence anyway. The platform crates learn the key, never the word `coding`.

**The client does not change.** A forward row already sends the argv through the `fgos` frame
(`confined_head_call_with_reader` in `apps/fgos/src/routing.rs`). The supervisor sees the row's `ticket` key and starts a
ticket instead of a bounded run. A confined worker has no request socket and keeps running verify in its own cage.

**One runner, shared with `release check`** (`packages/run-supervisor/rust/src/head_request.rs`):

| Step | Reused | Differs from `release check` |
|---|---|---|
| Name the worktree | `registered_linked_worktree` | none |
| Ticket, panic and dead-runner settling | `write_ticket`, `settle_panicked_release_ticket`, `store_final_ticket`, `settle_dead_runner` | none |
| Machine capacity | `take_gate(GateCaller::Check, ..)` | none: same seat, same queue |
| Environment and shared build directory | `recipe_command` | own `TMPDIR`, and stdout kept as the answer |
| Where it runs | - | in the worktree itself: verify refuses a dirty tree and a tree that a check changes, so it needs no checkout |
| What runs | the host `run_verb` resolves | `<host> coding verify --base <ref> --json`: the row's prefix, the listed flags, `--json` |

The gate seat is needed because the shared build directory of release checks (`RELEASE_CARGO_TARGET`) is only safe with
one build at a time, and because a second test run beside a release check could exhaust the machine's memory.

`TMPDIR` is a private directory `<8 characters>` under the fixed parent `/var/tmp/fgos-v-<uid>` (mode 0700), removed when the step ends. (See
**When the supervisor dies** for the sweep.) The path
`<worktree>/.fgos/runtime/tmp` that `recipe_command` sets is long for the Unix sockets tests make, and has a `.fgos`
above it, and then `scripts/run-tests.mjs` refuses to start (`strayFgosAbove`). `release.checks` works around this with
`TMPDIR=/var/tmp/r` in its own argv; `verify.checks` has no such override and is a protected config path.

**The answer.** Exit 0 or 1 with a JSON answer is an answer: the ticket is `done`, `result` is the verb's `data`, and
`exit` is the verb's exit. A refusal (for example `verify-tree-dirty`) is `failed` with the verb's own code and message, read by
`forwarder::read_answer`: the pack prints `fgos: error: <code>: ...`, and `read_refusal` alone would answer the code `error`.
Today the checks print to the same stdout as `--json`, so the answer cannot be read reliably. With `--json`, verify sends
the checks' stdout to stderr and prints one envelope, which also gains `evidencePath`.

**When the supervisor dies.** The kernel kills only the supervisor's direct child; the pack and its checks live on, hold
the shared build directory and could still write evidence. `settle_dead_runner` already stops the runner's session for
release tickets. The new ticket carries `gate: true` and `tmpDir`, and a dead ticket with `gate` is settled the same way:
session stopped, `tmpDir` removed, then `runner-gone`. `tmpDir` stays when a process could not be stopped, and is removed
only when it is a real directory (no symlink) directly under the fixed parent, which must be a real directory owned by
this user.

Three paths settle dead tickets, and all must go through `settle_dead_runner`:
- `request result`, which does already;
- the reap at gate start, which today sees only release tickets with a checkout. It gets its own pass over dead `gate`
  tickets, so the next holder of the seat never builds beside an orphan;
- the keeper (`close_dead_runner_tickets` in `apps/fgos/src/wiring/supervision.rs`), which today writes the ticket
  through `close_runner_gone` and stops nothing. Once it has done so, no other path stops the orphan. It moves to
  `settle_dead_runner`, which keeps the message `close_runner_gone` writes. This closes the same gap for `release check`.

No checkout is reaped for the new ticket: the worktree is the lead's.

**The pack reads its own manifest.** `manifest()` in `domains/coding/rust/src/cli.rs` parses the embedded `pack.yaml`
with no persona allowed and panics on a refusal, so the first row would break every `fgos coding` verb. It must name the
personas its rows use (`head`, `lead`), and so must the three tests that parse the shipped file.

**Alternatives rejected.**
- A compiled `coding verify` row and frame in the platform, like `release check`. Fewer lines, but the platform would
  name a domain's verb, and the next pack would need another one.
- A `node` policy verb through the relay, like `land`. Its detached runner has no gate seat, shared build directory or
  check environment, so those would be written a second time.
- Its own build directory with no seat. A cold build per lead, and no memory limit beside a release check.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| One settling path for a dead ticket | `run-supervisor` | survivor: `settle_dead_runner`; retired: the keeper's own write through `close_runner_gone`; at: packages/run-supervisor/rust/src/head_request.rs |
| Permission row key `ticket` for a pack verb, and its flag screen | `session-host/head-permissions.v1` | extends the existing contract and its reader |
| Ticketed run of a pack verb in a named worktree | `run-supervisor` | shares the ticket, gate and environment code of `release check`; at: packages/run-supervisor/rust/src/head_request.rs |
| `coding verify --json` prints one envelope, with `evidencePath` | `coding-pack` | changes the existing verb; at: domains/coding/rust/src/cli.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The coding pack grants the lead a ticketed verify](phase-01-ticketed-pack-verb.md) | - | domains/coding/pack.yaml, domains/coding/AGENTS.md, domains/coding/rust/src/cli.rs, domains/coding/rust/src/verify.rs, domains/coding/rust/src/test/run.rs, domains/coding/rust/src/test/node.rs, domains/coding/rust/src/test/cargo.rs, domains/coding/rust/tests/**, apps/fgos/src/help.rs, apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/supervision.rs, packages/host-runtime/contracts/domain-pack.v1.json, packages/host-runtime/rust/src/packs.rs, packages/host-runtime/rust/tests/packs.rs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/src/permissions.rs, packages/session-host/rust/src/forwarder.rs, packages/session-host/rust/tests/permissions_packs.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/rust/Cargo.toml, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/src/head_request_unsupported.rs, packages/run-supervisor/rust/src/head_ticket.rs, packages/run-supervisor/rust/tests/**, packages/git/contracts/mutation-census.v1.json, docs/platform/run-supervisor/spec.md, docs/platform/session-host/spec.md, changelog.d/261223-2330-lead-verify-ticket.md, plans/261223-2330-lead-verify-ticket/**, `scripts/lib/git-one-door-declarations.v1.json` | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Wider trust boundary: a lead may start the project's `verify.checks` on a linked worktree's unlanded code outside the cage, with no question | q-xvdh6hnq53 |

### Split
One phase and one land: the row key, its reader and the run are one contract, and no part is useful alone. The change
stores nothing new, so a `git revert` is a real way back.

## Owner questions

- `q-xvdh6hnq53`: Approve the plan that lets a lead start the pre-land checks itself, outside its sandbox? It carries the
  Beyond-the-rule item.

## Reality check

Reader: a fresh agent that did not write the plan, by reading the code and existing tickets, 2026-12-23.
Worst case: a lead waits about 220 minutes for the gate seat (the longest wait inferred since 2026-12-15; there is no upper limit), then up to 90 minutes for verify, then waits again for the closing release check.
Not checked: nothing was built or run; why five of the six recorded verifies failed; build time in the shared build directory from a worktree path; whether `test/live/head-grant-probe.live.mjs` needs an entry; a new client against a supervisor started before activation; macOS.

| finding | disposition |
|---|---|
| The coding pack panics on every verb once its manifest has permission rows, and two `apps/fgos` files that parse it were outside the footprint | accepted: Design, step 6 and the footprint name all four callers; Verify gains `-p fgos` |
| Checks outlive a dead supervisor and hold the shared build directory; the plan claimed otherwise | accepted: the ticket is settled with its session stopped, on read and at gate start, with a proof |
| Checks may outlive the 90-minute timeout | deferred: backlog row `p-oqnuz7ivaj`, the same defect in the same step runner; the row names only `release check`, so the lead asks for verify to be added at close |
| `read_refusal` gives the code `error` for the pack's real refusal line | accepted: `read_answer` reads it, and the stub prints the real format |
| The waiting risk had no numbers, and releases wait longer | accepted: Risks carries the numbers, and the approval question states them |
| The private `TMPDIR` stays behind after SIGKILL | accepted: fixed parent, recorded on the ticket, removed when the ticket is settled |
| Second reading: the keeper settles a dead ticket first and stops nothing | accepted: the keeper goes through `settle_dead_runner`, with a proof |
| Second reading: the reap at gate start filters out this ticket | accepted: a separate pass over dead `gate` tickets, in the project and its linked worktrees |
| Second reading: `tmpDir` removal needs guards | accepted: no symlink, owned parent, kept while a process still runs |
| The `head` deny also stops other heads' in-cage verify | accepted: Design says so |

## Risks and rollback

- **Waiting has no upper limit.** Verify takes the machine's one gate seat, and `release.gate.waitSec` is unset. In 131
  gate runs since 2026-12-15 the wait, inferred from ticket times, was 0 at the median, 19 minutes at p90 and about 220
  minutes at most. A lead then waits a second time for its closing `release check`. The ticket shows the queue position.
- **Releases wait longer.** A release run lets every waiting check go first, and verify now counts as one. Recorded
  verifies took 1 to 16 minutes, but five of six stopped at a failing check; `fgos coding test run` alone took 6.5 minutes
  at the median and 60 at most.
- **A verify stopped at the 90-minute limit** may leave test processes behind, as a release check can today. Row
  `p-oqnuz7ivaj` holds that defect for `release check`; both use the same step runner, so its fix covers verify. At close
  the lead asks the secretary to name verify in that row.
- **Heads started before the release is activated** ask the owner instead of running verify until they are rotated.
- **Unlanded code outside the cage.** The checks run the worktree's code with the supervisor's rights. `release check`
  has allowed the same since 2026-11-28; this adds a second way in, not a new kind of access.
- **A lead edits the worktree during the run.** Verify then writes no evidence (`verify-tree-changed`).
- **A supervisor that ends mid-run** leaves a ticket that the next read, the next gate holder or the keeper settles
  `runner-gone` after stopping its checks. A verify that finished in between may have written valid evidence; the ticket
  still says `runner-gone`, and the lead runs it again.
- Rollback: `git revert` of the land commit. Evidence files already written stay valid.

## Facts

- `pack_rules` in `packages/session-host/rust/src/permissions.rs` forces every pack row to `Forward`, and `check_row` in
  `packages/host-runtime/rust/src/packs.rs` refuses any row key outside `ROW_KEYS`. `load_pack_rows` in
  `apps/fgos/src/pack_exec.rs` passes the rows on as JSON, so it needs no change.
- A forwarded verb is bounded by the 60 s `VERB_TIMEOUT`, so a plain forward row cannot carry verify.
- `verify.checks` is read whole from the trusted main checkout, also when verify runs in a linked worktree (commit
  `229d6c6036`).
- `run_bounded_command` pipes both streams, then `recipe_command` points them at the log file; keeping stdout is a matter
  of not redirecting descriptor 1.
- Prior art: `release check` for a lead came with `316509a052`. The spec's decision history names no earlier verify grant
  for a lead.
