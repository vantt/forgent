# Phase 1: The host trusts no unchecked release path

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-ad5kajxfdq`.

## Inputs

- `plan.md` Outcome 1, criterion 1; the row (Done when); tier-0 closing report
  `plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261203-0214-tier-0-close.md:32`.
- `packages/host-runtime/rust/src/activation.rs:30-40`: `activated_host_bin` takes `releasePath` from the activation
  record, makes it absolute and canonical, and looks for `bin/fgos` there, with no check that it sits under the
  project's release root.
- The checked resolvers the tier-0 work made: find them with `rg -n 'releasePath' --glob '*.rs' packages apps/fgos/src`
  (candidates: `packages/distribution/rust/src/{lib,release_rows,shim}.rs`, `apps/fgos/src/wiring/doctor/identity.rs`).

## Files it may write

`packages/host-runtime/rust/src/activation.rs`, `packages/host-runtime/rust/tests/activation.rs`, and its report.

## Steps

1. Find the check the other resolvers apply (release root containment, symlink refusal). If it lives in
   host-runtime, call it. If it lives above T0 (distribution is `T9-surface` and depends on host-runtime), move it
   down into `activation.rs` and ask the lead to widen the phase so the upper caller uses it too, deleting its copy
   in the same change (one door, bottom-up).
2. `activated_host_bin` refuses a `releasePath` outside the release root (and a symlinked escape) and accepts an
   inside one.
3. One owning test in `tests/activation.rs` for both cases.

## Verify

`cargo test -p fgos-host-runtime -p fgos-distribution -p fgos`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
