# Phase 1: Verify reports every red cheap check together

Capability: `code:implement`. Implements D1 of `ds-3l4p5jn5vf`.

## Inputs

- `plan.md` of this directory: Design and Acceptance criteria.
- `domains/coding/rust/src/verify.rs` (`verify`, `Verified`, `render_text`), `settings.rs` (`VerifyCheck`,
  `verify_checks`, `checks_digest`), `cli.rs` (`verify_verb`), `test/run.rs` (`interrupted`, read only).
- `core/config-schema/verify.schema.yaml`: `checks` and `tests` as the pattern for the new key.
- `domains/coding/AGENTS.md`, Pre-land verification: the steps before the land.

## Files this phase may write

The phase's footprint in `plan.md`, nothing else.

## Steps

1. **The key.** Add `verify.cheapChecks` to `core/config-schema/verify.schema.yaml`: an array of non-empty strings,
   `x-fgos-scope: project-only`, `x-fgos-sensitivity: command`, a `$comment` starting `justification:` as `tests` has,
   and a description that states the rule as an exception to the stop described at `checks`. Do not change the
   description of `checks` (plan, Design: no text passes both hosts). Add the key with `[]` to `core/config-standard/verify.yaml`, its
   `@fgos:doc` lines as the schema renders them.
2. **The reader.** Give `VerifyCheck` a `cheap: bool`. Read `verify.cheapChecks` in `settings.rs` and
   apply it in `ladder` (`verify.rs`), to the declared checks or to the defaults, whichever will run; a name that matches
   none is an error naming the key and the name. `checks_digest` adds `"cheap": true` to the entry of a
   marked check and nothing to an unmarked one. The default ladder in `test/cargo.rs` sets `false`.
3. **The loop.** Implement the four rules of the plan's Design in `verify`. `passed` only ever goes from true to false.
   `Verified` gains the names of the checks that did not start, and `render_text` prints `<name>: not started` for each,
   after the checks that ran; `verify_verb` adds them to the JSON answer as `notStarted` when there are any. The
   evidence file gains no key. Correct the module comment. Keep the function name `verify` and any Git spawn line as they
   are: `scripts/lib/git-one-door-declarations.v1.json` identifies such lines by function and digest.
4. **Proofs**, in the files that own these behaviours:
   - `tests/verify.rs`: two red cheap checks, then an unmarked one: both are in the evidence with their exits, the
     unmarked one did not run and the text names it, the evidence says failed. All cheap green: the unmarked check runs.
     One red cheap check between green ones: the later cheap check still runs. A red unmarked check followed by a cheap
     one: the run ends, as today. A signal caught during a cheap check: the next cheap check does not start and the run
     is `verify-interrupted` (in its own process, as the interrupt flag is global to one).
   - `tests/test_verbs.rs`: through a real config file, two red cheap checks give exit 1, both names and `notStarted` in the JSON
     answer; the test names contain `verify`; an unknown name in `cheapChecks` is refused `settings-invalid`, exit 2.
   - `tests/verify.rs`, `ladder`: with no declared checks, a named default check is marked and the others are not.
   - The unit test in `settings.rs`: the names are read; an unmarked list keeps the digest it has today (assert the literal
     digest, computed before the change).
   - `golden_snapshot.rs`: extend `verify_checks_and_tests_come_only_from_the_trusted_root_and_never_from_the_global_layer`
     with `cheapChecks`.
5. **This repository's value, by the lead itself**, on the plan branch after the code is merged there; not in a worker's
   unit. If `git ls-files -v .fgos/config.yaml` shows `S`, clear it (`git update-index --no-skip-worktree`) and restore
   the file from HEAD. Under `verify` add `cheapChecks: [plan-contract, authority, fmt, citations]` with the `@fgos:doc`
   line that `npm run fgos:dev -- config standard --path verify.cheapChecks` prints and
   `@fgos:why [owner] <the approval question id>: ...`. Commit with the hook on, and confirm with `git show --stat` that
   the file is in the commit.
6. **The texts.** Say what the command now does in `domains/coding/AGENTS.md` (step 3 of Pre-land verification; drop its list of this
   repository's checks, as the file ships to every project and `verify.checks` is the source),
   `domains/coding/pack.yaml` (the description of `verify`), `docs/how-to/use-fast-test-feedback-commands.md` (section
   `fgos coding verify`; its list of this repository's checks also lacks the plan contract) and
   `docs/platform/component-authority/spec.md` (rule 17, and one decision-history entry: why a second key and not a mark
   on the entry). Add the changelog fragment, `- Changed: ...`.

## Verify

```sh
cargo test -p fgos-coding --test all verify
cargo test -p fgos-coding --lib settings
cargo test -p fgos-config verify_checks_and_tests
npm test -- test/config/committed-config-render.test.mjs
fgos coding test run --base <branch point>
```

Pass: all exit 0, and the grep of acceptance criterion 4 shows only the hits it allows. Then the pre-land verification of
`domains/coding/AGENTS.md`.

## Rollback

`git revert` of the phase's commits. The key can stay in a config file: a release without it only warns.
