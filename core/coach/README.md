# Coach views

Named Observe queries the coach reads (`fgos metrics query --def core/coach/observe/definitions`), so it never
composes a query to fetch its data. Which use case each view answers, the goal it measures and what the grammar
could not express: `core/skills/fgos-coach/references/views.md`.

**Versions.** Each file is `<view>.v<n>.query.json` and its `name` is `<view>.v<n>`. A changed view is a new file with
the next version; the old file stays until no reader names it, then it is deleted. A file is never edited in place
once a reader names it.

**Contract.** `packages/observe/rust/tests/coach_views.rs` (`cargo test -p fgos-observe --test all coach_views`) holds
every file here on its name, its output columns and its rows on `packages/observe/rust/tests/fixtures/coach-views/`.
A file with no entry in that fixture's `expected.json` fails the test.

**Window.** The caller's `--since`/`--until` bound a view, except `producer-silence.v1` and `coach-outcomes.v1`, which
read all history (`"window": "own"`).
