# Phase 9: Retire the bee leftovers

Capability: `code:implement`. Wave 2, after phase 1. Runs beside phases 2 and 3.

## Inputs

- Phase 1's rewrite of `docs/platform/coexistence/spec.md`.
- `packages/distribution/rust/src/coexistence.rs`: `DIR_MARKERS` (`("bee", ".bee")` at line 15), `AGENTS_MD_MARKER` (bee-only, line 22), the `AGENTS.md` read in `detect_harnesses` (lines 53-83), `agents_md_read_error` (line 38) and its manifest key `agentsMdReadError` (line 129), and the unit tests at lines 178-236. Every consumer of those names is in this file (`rg`, 2026-12-10).
- `test/cli/fgos-setup.test.mjs:226-241`, the init test that expects `.bee/` detected and left byte/mtime unchanged.
- `test/e2e/coexistence-canary.test.mjs`, `test/suite-baseline.json:90`, `test/install-packaging.test.mjs:7,28` (comments that name the canary).
- `.gitignore:50-61`, the `# BEE:START` to `# BEE:END` block.
- `test/architecture.test.mjs:867-868` (the comment and the `(?<!\.bee/)` lookbehind in `CONFIG_FILE_NAME`) and the sample line at `:998` that passes `.bee/config.json`. No tracked source reads that file (`rg \.bee`, 2026-12-10), so the exemption protects nothing.
- Impact: `impact-analysis: degraded` (gitnexus missing, `tool.missing`). List the callers of `detect_harnesses` and `write_coexistence_manifest` with `rg` in the phase report (`apps/fgos/src/wiring/init.rs:301-302` calls the manifest writer).

## Files it may write

`packages/distribution/rust/src/coexistence.rs`, `.gitignore`, `test/e2e/coexistence-canary.test.mjs` (delete), `test/suite-baseline.json`, `test/install-packaging.test.mjs`, `test/cli/fgos-setup.test.mjs`, `test/architecture.test.mjs`, `test/runner/frozen-judge.test.mjs`.

## Steps

1. `coexistence.rs`: delete the bee row from `DIR_MARKERS` (the rows `claude`, `codex`, `cursor` stay), delete `AGENTS_MD_MARKER`, the `AGENTS.md` read in `detect_harnesses`, `agents_md_read_error` and `agentsMdReadError`, and the tests that pin them. The outside-text scan of phase 3 names a tool from any marker block, so no second reader of `AGENTS.md` markers remains (one door, L10).
2. `test/cli/fgos-setup.test.mjs:226-241`: move the fixture from `.bee/` to `.codex/` and keep every assertion (detected, reported in the output, left unchanged, read-only). That test owns "init detects a harness directory and never touches it".
3. Delete `test/e2e/coexistence-canary.test.mjs` and its entry in `test/suite-baseline.json`. The behaviour it pinned, bee's write guard against fgOS territory, is removed with bee; the "init leaves the harness untouched" behaviour is owned by the test of step 2. Reword the two comments in `test/install-packaging.test.mjs` that name the canary.
4. `.gitignore`: delete the `BEE:` block (lines 50-61).
5. `test/architecture.test.mjs`: delete the comment at line 867, the `(?<!\.bee/)` lookbehind of `CONFIG_FILE_NAME` and the `.bee/config.json` sample at line 998. The config-access rule keeps its one owner, so a read of any `config.json` is judged the same way for every path. Delete the test at `test/runner/frozen-judge.test.mjs:65-67` (it asserts a rule for a tool that no longer exists is absent, so it protects nothing; the behaviour is removed, not moved) and drop the `FROZEN_JUDGE_PATTERNS` import there only if no other test in the file still uses it. Leave `docs/history/**`.

## Verify

`cargo test -p fgos-distribution` and `node --test test/cli/fgos-setup.test.mjs test/architecture.test.mjs test/runner/frozen-judge.test.mjs` green; the `rg` of criterion A9 finds nothing outside `docs/history/**` and `plans/**`. Pass: both.

## Rollback

Revert the phase merge.

<!-- Updated: Validation Session 1 - new phase from the owner: do the bee cleanup in this plan -->
