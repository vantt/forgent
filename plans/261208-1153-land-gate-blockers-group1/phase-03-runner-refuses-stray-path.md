# Phase 3: The runner refuses a path it cannot run

Capability: `code:implement`. Row: `p-r6xet7742u`. Acceptance criterion 3.

## Inputs

- `scripts/run-tests.mjs` lines 1135-1160: arguments are split into `--shard` options, test files (`.test.mjs`) and
  the rest; when any test file is chosen the rest goes to `node --test` as `forwardedArgs`.
- `core/config-standard/land.yaml`: the `{tests}` placeholder is spliced after the fixed test list of the `npm test`
  style gate; `.fgos/config.yaml` `land.gates` (read only: `land` is a protected key).
- `test/scripts/run-tests.test.mjs`: the owner of the runner's argument behaviour.

Cause found: a `.rs` path is not a chosen test file, so it is forwarded to `node --test`, which loads it and fails
`ERR_UNKNOWN_FILE_EXTENSION`, after the land has already made its candidate and run the earlier gates.

## Footprint

`scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`, `changelog.d/261208-1153-land-gate-blockers-runner-path.md`.

## Steps

1. Prior art: `git log -S'forwardedArgs'` to see which flags (`--test-name-pattern`, `--test-reporter`) are meant to
   pass through; keep them.
2. In the argument parser, after `--shard` handling and before any build or child is started: a positional argument
   (not starting with `-`, and not the value of a flag that takes one) that does not end in `.test.mjs` is refused
   with exit 1 and a line naming it: `run-tests: <path> is not a *.test.mjs file the runner can run (cargo tests run
   under cargo test, not through --test)`.
3. A path that names a missing `.test.mjs` file keeps today's behaviour (the empty-run refusal), unchanged.
4. Changelog fragment: `fgos land --test <non-test path>` is refused by the runner in milliseconds.

## Verify

Owning proof: `test/scripts/run-tests.test.mjs`, a case "a positional path that is not a test file is refused by
name before any child starts" (spawns the script with a `.rs` path next to a real test file, asserts exit 1, the path
in stderr, and that no host build was attempted). Why no existing test proves it: the file's cases cover shard and
chosen-file parsing but none passes a non-test positional.
`node --test test/scripts/run-tests.test.mjs`.

Limit stated plainly: the refusal fires at the `{tests}` gate, which runs after the seconds-long plan-contract and
citation gates; the land door does not know a project's runner. An earlier, generic refusal needs a `land.gates` key
(a protected config) and is left to the owner as an idea in the plan.

## Rollback

Revert the commit.
