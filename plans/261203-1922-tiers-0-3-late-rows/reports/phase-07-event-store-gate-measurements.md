# Phase 07 report: event-store gate measurements

Status: done. The CLI append bench ran on the owner's host on 2026-12-04; the claim path fits the section 17 baseline, move and settle miss it in part.

## What `--cli-append` does

`node scripts/event-store/v-spawn-bench.mjs --cli-append` measures the CLI end to end (spec section 17, budget (b)).
It stages its own release, so no pre-activated host is needed:

1. It builds a release from the checkout and stages it in a private state root beside the fixture; nothing outside `--root` is written.
2. The seed and the checkout inspect run from the staged release's legacy-node payload.
3. take (claim), move and return (settle) run through the `fgos` CLI at 1, 10 and 20 sessions.
4. Each row's p95 is compared with `CLI_APPEND_BASELINE_P95_MS` (spec section 17); the row records `baselineP95` and `withinBudget`.

## Host run, 2026-12-04

Owner's host, main at 17a347fef9, ext4, 13th Gen Intel i7-13700 (24 logical CPUs), 40 samples per row, 0 errors in all 9 rows, release sha256:65635474ffcb.

```sh
node scripts/event-store/v-spawn-bench.mjs --cli-append --root /var/tmp/r/cli-bench-3 --out /var/tmp/r/cli-bench-3.json
```

Milliseconds. Baseline is the section 17 p95.

| Row | p50 | p95 | p99 | Baseline p95 | Within budget |
|---|---|---|---|---|---|
| claim 1 | 306.2 | 365.7 | 434.1 | 2174 | yes |
| claim 10 | 579.6 | 810.6 | 869.3 | 19521 | yes |
| claim 20 | 1007.1 | 1479.0 | 1605.3 | 37430 | yes |
| move 1 | 266.4 | 339.3 | 359.9 | 125 | NO |
| move 10 | 473.1 | 693.1 | 765.4 | 290 | NO |
| move 20 | 743.0 | 1187.5 | 1335.4 | 480 | NO |
| settle 1 | 406.2 | 440.7 | 446.0 | 776 | yes |
| settle 10 | 1088.7 | 1374.8 | 1426.2 | 873 | NO |
| settle 20 | 1817.6 | 2575.8 | 2679.9 | 1556 | NO |

## Verdict

- claim fits the baseline at 1, 10 and 20 sessions.
- move misses at every session count.
- settle fits at 1 session and misses at 10 and 20.

The gap stays on row p-4cwsrjwf5f: the backlog door refused a separate gap row as a near duplicate of it. That row is done when a host run fits every row or the owner sets a CLI-process budget in the spec's decision history.

## Still waiting

Items 5, 9 and 10 of the gate table wait on p-ban7xykmtf (real forge probe) and p-ychq22hffn (windows-x64, macOS and WSL2 hosts); both are owner items.
