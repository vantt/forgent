# Phase 12: second review (second unit brief)

The review of branch `domain-agnostic-item-component/p12` (commit fbb5b61215) against `phase-12-integration-kit.md`
and criterion 9 found the verb list and the unit registration right and the two tests passing, but the schema wrong for
every verb. The lead checked findings 1 and 3 in the code (`append_all` answers `{target, versions}`,
`backlog_door.rs` ~209; the `backlog` entry of `packages/host-runtime/contracts/command-manifest.json` already lists
the six sub-verbs with their flags) and accepts every item below. In a "Second unit" section of
`reports/phase-12-integration-kit.md`, say what you did for each item and name its proof.

## Blocking

1. **One source for the door's description (design principle 7).** `command-manifest.json`'s `backlog` entry
   (`subcommands.<sub>.parameters` and descriptions) is the one holder of each verb's flags. Make
   `packages/work-item/contracts/backlog-door.v1.json` either generated from it or checked against it per verb (flags
   equal, not only the verb list). Fix the schema's top `description` so it states what the test really holds.
2. **Answer shapes as the door returns them.** `add` `{id, path, version, pending, warnings}` (`backlog_door.rs`
   ~300); `set` and `link` `{target, versions}` (~209); `show` the item's fields at top level plus `version`,
   `claimed`, `pendingFile` (~701-715); `query` one key per query word (`ready`, `layers`/`cyclic`/`cycleMembers`,
   `unblocks`, `staleBlocked`, `picks`, `scope`, `goals`, ~738-773); `import` `{id, fields: [{field, verdict}]}` (~694,
   `both-sides` is a verdict, not a refusal). Read the code; these line numbers are from fbb5b61215.
3. **Refusal lists as the door gives them.** Drop codes a verb cannot give (`add`: `replayed-key`,
   `hand-written-stage`, `unknown-layer-c`; `set`: `held-other-machine`, `held-claimed`, `claim-not-held` until the
   `claim` verb of phase 8b exists; `import`: `both-sides-changed`). Add the host-side codes each verb does give
   (`add`: `near-duplicate`, `text-over-cap`, `priority-owner-only`, `input-invalid`, `item-exists`,
   `pending-file-write-failed`, `lock-busy`; `set`: `nothing-to-set`; `query`: `unknown-item`, `cycle`,
   `unknown-query`; `import`: `invalid-field`, `input-invalid`). The test `every_refusal_code_the_schema_names_is_registered`
   must accept host-side codes from where they are defined, not only `work-item-refusals.v1.json`, and must prove the
   schema's codes are codes the door can give (a refusal code constant it uses), not only registered ones. Extend
   the existing tests in `apps/fgos/tests/backlog_door_schema.rs`; do not add a test that re-proves the verb list
   (`routing.rs` `a_native_verb_serves_exactly_the_sub_commands_its_route_lists` owns it), and retire the one that does
   if it proves nothing else.

## Should-fix

4. `--base`/`--key` belong to `set`, `link` and `import` only (as the manifest says), not `commonFlags`; same in
   `core/instructions/work-item-door.md`. Say that `link` takes several relation flags in one call.
5. Regenerate the managed instruction block instead of the hand splice: after the sync with main, run the setup that
   renders `AGENTS.md`'s fgOS Effective Instructions block and `.fgos/instructions/effective/rules.json` (`npm run
   fgos:dev -- setup`, or the repo's render step), and commit both. If the sandbox cannot run it, say so in the report;
   the lead runs it outside.
6. Correct the report: the top says "partial" and that help did not list the verbs; state the real end state.

## Nits

7. Stray space before the closing backtick in `fgos backlog set <id> --status ... ` (guide and AGENTS.md).
8. The guide says reverse load "imports a valid edit at land": that land step is phase 9's, not on main yet. Word it as
   the `import` verb plus the land step of phase 9, or drop the land claim.

Run `cargo test -p fgos --test backlog_door_schema` (needs `ORT_LIB_LOCATION=$HOME/.cache/fgos/ort-static/1.31.1`)
and `cargo fmt --all -- --check`, and report the counts.
