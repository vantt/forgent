# Refresh of the Node check retirement plan (2026-12-18)

Read again at `073e5d617a` (origin/main), 103 commits after the old base `e555338d9a`.

## What changed since the old base

| Finding | Effect on the plan |
|---|---|
| Blocker `261217-2108-plan-contract-one-coding-verb` is on main (`8630fc885c`, `388f392445`, `8563895e7a`); the verb ships in rc.41 and later; this machine runs rc.42 | host step 1 holds here |
| Owner question q-nrnkovedlj answered A and acked | `verify.checks` gets the plan check; the owner runs that config step himself |
| `verify.checks` on main is still authority, fmt, citations, tests | the argv in Host steps is still the whole list |
| `scripts/plan-contract-check.mjs` was not changed since the old base; the verb was (`c7bb783b0e` wave cell optional, `16483a629e` intent at takeover) | the Node script now disagrees with the verb: it fails a plan whose wave cells are empty, so the commit hook refuses plans the contract allows. One more reason to retire it now; no behaviour of the script is lost |
| `d25fce56a3`: a new `exceptions` line in `components.yaml` must name the row that removes it | this plan only removes one line; no effect |
| `verify.regenerate.files` now also lists `docs/platform/observe/spec.md` and `docs/platform/workflow/spec.md` | added to the footprint only if `fgos coding authority render` rewrites them |
| `docs/platform/run-supervisor/spec.md:412` names the script in a dated history line (2026-12-11) | stays; criterion 1 allows dated history lines |
| No new caller: the live list of callers is the same files the footprint names (skills mirrors, doctrine, hook, its tests, model, census, four specs, generated views) | none |
