# Phase 4 parity: `fgos authority check --all` against the Node measurement

Probe on this worktree (base 423e9e77e4 plus the phase commit), same tree on both sides, 2026-12-07.

- Rust: `npm run fgos:dev -- authority check --all --json` (the checkout's `.fgos/config.yaml`, skip-worktree here and
  absent on disk, was restored from `HEAD` for the run so `authority.modelDir` resolves; it is not part of the commit).
- Node: `FGOS_HOST_BIN=<dev host> FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs`, the `as declared`
  rows of its report (the host binary is needed because the test loads the model through `fgos authority model`).

## Counts per layering and rule

| Layering | Rule | Node violations | Node files | Rust violations | Rust files |
|---|---|---:|---:|---:|---:|
| `hexagon` | `order-downward` | 223 | 106 | 223 | 106 |
| `hexagon` | `port-wiring` | 468 | 174 | 468 | 174 |
| `stack` | `order-downward` | 0 | 0 | 0 | 0 |
| `orchestration-ring` | `order-downward` | 11 | 7 | 11 | 7 |
| `domain-scope` | `isolation` | 0 | 0 | 0 | 0 |

Beyond the counts, the violation lists were compared as multisets of `(from, fromValue, to, toValue)` per layering
and rule: identical in all five rows (0 only in Node, 0 only in Rust).

| Coverage | Node | Rust |
|---|---:|---:|
| Covered files scanned | 2127 | 2127 |
| Unowned files | 0 | 0 |
| Ambiguous prefixes | 0 | 0 |

## Differences, each explained

1. Node's `hexagon ... after re-rank` rows (same 223 / 468) apply a hand-written re-rank of five component ids
   (`applyHexagonRerank`). That is a one-off measurement variant of the Node test, not a rule; it is not ported and
   changes no count on this tree.
2. Node prints no edge count; Rust reports `counts.edges` = 4135 (it was 4120 at phase 3's probe; the 15 more are the
   edges of the files added to the tree since, mainly the Rust modules and tests of phases 3 and 4).
3. Rust lists 19 `unchecked` covered files (18 TypeScript files of `apps/fgos-gateway/web/`, its `vite.config.ts` and
   `vitest.config.ts` among them, and `packages/distribution/rust/src/launcher.sh`): source files no reader reads.
   Node never reported them.
4. Rust lists all 160 `exceptions` lines (119 `hexagon`, 22 `orchestration-ring`, 19 `stack`) and marks 13 as
   `changesNothing` (12 `hexagon`, 1 `orchestration-ring`). Node's `exceptionsChangingNothing` guard runs only for the
   blocking `stack` layering, where it finds none (also none here). `--all` reports the 13 and does not fail on them;
   `--diff` refuses a new line that changes nothing.
5. The Node test also failed two unrelated tests in this environment: `A4 boundary guard ...` (`git-addon-unavailable`:
   no Node addon in this worktree) and `config has one test door ...` (`test/report/decision-index.test.mjs` writes a
   config file outside the config fixture helper, left by the model-directory phase). Neither touches the layering rules.

## Diff mode on the real tree

`npm run fgos:dev -- authority check --diff 57ec4ec2eb` (the base the plan started from, against this working tree;
10 s): exit 0, 702 violations at head, 0 new, 5 old on touched files (listed as report only), 0 problems. The phase
1 to 4 changes add no violating edge.
