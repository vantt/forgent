# Phase 4: Duplicate hooks are found; fgOS removes only its own

Capability: `code:implement`. Rows: `p-bssnrehp7e`, `p-7eb9e65b`. Depends on phases 1 and 3.

## Facts

`ak update` adds a second copy of hook registrations to `.claude/settings.json` (p-bssnrehp7e), and fgOS and `ak`
overwrite each other's hooks and instruction text (p-7eb9e65b). Tracked `.claude/settings.json` today holds two exact
duplicates under `UserPromptSubmit` (`secret-output-guardrail.cjs`, `simplify-gate.cjs`), from hand commit `d4236a4986`.
No doctor row looks for duplicates. The 2026-10-06 rule says fgOS does not modify `ak` files. Hook registration lives in
`packages/distribution/rust/src/agent_hooks.rs`; packaging doctor rows in `apps/fgos/src/wiring/doctor/packaging.rs`.
`docs/platform/coexistence/spec.md` lists this under Known Gaps.

## Files

`apps/fgos/src/wiring/doctor/packaging.rs`, `packages/distribution/rust/src/agent_hooks.rs`,
`packages/distribution/contracts/doctor-registry.v1.json`, `.claude/settings.json`, `docs/platform/coexistence/spec.md`.

## Steps

1. The coexistence spec states the rule: fgOS edits only hook entries it wrote, known by its guard marker; another
   tool's entries are reported, never edited.
2. One doctor row: hook entries whose command appears more than once in one event list. Its fix removes fgOS-owned extra
   copies (keeping one) and lists the others. Registry row.
3. Run that fix on tracked `.claude/settings.json`; if the two duplicates are not fgOS-owned, leave them and name them
   for the owner in the closing report.

## Verify

`cargo test -p fgos doctor` and `cargo test -p fgos-distribution agent_hooks` pass.

## Rollback

Revert the phase commit.
