# Phase 05: claude round trusted — cause and fix

## Cause

The 2026-12-03 run (`.fgos/assignments/unit-run-1796285803540-025275a4/producer/1-fb2/runs/01/protected/prepared-invocation/cmd_1796285821740_a9cf1a9d.json`, main checkout) was a bwrap `cli-spawn` claude round. The worker env was `HOME=<operator home>` with no `CLAUDE_CONFIG_DIR`. The bwrap driver (`confinement/driver/bwrap.rs`, the `credentialStore.homeEnv` block) sets `CLAUDE_CONFIG_DIR` to the private config store it provisions and copies only the login files into it. Nothing wrote folder trust there:

- `seed_workspace_trust` runs only from `prepare_seat` for terminal attempts (`assignment_runner/seat.rs:355`), so a `cli-spawn` round is never seeded.
- A terminal bwrap seat's worker env (`launch.rs:1085-1097`) lacks the driver's `CLAUDE_CONFIG_DIR`, so its trust landed in the operator's real `~/.claude.json` and every `--add-dir` was skipped.

The earlier fix (a `HOME` branch in `trust_store_paths`, `round.rs`) targeted a private `HOME` that this launch never has. It is reverted.

## Fix

The driver seeds trust where it provisions the private store. When the invocation's `credentialStore.homeEnv` is `CLAUDE_CONFIG_DIR`, `BwrapDriver::seed_private_claude_trust` calls the new `seed_private_claude_trust` after the login copy. For the request's `context.cwd` and every `--add-dir` in the invocation args it calls `seed_claude_config_trust`, the one existing claude config seed. Trust derives only from the repo root (`context.repoRoot`, plus the owner checkout via `trust_roots`) being trusted in the operator's `.claude.json`, which is only read. One door covers both `cli-spawn` and terminal adapters, and nothing is written into the operator's store. A seed failure is best effort: the dialog is reported by the round as before.

Test: `transport_round.rs`, `the_private_config_store_of_a_confined_claude_launch_carries_trust_for_its_workspace_and_every_added_dir`. It builds a private store beside a temp operator store, asserts trust for the repo root as cwd and every added dir, keeps the copied login file, asserts the operator's `.claude.json` is byte-identical, and asserts an untrusted repo is refused. It reads no ambient `HOME` or `CLAUDE_CONFIG_DIR`.

## Status

- Not built or tested in the cage (builds exhaust memory); the lead runs the tests outside. `cargo fmt --all` was run.
- Live half is pending: a real bwrap claude round (`cli-spawn` and terminal) must start without a trust dialog and with `--add-dir` honored.
