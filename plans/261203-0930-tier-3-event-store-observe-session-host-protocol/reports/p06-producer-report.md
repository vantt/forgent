# Phase 6 producer report

## Done
- Claude pin is now 2.1.334 (`claude.rs`); 2.1.332 stays accepted through a new `Profile.also_tested` list and
  `Terminal::accepts_version` (used by `composer_state` and the vector test). No head runs 2.1.333, so it is not pinned.
- `adapters.v1.json` lists claude `["2.1.332", "2.1.334"]`; `nudge_typed.rs` proves the typed channel for both.
- 2.1.334 fixtures `idle-empty-2.1.334.txt` and `idle-empty-b-2.1.334.txt` are the two supervisor captures verbatim
  (`reports/captures/`), with two `composer-state` vectors expecting `empty`. The version is inferred from head start
  times, not read from the process (see captures README). 2.1.332 fixtures and vectors are untouched.
- `typed_wake.rs`: an idle 2.1.334 pane (the real capture) is typed into; 2.1.333 is refused as `unknown`.
- Step 4: the attempt's patch was applied by hand with Edit (`git apply` was refused by the sandbox), identical content:
  `REASON_DELIVERY_UNKNOWN_NOT_READY`, `Readiness::receipt_reason`, contract prose, vector `receiptReason`, test wiring.
  Call site: `supervise/terminal.rs` now ends a `NotReady` wait with `readiness.receipt_reason()` (3 lines, not one).

## Verify
`cargo test -p fgos-agent-protocol -p fgos-session-host -p fgos-mailbox -p fgos-run-supervisor` (the mailbox crate is
named `fgos-mailbox`): green. `lanes::two_pools_seat_separately...` failed once under load, then passed alone and in a
full `--no-fail-fast` run; unrelated to this change, not investigated.

## Not done
- Step 3 (multi-line draft cut off with an ellipsis): no capture exists, none invented. Left undone.
- Step 5 live proofs, all **not run**: I cannot start heads, so no `session type` into an idle 2.1.334 head, no
  `mailbox --wake` nudge, no codex `fgos run --provider openai` through `codex-herdr-bwrap` / `codex-cli-bwrap`.
- Capture (c) herdr `send-text` over a draft: not captured (no throwaway head).

## Concern (resolved)
`PaneIo::typed_wake` compared the version with `pinned_version()` only, so both `session type` and mailbox wake (which
reaches the same `typed_wake`) refused a 2.1.332 pane. It now uses `accepts_version`, and `typed_wake.rs` types into a
2.1.332 pane. No 2.1.332 head is live.
