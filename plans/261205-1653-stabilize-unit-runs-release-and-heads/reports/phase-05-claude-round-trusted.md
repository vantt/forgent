# Phase 05: claude round trusted — cause and fix

## Cause

The 2026-12-03 run (`.fgos/assignments/unit-run-1796285803540-025275a4/producer/1-fb2/runs/01/protected/prepared-invocation/cmd_1796285821740_a9cf1a9d.json`, main checkout) was a bwrap `cli-spawn` claude round. The worker env was `HOME=<operator home>` with no `CLAUDE_CONFIG_DIR`. The bwrap driver (`confinement/driver/bwrap.rs`, the `credentialStore.homeEnv` block) sets `CLAUDE_CONFIG_DIR` to the private config store it provisions and copies only the login files into it. Nothing wrote folder trust there:

- `seed_workspace_trust` runs only from `prepare_seat` for terminal attempts (`assignment_runner/seat.rs:355`), so a `cli-spawn` round is never seeded.
- A terminal bwrap seat's worker env (`launch.rs:1085-1097`) lacks the driver's `CLAUDE_CONFIG_DIR`, so its trust landed in the operator's real `~/.claude.json` and every `--add-dir` was skipped.

The earlier fix (a `HOME` branch in `trust_store_paths`, `round.rs`) targeted a private `HOME` that this launch never has. It is reverted.

## Fix

The driver seeds trust where it provisions the private store. When the invocation's `credentialStore.homeEnv` is `CLAUDE_CONFIG_DIR`, `BwrapDriver::seed_private_claude_trust` calls the new `seed_private_claude_trust` after the login copy. For the request's `context.cwd` and every `--add-dir` in the invocation args it calls `seed_claude_config_trust`, the one existing claude config seed. Trust derives only from the repo root (`context.repoRoot`, plus the owner checkout via `trust_roots`) being trusted in the operator's `.claude.json`, which is only read. One door covers both `cli-spawn` and terminal adapters, and nothing is written into the operator's store. A seed failure is best effort: the dialog is reported by the round as before.

One seeding path. `prepare_seat` (`transport_round/round.rs`) no longer seeds claude trust when the backend delivers the confinement (`delivery.backend_delivers`) and the trust store is a claude one, so a terminal bwrap seat writes no cwd entry into the operator's `~/.claude.json` and logs no `trustSkipped`. Unconfined rounds, codex and agy keep the round's seed.

Layering: `add_dirs_of` now lives in `confinement/driver/bwrap.rs` (the driver owns the `--add-dir` rule); `assignment_runner/terminal_args.rs` re-exports it, so there is no copy and confinement no longer imports `assignment_runner`.

The driver locates the operator store with `operator_claude_store_path`, the same function `trust_store_paths` uses, fed by the controller's `CLAUDE_CONFIG_DIR` (not the invocation env). The directories it could not seed are recorded on the prepared `providerCapacity` as `trustSeedFailed` (a list), beside `credentialProvisioned`.

Test: `confinement_driver.rs`, `the_private_config_store_of_a_claude_launch_carries_trust_for_its_workspace_and_every_added_dir`. It drives `BwrapDriver::prepare` with a claude `credentialStore` (`homeEnv` `CLAUDE_CONFIG_DIR`), `context.cwd`/`repoRoot`, variadic and `=` `--add-dir` args and a temp operator store behind the injected `HOME`. It asserts trust for the cwd and the added dirs in the private `.claude.json`, the copied login file kept, the operator's file byte-identical, and, for an untrusted repo, `trustSeedFailed` naming the directory. This is the one owning proof; the helper-only test in `transport_round.rs` is retired.

## Status

- Not built or tested in the cage (builds exhaust memory); the lead runs the tests outside. `cargo fmt --all` was run.
- Live half is pending: a real bwrap claude round (`cli-spawn` and terminal) must start without a trust dialog and with `--add-dir` honored.
