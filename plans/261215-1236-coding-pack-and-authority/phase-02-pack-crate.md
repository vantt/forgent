# Phase 2 — Pack crate `fgos-coding`

**Re-plan 261217.** Committed together with phases 6 and 8 (one compile unit). Changes: the pack also links
`fgos-semantic-search` (feature `index`) for `locate` by meaning, and `fgos-distribution` only if
`machine_model_root` has no lower home; `serde_json` with `preserve_order` + `arbitrary_precision` (the bytes the host
printed). The argv reader is `fgos_host_runtime::cli_args::Call` (phase 1). The two process tests become
`domains/coding/rust/tests/authority_verb.rs` and `authority_check_verb.rs`; the test-target guard
(`test/scripts/rust-test-targets.test.mjs`) needs each file in `tests/all.rs` or a `[[test]]` row.

Wave 1. Depends on phase 1 for compile (code against the frozen contract; before running tests, merge phase 1's
branch into this worktree). One implementer (largest phase; mostly moves).
<!-- Updated: Red Team 2026-12-15 - contracts stay in place (RT-3), callbacks/rows/root/deps/flags reworked (RT-4,5,6,7,8,12) -->

## Context links
- `packages/component-authority/rust/` (crate; `src/{lib,model,locate,declare,render}.rs`, `src/check/*`, `tests/*.rs`)
- `apps/fgos/src/wiring/{authority,authority_git,authority_model_dir,authority_score}.rs`
- `apps/fgos/tests/{authority,authority_check}.rs` (process-level tests of the verb)
- `apps/fgos/src/main.rs:56-60` (stdin of `check --plan`), `packages/host-runtime/contracts/command-manifest.json:1010-1190`
  (the `authority` entry: help text of the verb; hand-edited data since harden `2a167d7ad7`, the registry is only a loader)
- Today's root and error presentation the pack must keep: `apps/fgos/src/invocation_doors.rs:296-330` (root via
  `resolve_invocation_root`), `apps/fgos/src/cli_presenter.rs:59-95` (provider failure `fgos: error: invocation failed: …`
  exit 1; projection failure `fgos: error: …` exit `unexpected`)
- Backlog rows today: `apps/fgos/src/wiring/portfolio.rs:1678-1698,1771-1776` (tracked `plans/backlog/*.md` of the
  checked tree, branch-new rows included)

## Overview
Create the pack: a crate with a library (the component-authority code) and a binary `fgos-coding`. Move, do not copy:
every file leaves its old place in this phase (`git mv`), except the `apps/fgos` registration lines owned by phases 6-7.
The contract files (`packages/component-authority/contracts/*.json`) and the model stay where they are (plan.md
"Model data and owners"), so the crate's real-model tests stay green in wave 1.

## Requirements
1. `git mv packages/component-authority/rust domains/coding/rust`; package `name = "fgos-coding"`, `[lib] name = "fgos_coding"`,
   `[[bin]] name = "fgos-coding" path = "src/main.rs"`. Library modules under `src/authority/` (`model.rs`, `locate.rs`,
   `declare.rs`, `render.rs`, `check/`), re-exported as `fgos_coding::authority::*`. Paths the crate reads relative to
   its manifest dir (real model, contracts) are re-pointed (`../../../packages/component-authority/...`).
2. `git mv` the wiring: `authority.rs` → `src/authority/verb.rs`, `authority_git.rs` → `src/authority/git.rs`,
   `authority_model_dir.rs` → `src/authority/model_dir.rs`, `authority_score.rs` → `src/authority/score.rs`. Remove the
   `OperationProvider`/`ProviderDescriptor` layer: `verb.rs` keeps `project_authority_request` + `answer` as plain
   functions returning `VerbAnswer { exit, text, data }`.
