# Phase 7: outcomes, fingerprint and result store

Capability: `code:implement`. Implements D7, D16, F1 to F4, F8, P9, P10. Criteria 4, 6, 7. Selection does not change yet.

## Inputs

- The three adapters. Discussion section 6: "Dấu đầu vào", "Kết quả test", "Kho dữ liệu của bộ chọn".

## Files

`domains/coding/rust/**`.

## Steps

1. **Outcomes.** Read JUnit with suite, classname, file, time and flaky marks. A listed test with no result is missing; one
   marked ignored is skipped. A missing or cut file, a duplicate identity, or a nonzero exit over an all-green file is a
   red without all its names. Red then green on a rerun is flaky.
   - A listed test with no result makes the run red, not only a name under `missing`.
   - A `<failure>` or `<error>` outside a test case (a suite hook) is a red.
   - A case holding both `<failure/>` and `<skipped/>` is red, not skipped.
2. **Fingerprint.** Hash of the inputs' content, the names in listed directories, probed paths that do not exist, the
   command, the chosen compile group, the tools and runner really used, the fgOS release, the system, the declared
   environment, and `{base}` when used. Committed files take git's hash; edited or untracked ones are hashed from disk. An
   input the adapter cannot name means no fingerprint.
3. **Store.** `.fgos/runtime/coding/test-results.db` in the main checkout: WAL, one transaction at the end of a run, rows only
   added, equal lists stored once, rows older than `resultDays` removed. Each result keeps its own list, the commit, and
   whether the tree was clean.
4. Mark a list complete only for a green, unfiltered run of the whole unit. When a binary was red under the trace and green
   without it, remember to run that same compiled binary untraced; a rebuilt one is traced again.
5. A write or read that fails is one printed line and changes no answer. A sandboxed run falls under this.

## Verification

`cargo test -p fgos-coding --test all results`, then `fgos coding test run --base <plan branch>`. Pass: green with more than zero tests; the kill, 20-writer and
damaged-file cases use real processes. A reviewer and a red team read this phase.

## Rollback

Revert the phase merge, later phases first.
