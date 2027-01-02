# Closing report: an inspection no longer deletes the compiled rule set it had written

A verify in a linked worktree no longer goes red because a test inspected the instruction projections.

## Cause

- A read-only inspection compiles the rule units through the native host, which writes
  `.fgos/instructions/effective/rules.json`. Commit `4562265662` made the inspection put the file back afterwards, and
  remove it when it had not been there.
- In a linked worktree the tracked `.fgos` files are not checked out, so the file is absent at the start and was removed.
- The `.fgos` guard of the test runner sees writes made through Node only. It missed the host writing the file and saw the
  removal, so it reported a deleted file and failed the run.

## Change

`keepBytes` in `scripts/lib/instruction-projections.mjs` puts back only files that existed. An absent file stays as the
compile wrote it, as it did before `4562265662`. A stale existing file is still put back, which is what that commit was
for. The guard is unchanged.

## Evidence

| Criterion | Evidence |
|---|---|
| 1, the behaviour and its owning test | `inspectInstructionProjection is read-only and reports an unmaterialized projection as passing but not materialized`, extended with the absent case: red on the old source, green on the new |
| 1, the guard itself | the real write witness and `diffFgosWrites` around one inspection: old source `deleted: ["instructions/effective/rules.json"]`, new source nothing |
| 2, pre-land verification | runs on the tree that carries this report, so its result cannot be written here; the evidence is under `.fgos/runtime/coding/verify/<tree>/` of the main checkout, and the branch lands only on a pass |

The first two rows were measured in scratch copies of the active release with this branch's scripts and tests, because a
confined lead's worktree has no native addon. Two tests of the file judge the real repository and were red there on both
sources; they run in the pre-land verification.

## Review

One review by `gpt-6.1-sol`, run `unit-run-1798901447826-fcf8b1a3`, on `origin/main...ddf2c33403`: pass, no finding, still
a fast job. It read the code and could not run the test, for the same missing addon.

## Left behind

- The file now stays in a linked worktree after a test run. Git does not show it there, because the entry is
  skip-worktree.
- Friction `rnd:dde7af9b8c2dfb096ff16aa075b83bb4`: a confined lead cannot run one host-backed test file in its worktree.
