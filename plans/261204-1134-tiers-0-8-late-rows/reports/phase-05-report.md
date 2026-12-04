# Phase 5 report: CI builds the host before the head-request test

## Changed

`.github/workflows/process-containment.yml`: new step "Build the host binary" (`shell: bash`,
`cargo build --locked -p fgos --bin fgos`) placed immediately before "Test containment drivers" (`cargo test -p fgos-process
-p fgos-run-supervisor -p fgos-agent-protocol`). It runs on all three matrix OSes, after the pkm build-env step the cargo
steps need.

## Verify

- `cargo build -p fgos --bin fgos`: `Finished dev profile` (1m01s).
- `cargo test -p fgos-run-supervisor --test head_request` right after the host build: 97 passed, 1 failed
  (`only_the_head_request_handover_...`, `NotFound` copying `target/debug/examples/internal_harness`). That is the
  run-supervisor example, not the host. `--test head_request` alone does not build examples; the package-level
  `cargo test -p fgos-run-supervisor` in the workflow does. After `cargo build -p fgos-run-supervisor --examples`:
  `test result: ok. 98 passed; 0 failed`.
- YAML parse: not machine-checked. `actionlint` is absent, `node` has no `yaml` module here, and python/ruby calls were
  not approved in this sandbox. The edit is one step in the existing list with matching indentation; re-read by eye.

## Debt-ok part of criterion 6

Not met yet: the first ubuntu CI run of the `containment` job after merge is a wait. The workflow triggers on push to
`main` when `.github/workflows/process-containment.yml` changes, so it runs on landing; record its result at plan close.
