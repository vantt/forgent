# Phase 1: The coding pack grants the lead a ticketed verify

Parked: waiting for the owner's approval of the run limits and the plan validation grant. Lifts: q-omi7onqvri.

## Inputs

- `plan.md` of this directory: Design, Acceptance criteria, Facts.
- `packages/run-supervisor/rust/src/head_request.rs`: `forward`, `run_verb`, `recipe_command`, `take_gate`,
  `release_check`, `settle_dead_tickets`.
- `packages/session-host/rust/src/permissions.rs` (`Rule`, `rule_of`, `pack_rules`) and `forwarder.rs`
  (`check_row_args`, `plan`, `can_i`).
- `packages/host-runtime/rust/src/packs.rs` (`ROW_KEYS`, `check_row`) and `contracts/domain-pack.v1.json`.
- `domains/coding/rust/src/cli.rs` (`verify_verb`, `print_answer`), `verify.rs`, `test/run.rs` (`ChildSpec`,
  `spawn_child`).
- `docs/platform/run-supervisor/spec.md` sections 5.4 and 16, and the entries of 2026-12-18 and 2026-11-28.

## Files this phase may write

The footprint in `plan.md`.

## Steps

1. **One JSON answer.** Give `ChildSpec` a switch that sends the child's stdout to the caller's stderr; the test runners
   leave it off. `verify` sets it when `--json` was asked. Add `evidencePath` to the JSON answer, not to the evidence
   file. Extend `test_verbs.rs`: with a check that prints to stdout, the whole stdout parses as one envelope.
2. **The row key.** Accept `ticket: { flags: [<name>...] }` in `check_row` and `domain-pack.v1.json`: only on an `allow`
   row, `flags` a list of flag names without dashes, no other key; anything else is `pack-manifest-invalid`. Carry it on
   `Rule`. The compiled table does not take the key.
3. **The flag screen.** For a ticket row, `check_row_args` accepts only the row's prefix, `--worktree <value>` (required)
   and each listed flag at most once with a value, in both spellings (`--flag value`, `--flag=value`). A value that starts
   with `-` is refused, and so is a bare word. `--json` is accepted and ignored. `plan` answers a new `Planned` variant
   that carries the words and the worktree separately, so `can-i` and the run judge alike.
4. **The ticketed run.** In `forward`, that variant starts a ticket the way `release_check` does. Move what the two share
   (worktree check, ticket creation, thread, settling) into one helper that both call; do not copy it. Add to
   `recipe_command` a way to keep stdout, and give the step its private `TMPDIR` through `extra_env`, removed by a guard
   when the step ends. Take the host from the resolution `run_verb` uses, moved into a small function. The ticket's `verb` is
   the row's prefix, so `is_release_ticket` stays false and no reaper touches the worktree; it also
   carries `gate: true` and `tmpDir`. `settle_dead_runner` handles it as
   the plan's **When the supervisor dies** says, `tmpDir` guards included. `read_release_ticket` drops this ticket and
   `checkout_dir_name` gives it no name, so the reap at gate start needs its own pass over dead `gate` tickets, in the
   project and its linked worktrees. Move the keeper's `close_dead_runner_tickets` to `settle_dead_runner`; the function
   needs a counterpart in `head_request_unsupported.rs`, which only writes the ticket.
5. **Settling.** Exit 0 or 1 with an envelope: `done`, `result` = `data`, `exit` = the exit. Otherwise `failed`, with the
   code and message `fgos_session_host::forwarder::read_answer` gives for the step's stdout and its part of the log, or
   `verb-timeout`.
6. **The coding rows.** First let `manifest()` in `domains/coding/rust/src/cli.rs` accept `head` and `lead`; with no
   persona it panics on the first row and breaks every `fgos coding` verb. Do the same in the tests that parse the shipped
   file: `apps/fgos/src/help.rs`, `apps/fgos/src/wiring/head_relay.rs`, `packages/host-runtime/rust/tests/packs.rs`. Then, in `domains/coding/pack.yaml`, replace `permissions: {}` with `head` deny and `lead` allow plus
   the ticket key for `coding verify`; correct the header comment that says the pack has none. Say in the verb's
   description that a lead's request also takes `--worktree` and answers with a ticket. Add the same in one sentence to
   step 3 of Pre-land verification in `domains/coding/AGENTS.md`.
7. **Proofs.** Add a run-supervisor test file with its own process, because the pack loader is read once per process;
   declare it in `Cargo.toml` with that reason above it, as the others are. With a demo pack whose verb is a stub host,
   it proves:
   - the lead gets a ticket at once, the stub ran in the named worktree with exactly the expected argv, and the envelope
     is the ticket's `result`;
   - an answer with exit 1 is `done` with `exit` 1; a refusal, printed by the stub as the pack prints it
     (`fgos: error: <code>: <detail>`), is `failed` with that code;
   - every other persona, the main checkout, an unregistered path, a missing `--worktree`, an unknown flag and a repeated
     flag are refused with no ticket and no question;
   - the step holds the gate seat, and its `TMPDIR` is gone afterwards;
   - a ticket whose supervisor is dead settles `runner-gone` on read, at the next gate start and by the keeper, with its check stopped,
     its `TMPDIR` gone and the worktree untouched.

   The keeper's case extends the existing ticket tests in `apps/fgos/src/wiring/supervision.rs`. `packs.rs` tests own the shape of the key and the rows of the shipped coding pack; `permissions_packs.rs` owns how the
   row is decided and inherited.
8. **Documents.** `head-request.v1.json` (the `fgos` verb: a ticket row answers `{ticket, state}`),
   `head-permissions.v1.json` (matching text), session-host spec (the permission table), run-supervisor spec (section
   5.4 names verify as a user of the gate seat and the shared build directory; section 16 gets the decision of
   criterion 4) and the changelog fragment.

## Verify

- `cargo test -p fgos-run-supervisor -p fgos-session-host -p fgos-host-runtime -p fgos-coding -p fgos`
- `fgos coding test run --base <branch point>`
- The pre-land verification of `domains/coding/AGENTS.md`, then `fgos release check --worktree <path>` with
  `noNewRed: true`.

Pass: all green, or red only where the branch point is red too.

This branch cannot use its own grant: until the release that carries it is activated, the lead runs the checks one by one
as today. At close, name criterion 5 as one follow-up owned by the supervisor.

## Rollback

`git revert` of the land commit.
