# Phase 07 report: event-store gate measurements

Status: done (code and spec in place; the measurement itself is a host step).

## What `--cli-append` does

`node scripts/event-store/v-spawn-bench.mjs --cli-append` measures the CLI end to end (spec section 17, budget (b)).
It stages its own release instead of needing a pre-activated host:

1. Builds a release tree from the checkout with `buildRustDistribution` into a temp dir.
2. Activates it in the fixture project with `fgctl init --from <tree>`, inside the fixture's private `FGOS_STATE_ROOT` (nothing outside `--root` is written).
3. Runs take/move/return through the activated `fgos` CLI at 1, 10 and 20 sessions.
4. Compares each p95 with `CLI_APPEND_BASELINE_P95_MS` and records `baselineP95` and `withinBudget` on each row.

## 2026-12-03 sandboxed attempt

It stopped at `fgctl init` with `git-predecessor-writer-live`: the process scan is hidden by the PID namespace, so activation refuses. No number was produced; the bench was not run again here.

## Host command

```sh
cargo build --release --locked -p fgos -p fgctl -p fgos-node-addon
node scripts/event-store/v-spawn-bench.mjs --cli-append --root <fresh dir under .fgos/runtime/tmp> --out <json>
```

## Still waiting

Items 5, 9 and 10 of the gate table wait on p-ban7xykmtf (real forge probe) and p-ychq22hffn (windows-x64, macOS and WSL2 hosts). Item 8 part (b) waits on the host run above.

## Checks

`node --check scripts/event-store/v-spawn-bench.mjs` and `node --test test/scripts/doc-health.test.mjs`: see result claim.
