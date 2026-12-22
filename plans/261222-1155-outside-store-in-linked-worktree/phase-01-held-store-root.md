# Phase 1: Held store read from the main checkout (p-aho4qjp3fl)

Add `StoreHome.outside_root: Option<PathBuf>` (read by `check_repository` and `compile_repository` for the held store; `None` is the project root). The host sets it through `held_store_root(root)`: `None` when the root holds its own `held.json`, else the main checkout's root when the root is a linked worktree. `HELD_FILE` becomes public. Spec section 9 gains the read rule; one changelog fragment.

## Verify

`cargo test -p fgos --test all context_engine`, `cargo test -p fgos-agent-context-engine`, `cargo fmt --all --check`; the chain in a fresh linked worktree of a clean clone leaves AGENTS.md byte-equal.

## Rollback

Revert the commit.
