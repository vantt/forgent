# Phase 12 report: integration kit

Status: partial. Schema, guide and rendered block landed; the drift test and the effective-rules regeneration did not (outside scope).

## Per step

1. **Where units live.** There is no `core/instructions/index.yaml`. A unit is one file in `core/instructions/` with frontmatter (`id`, `kind`, `scope`, `mode`, `specificity`, `title`, `description`, `lifecycle`, `valid_from`); `src/setup/instruction-projections.mjs` compiles them through the host (`internal context-engine compile`, which writes `.fgos/instructions/effective/rules.json`) and splices the managed block of `AGENTS.md`, units ordered by kind then id. No index file needed editing.
2. **Schema.** `packages/work-item/contracts/backlog-door.v1.json`: verbs `add, set, link, show, query, import` with access, arguments, answer shape and refusal codes (codes taken from `work-item-refusals.v1.json`). The verb list matches `BACKLOG_SUBCOMMANDS` in `apps/fgos/src/wiring/portfolio.rs`. The phase 8 report says `fgos backlog --help --json` did not yet list the verbs, so I could not check against it.
3. **Guide.** `core/instructions/work-item-door.md` (kind `procedure`).
4. **Declared and rendered.** The unit is declared by its file. I hand-spliced the identical block into the managed region of `AGENTS.md` (after `ready-plan-runs-unattended`, id order); `rg -n "work-item-door" AGENTS.md` finds it.
5. **Schema-equals-help test: not done.** A test file is outside my write scope. Suggested: in `apps/fgos/tests/`, parse `backlog-door.v1.json` verbs and assert equality with `fgos backlog --help --json` (or `BACKLOG_SUBCOMMANDS`); also assert every refusal code exists in `work-item-refusals.v1.json`.

## Tests run

None. `jq empty` on the schema: valid JSON.

## Not done

- Drift test (step 5), see above.
- `.fgos/instructions/effective/rules.json` not regenerated (refused by the run door; also needs a host binary). Regenerate AGENTS.md and rules.json together with `npm run fgos:dev -- setup`; if that verb differs, the entry is `materializeInstructionProjection` in `src/setup/instruction-projections.mjs`. The hand-spliced AGENTS.md block should come out identical; regeneration will confirm it.

## Second unit

- **Step 5 done.** `apps/fgos/tests/backlog_door_schema.rs` includes `wiring/portfolio.rs` (and its `authority_model_dir` sibling) by path like the other door tests; `BACKLOG_SUBCOMMANDS` was already `pub`, so `portfolio.rs` is unchanged. Two tests: the schema verb list equals `BACKLOG_SUBCOMMANDS`, and every refusal code in the schema is in `work-item-refusals.v1.json`. `cargo test -p fgos --test backlog_door_schema`: 2 passed.
- **Guide sentence corrected** in `core/instructions/work-item-door.md` and the identical `AGENTS.md` block: a valid edit is imported at land with its writer, an invalid one is refused with the check's message, and a field changed on both sides since the last render raises one owner question.
- Still not done: regenerating `.fgos/instructions/effective/rules.json`.
