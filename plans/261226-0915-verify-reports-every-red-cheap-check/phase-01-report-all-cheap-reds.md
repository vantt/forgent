# Phase 1: Verify reports every red cheap check together

Capability: `code:implement`. Implements D1 of `ds-3l4p5jn5vf`.

## Inputs

- `plan.md` of this directory: Design and Acceptance criteria.
- `domains/coding/rust/src/verify.rs` (`verify`, `Verified`, `render_text`), `settings.rs` (`VerifyCheck`,
  `verify_checks`, `checks_digest`), `cli.rs` (`verify_verb`, read only), `test/run.rs` (`interrupted`, read only).
- `core/config-schema/verify.schema.yaml`: `checks` and `tests` as the pattern for the new key.
- `domains/coding/AGENTS.md`, Pre-land verification: the steps before the land.

## Files this phase may write

The phase's footprint in `plan.md`, nothing else.

## Steps

1. **The key.** Add `verify.cheapChecks` to `core/config-schema/verify.schema.yaml`: an array of non-empty strings,
   `x-fgos-scope: project-only`, `x-fgos-sensitivity: command`, a `$comment` starting `justification:` as `tests` has,
   and a description of the rule. Rewrite the description of `checks`: in order, stopping at the first that fails except
   that every check named in `verify.cheapChecks` runs. Add the key with `[]` to `core/config-standard/verify.yaml`, its
   `@fgos:doc` lines as the schema renders them.
2. **The reader.** Give `VerifyCheck` a `cheap: bool`. `verify_checks` reads `verify.cheapChecks` and sets it; a name no
   declared check carries is an error naming the key and the name. `checks_digest` adds `"cheap": true` to the entry of a
   marked check and nothing to an unmarked one. The default ladder in `test/cargo.rs` sets `false`.
3. **The loop.** Implement the four rules of the plan's Design in `verify`. `passed` only ever goes from true to false.
   `Verified` gains the names of the checks that did not start, and `render_text` prints `<name>: not started` for each,
   after the checks that ran. The evidence JSON gains no key. Correct the module comment.
4. **Proofs**, in the files that own these behaviours:
   - `tests/verify.rs`: two red cheap checks, then an unmarked one: both are in the evidence with their exits, the
     unmarked one did not run and the text names it, the evidence says failed. All cheap green: the unmarked check runs.
     One red cheap check between green ones: the later cheap check still runs. A red unmarked check followed by a cheap
     one: the run ends, as today.
   - `tests/test_verbs.rs`: through a real config file, two red cheap checks give exit 1 and both names in the JSON
     answer; an unknown name in `cheapChecks` is refused `settings-invalid`, exit 2.
   - The unit test in `settings.rs`: marks are read; an unmarked list keeps the digest it has today (assert the literal
     digest, computed before the change).
   - `golden_snapshot.rs`: extend `verify_checks_and_tests_come_only_from_the_trusted_root_and_never_from_the_global_layer`
     with `cheapChecks`.
5. **This repository's value.** In `.fgos/config.yaml` add `cheapChecks: [plan-contract, authority, fmt, citations]`
   under `verify`, with its `@fgos:doc` line and an `@fgos:why` naming the owner's approval, and refresh the doc line of
   `checks`. Copy the doc lines from `npm run fgos:dev -- config standard --path verify`; then
   `npm run fgos:dev -- config check` shows no finding on the `verify` section that main does not have.
6. **The texts.** Say what the command now does in `domains/coding/AGENTS.md` (step 3 of Pre-land verification),
   `domains/coding/pack.yaml` (the description of `verify`), `docs/how-to/use-fast-test-feedback-commands.md` (section
   `fgos coding verify`; its list of this repository's checks also lacks the plan contract) and
   `docs/platform/component-authority/spec.md` (rule 17, and one decision-history entry: why a second key and not a mark
   on the entry). Add the changelog fragment, `- Changed: ...`.

## Verify

```sh
cargo test -p fgos-coding --test all verify
cargo test -p fgos-coding --lib settings
cargo test -p fgos-config verify_checks_and_tests
fgos coding test run --base <branch point>
```

Pass: all exit 0, and the grep of acceptance criterion 4 is clean. Then the pre-land verification of
`domains/coding/AGENTS.md`.

## Rollback

`git revert` of the phase's commits. The key can stay in a config file: a release without it only warns.
