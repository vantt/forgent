# Phase 1: unit check key and persona

Capability: code:implement.

**Read:** `packages/execution/rust/src/loops/verify.rs`, `src/bind.rs` (persona order), `packages/execution/engine/src/unit_run/{start,run}.rs`,
`packages/workflow/rust/src/admission/port.rs` (`activity_unit_of`), `src/propose/mod.rs` (both `slice-verify-missing`
paths, the `--verify` in commands), `src/definition/{guide,validate}.rs`, `packages/session-host/contracts/head-permissions.v1.json`.

**Files:** the phase row's footprint.

## Steps
1. `capabilities.<cap>.unitVerify`: schema, standard, resolver order unit verify, unitVerify, verify; heads denied.
2. Declare it for `code:implement` in `.fgos/config.yaml`.
3. `propose` neither requires nor prints a slice verify for a role-run guide.
4. `unit.persona`: applied where the unit is loaded, producer seat only, checker takes the review activity's persona,
   persisted for `--resume`; cover `--unit`.
5. `compile` refuses unread keys (allowed list in the plan); loading stays as it is.
6. `definition-syntax.md` and a decision entry in the workflow spec.

**Verify:** `cargo test -p fgos-workflow -p fgos-execution` and `fgos coding test run --base <branch point>`.

**Rollback:** revert the phase branch.
