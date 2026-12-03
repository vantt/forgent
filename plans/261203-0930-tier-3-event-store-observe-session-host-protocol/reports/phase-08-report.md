# Phase 08 report: event-store Node files

refactor(event-store): load the consumer manifest without node:fs

- `src/event-store/config.mjs` and `src/event-store/seal-coalescing.mjs` already did no file or process work; no change.
- `src/event-store/consumers.mjs` now loads the shipped manifest lazily with `createRequire` (works on every supported Node, unlike a JSON import attribute) and imports no `node:fs`. A failed load throws the registry error `unreadable manifest`.
- `rg -n 'node:fs|node:child_process'` on the three files is empty.
- `node --test test/event-store/consumers.test.mjs test/event-store/seal-coalescing.test.mjs`: 11 tests, 11 pass, 0 fail.