3. Replace each apps/fgos reach-in:
   - `event_store_clone` → `fgos_event_store::clone` (phase 1).
   - envelope → `fgos_host_runtime::envelope::wrap_envelope`.
   - `StoreApprovals` (question store) → `src/host.rs` `HostApprovals`: runs `<host> questions show <id> --dir <root> --json`
     where `<host>` is the project's activated host (`fgos_host_runtime::activation::activated_host_bin(root, release_root)`),
     falling back to `FGOS_HOST_BIN` only when the project has no ready activation (dev host, tests). Never trust a
     caller-set `FGOS_HOST_BIN` when an activation exists (RT-4). Map the state exactly as `StoreApprovals` maps `State`
     today (`open|defaulted` → Open, `answered` → Answered, `acked` with an answer → Answered, `acked` without → Open,
     `cancelled` → Cancelled, unknown id → Unknown), reading what `questions show` actually prints
     (`apps/fgos/src/wiring/questions.rs:384-394` `display_state` on the harden tree: an acked question without an
     answer shows `defaulted`).
     No host resolvable → refusal `host-missing` (this path only).
   - `PortfolioRows` → `TrackedRows` in `src/authority/rows.rs`: the ids of the tracked `plans/backlog/*.md` files of
     the checked tree, read through `fgos_git` (`tracked` listing, as `authority_git.rs` already does) and each file's
     frontmatter `id` through `fgos-yaml-doc`. Same source as today, so branch-new rows count (RT-6). No host call.
   - `score.rs` `open_rows_by_component` and `super::portfolio::open_row_areas` → deleted; `top[]` entries lose
     `openRows` and the text line loses "open rows: …" (Q3). Update `check_score.rs` / moved tests accordingly.
   - `crate::routing::Call` → the pack's own argv projection in `src/cli.rs` using `fgos_host_runtime::cli_args::parse_args`
     with the flag table built from the **embedded** `pack.yaml` (`include_str!("../../pack.yaml")` + `fgos_host_runtime::packs`):
     one flag list, no drift test (RT-8). No token-level `--` handling of its own (`starts_with("--")`,
     `strip_prefix("--")`): the door `parse-cli-arguments` allows only `cli_args.rs`, so `check --all` (AC8) would flag it.
     <!-- Updated: harden rebase 2026-12-15 -->
   - Root: the host's pack lane passes the root it resolved through its invocation doors as `--dir <root>` (phase 6);
     the pack still resolves `--dir`/cwd through `fgos_git::invocation_root::resolve_invocation_root` with the same
     `RootPolicy` today's native route uses, so a direct run behaves the same (RT-5).
4. `src/main.rs`: `fgos-coding <verb> <sub> …`; `authority` dispatches to `verb.rs`; stdin is read for
   `check --plan` without `--input` (moved from `apps/fgos/src/main.rs:56`); output: text, or the `fgos.v1` envelope
   with `--json`; failures keep today's stderr lines and exit codes exactly (`fgos: error: invocation failed: <detail>`
   exit 1; projection errors `fgos: error: <detail>` exit `unexpected`; `VerbAnswer.exit` passed through). Unknown
   verb/sub → `pack-verb-unknown` usage exit (defence in depth; the host refuses first).
   User-facing strings that name the verb change with it: the view marker in `render.rs`
   (`rendered from … by \`fgos authority render\``, and the `--check` hint), the repair hints in `verb.rs`
   ("repair with `fgos authority render`", "regenerate with …"), `model.rs`'s module doc → `fgos coding authority …`;
   the moved tests that assert those strings change with them (AC4; Q11: phase 10 re-renders every view in the same land).
   <!-- Updated: harden rebase 2026-12-15 -->
5. Dependencies (only low tiers): `fgos-host-runtime`, `fgos-yaml-doc`, `fgos-durable-file`, `fgos-git`,
   `fgos-config` **with feature `host-provider`** (for `provider::effective_value`; update the feature's comment in
   `packages/config/rust/Cargo.toml` from "only apps/fgos" to "apps/fgos and the coding pack"), `fgos-process`
   (`path::plain_path`), `fgos-event-store`, `fgos-identity`, `fgos-holder-lock`, `serde`, `serde_json`, `thiserror`.
   No `fgos` (apps), `fgos-work-item`, `fgos-supervision`, `fgos-questions`. (RT-7)
