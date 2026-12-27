---
phase: 11
title: "The documentation check runs in the host"
status: draft
dependencies: [9, 10]
---

# Phase 11: the documentation check runs in the host

Decision D14. The check that says whether links and headers hold is a Node script of this repository. A release ships no Node, so
another project cannot run it, and a confined worktree cannot either. There stays one checker (doc-checks rule 1): it moves, and the
script goes in the same change.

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
6. Move every caller and delete the script: the hook, the live test, the shared fragment, `core/task-specs/fgos-indexing.md` and the documents that
   name the command. Keep the identity test that shares the test file. The hook refuses on a host error as today, but only warns where
   the active host does not know the verb yet, so the land that brings it does not block commits before the release.
7. Give the new directory to the `documentation` row of the model, which owns doc checks, and correct `doc-checks` sections 2.2, 6, 9 and 12.

## Verify

```bash
cargo test -p fgos-documentation
cargo test -p fgos --test all doc_check
node scripts/run-tests.mjs test/e2e/root-file-guard-hook.test.mjs test/cli/fgos-manifest.test.mjs
npm run fgos:dev -- doc check --all
rg -n 'doc-health\.mjs' .githooks core domains scripts test docs/platform
fgos coding test run --base h2-step2-core-write-door/plan
```

Pass: the new code gives the recorded answers, and `rg` returns only dated history.

## Rollback

Revert the commit; the script and its callers come back together.
