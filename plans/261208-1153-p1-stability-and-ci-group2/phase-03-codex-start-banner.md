# Phase 3: Dismiss the codex update banner before the brief

Row: p-hmgeirtvfb (clauses 1 and 4 of its Done when; the stop verb is an idea, the step timeout is checked, see step 4). Capability: `code:implement`. Owning proof: `packages/agent-protocol/rust/tests/terminal_vectors.rs` with the codex vectors in `packages/agent-protocol/contracts/fixtures/terminal/codex/`.

## Inputs
- `packages/agent-protocol/rust/src/terminal/codex.rs` (`start_banners: &[]`, `setup_markers: &["hooks need review"]`), `terminal/agy.rs` lines 15-50 (the working example of `StartBanner { marker, dismiss_key }`), `terminal/mod.rs` near 284 and 475.
- Commit `4770b91f59` (how the door was added and which docs and vectors it touched).
- `docs/platform/agent-protocol/spec.md`.
- `plans/261117-1435-solo-driving-trial/reports/measures-template.md` (friction `codex-prompt-not-delivered-step-timeout-not-enforced`).

## Footprint
`packages/agent-protocol/rust/src/terminal/codex.rs`, `packages/agent-protocol/contracts/fixtures/terminal/codex/**`, `packages/agent-protocol/rust/tests/terminal_vectors.rs`, `docs/platform/agent-protocol/spec.md`, `backlog/p-hmgeirtvfb-a-codex-seat-hangs-when-its-pane-shows-a-codex.md`, `changelog.d/261208-1153-codex-start-banner.md`, `plans/261208-1153-p1-stability-and-ci-group2/reports/codex-banner-facts.md`.

## Steps
1. Get a real screen with the banner: search `.fgos/assignments/**` pane logs and run stdout of past codex seats for the update text; if none, start one live codex seat (host step `fgos run ... --provider openai`; the installed codex is 0.161.0 and the profile pins 0.166.0, so an update prompt is likely) and record the screen with the same recorder the existing vectors used (`.insp.json` plus `.txt`). Never type the banner by hand. Write the screen text, the keys that dismiss it and the codex version in `reports/codex-banner-facts.md`.
2. Add one `StartBanner` entry to `codex.rs` (marker from the real text, dismiss key observed), and make `composer_state` return `Unknown` while a banner shows, as `agy.rs` does. If the real dialog cannot be dismissed by a key and must end the seat, add its marker to `setup_markers` instead, so the seat ends as needs-setup naming the banner.
3. Add the vector to `fixtures/terminal/codex/vectors.json` and the screen files, mirroring the agy `start-banner` vector.
4. Read, do not fix, the step-timeout clause: find where a pane seat's timeout is judged when the brief was never delivered (`packages/run-supervisor/rust/src`, search the seat wait and `confirm_submitted`); record in the facts report whether it fires. If it does not, write that as a new row request in the closing report (secretary opens it); do not widen this phase.
5. Update the codex line of the agent-protocol spec, mark the row `done` (or narrow its Why to the stop verb and timeout if step 4 found a gap), add a `- Fixed:` fragment.

## Verify
`cargo test -p fgos-agent-protocol --test terminal_vectors` passes, including the new vector; `cargo test -p fgos-agent-protocol` passes.

## Rollback
Revert `codex.rs`, the vector files, the spec line, the row and the fragment; the fixtures directory is additive.