6. Contracts and model: **not moved** (RT-3). `consumers.v1.json` unchanged.
7. `domains/coding/pack.yaml`: `contract: domain-pack.v1`, `name: coding`, `version: 0.1.0`, `binary: fgos-coding`,
   `verbs: [authority]` with the help text **moved** from the `authority` entry of the hand-edited
   `command-manifest.json` (`invoke` rewritten to `fgos coding authority …`, examples likewise; per-sub `parameters`
   carry the flags, which today's route row's `subcommand_flags` list in the same order; phase 8 deletes both rows).
   The entry's `guide` block (`changes`, `prerequisites`, `exitCodes`, `next`) moves with it: `help.rs`'s renderer
   prints it, so a pack entry without it would lose help text the verb has today. `permissions: {}` — no rows (Q1 default after red team: exact parity, the call keeps running locally in a
   head's own cage as today; RT-1).
8. Workspace: root `Cargo.toml` member `packages/component-authority/rust` → `domains/coding/rust`;
   `apps/fgos/Cargo.toml` loses the `fgos-component-authority` line (apps/fgos stops compiling until phases 6-7; expected).
   `Cargo.lock` regenerated by cargo.
9. Tests move: `git mv apps/fgos/tests/authority.rs domains/coding/rust/tests/authority_verb.rs`,
   `git mv apps/fgos/tests/authority_check.rs domains/coding/rust/tests/authority_check_verb.rs`; they run
   `env!("CARGO_BIN_EXE_fgos-coding")` with argv `authority …`. Cases that drove the real host for questions
   (`apps/fgos/tests/authority.rs:577,645,665,762`) cannot build `fgos` from this package: they use a host stub for the
   mapping (`tests/fixtures/host-stub.sh`, `#[cfg(unix)]`), and one end-to-end approval case with both real binaries
   moves to `test/rust-host/release-tree.test.mjs` (phase 4 owns it; RT-12). Rename the crate tests `check_edges.rs`
   etc. to `authority_*.rs` so the model can own them by exact file path.

## Related code files (owned exclusively)
- Move/modify: everything under `packages/component-authority/rust/` → `domains/coding/rust/`;
  `apps/fgos/src/wiring/authority{,_git,_model_dir,_score}.rs` → `domains/coding/rust/src/authority/`;
  `apps/fgos/tests/authority{,_check}.rs` → `domains/coding/rust/tests/`
- Create: `domains/coding/rust/src/{main.rs,cli.rs,host.rs}`, `domains/coding/rust/src/authority/rows.rs`,
  `domains/coding/rust/tests/fixtures/host-stub.sh`, `domains/coding/pack.yaml`
- Modify: root `Cargo.toml`, `Cargo.lock`, `apps/fgos/Cargo.toml` (one line), `packages/config/rust/Cargo.toml` (feature comment)

## Tests (owning proofs)
- All crate tests and the two moved process tests keep their titles and assertions (rename of the binary and argv only).
- Retired with owner named: the score "open rows" assertion in `recording_a_whole_tree_run_appends_one_score_event…`
  (behaviour removed, Q3); the real-host approval cases' end-to-end part → `release-tree.test.mjs` (phase 4).
- New: `a_declare_asks_the_activated_host_for_the_answer_and_never_a_caller_set_host_when_an_activation_exists`
  (unix; extends the moved declare tests; new because the callback is new).
- `a_new_exception_line_without_a_backlog_row_fails_and_with_one_passes…` stays green unchanged (proves `TrackedRows`).

## Verify
```bash
cargo build -p fgos-coding
cargo test -p fgos-coding
cargo tree -p fgos-coding --prefix none -e normal | grep -E '^fgos(-supervision|-work-item|-questions)? ' ; test $? -eq 1
```

## Done when
- `cargo test -p fgos-coding` green; `packages/component-authority/rust` gone; no file under `domains/coding/rust`
  imports `fgos::` or an apps module.
