# Phase 7: The host's text and probe tell the truth

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Rows: `p-l23sjiury4`, `p-d3vxsgz6to` (items 3 and 4; items 1 and 2 are done on
main: `--leg` is in the manifest, the quoted Node stderr text is gone; record both in the report).

## Inputs

- `plan.md` Outcome 7, criterion 8.
- `src/cli/command-registry.mjs` near 1828 ("The label of the chosen option."); the letter logic in
  `apps/fgos/src/wiring/questions.rs` near 353-355; the generated `packages/host-runtime/contracts/command-manifest.json`
  (near 3736) and the repo command that regenerates it (`package.json` scripts; never hand-edit).
- `apps/fgos/src/wiring/dispatch_subs/probes.rs` near 513-518 and 638 (`.fgos/assignments` made whatever `--record`
  says); `apps/fgos/src/wiring/dispatch_subs/tests.rs`.

## Files it may write

`src/cli/command-registry.mjs`, `packages/host-runtime/contracts/command-manifest.json` (regenerated),
`apps/fgos/src/wiring/dispatch_subs/probes.rs`, `apps/fgos/src/wiring/dispatch_subs/tests.rs`, its report.

## Steps

1. Say the option takes the letter; regenerate the manifest.
2. A probe without `--record` creates no assignment directory. Test it.
3. Every failing leg carries a reason code. Test it with a leg made to fail offline. If no offline failure reaches the
   code path, say so in the report; phase 13 then reopens the row with that remainder.

## Verify

`cargo test -p fgos dispatch_subs`, `node --test test/cli/command-registry.test.mjs`, and the manifest drift check
in `npm test` (command-routes). Pass condition: criterion 8.

## Rollback

Revert the phase's merge commit.
