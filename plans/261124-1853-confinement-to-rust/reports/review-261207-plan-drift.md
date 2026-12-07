# Plan review 2026-12-07
- Blockers 261122-2108 and 261124-1433: done. Base cc78d4bf is an ancestor of main.
- Node twins: no src/ importer left. Remaining importers: test/runner/dispatch-confinement-credential-hygiene, provider-credential-renewal,
  provider-per-cli-credential-sources, credential-store, test/run-supervisor/bwrap-driver, test/config/facade, test/golden-recorders/confinement-driver.recorder,
  doors execution-s-node-seam.yaml and process-facts-proc.yaml, mutation-census.v1.json, test/node-files-baseline.txt. Footprint widened.
- Rust resolver now carries toolchain-cache (cargo, rustup, ort) read-only: keep all three (spec 9.4).
- CHANGELOG.md must not be edited; use changelog.d/.
- Live-head steps (phase 1 table, phase 4 spike, phase 5 after table) cannot run from a worktree: recorded by local bwrap reproduction, live rows handed to fg-server2.
- land/release gates stuck on this machine: no land; push branch only.
