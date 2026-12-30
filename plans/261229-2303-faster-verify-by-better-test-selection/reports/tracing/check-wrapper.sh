#!/bin/sh
# Self-check for Phase 3 tracing measurement scripts.
# Runs the four wrapper cases (prove-wrapper.mjs) and all batch/F1/env/summary cases (prove-batch.mjs).
set -eu

dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

echo "=== Running wrapper proof (4 cases) ==="
node "$dir/prove-wrapper.mjs"

echo "=== Running batch, F1, env parity, and summary proofs ==="
node "$dir/prove-batch.mjs"

echo "=== All tracing measurement checks passed ==="
