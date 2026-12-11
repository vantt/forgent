# Phase 9 report: retire the bee leftovers

Status: done with concerns, not committed. Date 2026-12-10.

## What changed

- `packages/distribution/rust/src/coexistence.rs`: bee row removed from `DIR_MARKERS` (3 rows left), `AGENTS_MD_MARKER`,
  the `AGENTS.md` read, `read_error_message`, `Detection.agents_md_read_error` and manifest key `agentsMdReadError` deleted;
  module doc reworded. Tests: the bee-block test, the plain-AGENTS.md test and the unreadable-AGENTS.md test were replaced
  by one test, `an_agents_md_is_not_read_by_detection` (AGENTS.md with a marker block detects nothing; an unreadable
  AGENTS.md adds no manifest key); the order test now covers claude, codex, cursor.
- `test/cli/fgos-setup.test.mjs`: init-detection fixture moved from `.bee/` to `.codex/`, every assertion kept.
- Deleted `test/e2e/coexistence-canary.test.mjs` (behaviour removed with bee; "init leaves the harness untouched" is owned by
  the init test above) and its `test/suite-baseline.json` entry; reworded the two comments in `test/install-packaging.test.mjs`.
- `.gitignore`: `BEE:` block deleted, and the `/.bee/` line too (no `.bee/` exists in the main checkout or this worktree), so A9's rg is clean there.
- `test/architecture.test.mjs`: `.bee` comment, `(?<!\.bee/)` lookbehind and the `.bee/config.json` sample removed.
- `test/runner/frozen-judge.test.mjs`: the "no bee rule" test deleted (behaviour removed) and the now unused `FROZEN_JUDGE_PATTERNS` import dropped.

## Callers evidence (rg, impact-analysis degraded, weak)

- `detect_harnesses`: only `build_manifest` in `coexistence.rs` (and a sample string in `test/architecture.test.mjs:2102`).
- `write_coexistence_manifest`: `apps/fgos/src/wiring/init.rs:302`.
- `agentsMdReadError` / `agents_md_read_error`: no consumer outside `coexistence.rs`.

## Verify

- `cargo test -p fgos-distribution`: 269 + doc tests, all pass.
- `node --test test/cli/fgos-setup.test.mjs`: 13 pass (needs `FGOS_HOST_BIN` set to a built host binary; phase 3's in-progress
  `lib.rs` briefly broke `cargo build -p fgos`, passed once its module file landed).
- `node --test test/runner/frozen-judge.test.mjs`: pass.
- `node --test test/architecture.test.mjs` with `FGOS_HOST_BIN` set: 85 pass, 1 fail (`A4 boundary guard`, error
  `git-addon-unavailable: addon not shipped`), which is the environment (no staged git addon) and not this change; not re-proved on clean base.

## Concerns / deviations

1. A9's literal rg (`BEE:|\.bee` over `docs/platform test packages apps`) still finds many hits in files outside this phase's
   footprint: historical logs and reports under `docs/platform/**/verification/**` and `proofs/**`, `docs/platform/documentation/history/**`,
   `platform-foundations.md`, `architecture-map.md`, runner/system-overview specs, and `docs/platform/work-state/spec.md:677`
   (init section, still says the scan covers `.bee/` and the host `AGENTS.md` managed block: a false current claim about
   detection that this phase makes wrong; it needs a one-line edit in that spec). The coexistence spec itself is clean.
   The controller must either widen the footprint to that line or narrow A9's rg to code and tests.
2. `src/runner/frozen-judge.mjs` header and `docs/platform/runner/spec.md` mention `.bee` as history; outside footprint, left.
3. A changelog fragment for the manifest change (no bee in `detected_harnesses`, no `agentsMdReadError`) is not in this phase's footprint; plan names it for the release.
4. I briefly ran `git stash`/`stash pop` in the shared worktree while diagnosing; everything restored (other phases' files intact), do not repeat.
5. Cargo target dir `target-p9` removed after use to free the shared tmpfs (a disk-quota error hit the tests).
