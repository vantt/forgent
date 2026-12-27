---
phase: 11
title: "The documentation check runs in the host"
status: draft
dependencies: [9, 10]
---

# Phase 11: the documentation check runs in the host

Decision D14. The check that says whether links and headers hold is a Node script of this repository. A release ships no Node, so
another project cannot run it, and a confined worktree cannot either. There stays one checker (doc-checks rule 1). This phase builds it
in the host and proves the two answer alike; the callers move and the script goes in phase 14, once a release carries the verb. Until then
the hook keeps calling the script, so no commit goes unchecked in between.

## Inputs

- `scripts/doc-health.mjs` (474 lines), `scripts/lib/doc-links.mjs`, `test/scripts/doc-health.test.mjs`.
- `documentationRefusal` in `.githooks/pre-commit`; its wiring proof in `test/e2e/root-file-guard-hook.test.mjs`.
- `docs/platform/documentation/subcomponents/doc-checks/spec.md` sections 6 to 13.

## Footprint

The row of phase 11 in `plan.md`.

## Steps

1. Record what the script answers today, on the whole corpus and on the test's fixtures, as the vectors the new code must reproduce.
2. Move the rules to `packages/documentation/rust/src/doc_checks/`: links, metadata header, dead paths, verb reference, rule-claim owner. The
   source (working tree or index), Convention and the verb listing stay behind ports, as they are now. Call Convention in process.
3. A project without `docs/platform/governance.md` gets the link rule alone. The other rules describe fgOS's own platform documents.
4. Serve it as `fgos doc check [--staged | --diff <base>] [<path>...] [--json]`. With no scope it checks the working tree against `HEAD`; `--all`
   checks the corpus. It writes nothing. Copy the wiring set of the last `doc` sub-verbs (`00e0f0835d`).
5. **A finding that was there before does not count against the writer** (criterion 20). With a scope, a finding also present in the base
   version of the same file is reported as `old` and does not refuse.
6. **One time budget.** The whole call ends within 12 seconds. The rules above run first and always; a check that searches gets what is left.
   The hook allows a host call 20 s and git runs a refused hook a second time, and both must fit the 60 s of `session save`. Measure the
   call on this repository for ten changed documents and put the time in the report; over 5 s without searching, narrow
   the scoped call to the changed documents and those that link to them, and measure again (the script takes 10 s on the whole corpus).
7. Give the new directory to the `documentation` row of the model, which owns doc checks, and describe the verb in
   `doc-checks` section 6. The sections that name the script as the checker change in phase 14.

## Verify

```bash
cargo test -p fgos-documentation
cargo test -p fgos --test all doc_check
node scripts/run-tests.mjs test/scripts/doc-health.test.mjs test/cli/fgos-manifest.test.mjs
npm run fgos:dev -- doc check --all
fgos coding test run --base h2-step2-core-write-door/plan
```

Pass: the new code gives the recorded answers, and the script still passes its own test.

## Rollback

Revert the commit. Nothing calls the verb yet. Once phases 13, 15 and 16 are merged on top, revert those first.
