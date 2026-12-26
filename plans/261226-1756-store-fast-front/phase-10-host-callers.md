# Phase 10: Host callers move to the one door

Capability: `code:implement`. Decisions: Y1, Y2, X3, §6.7, §6.8; rule L10.

## Inputs
- `git grep -l fgos_store -- 'apps/fgos/**'`, and `fgos dispatch decide --for impact-analysis --json` for the blast radius,
  cross-checked with grep; the door of phase 9.
- `apps/fgos/src/wiring/{identity_log,backlog_door,backlog_host,backlog_checkpoint,knowledge,mailbox_*,value_signals,events,init,gateway_control,session_write_publish}.rs`,
  `apps/fgos/src/invocation_doors.rs`; the activation path in `packages/distribution/rust`.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Move the wiring in `identity_log.rs` onto the store's door; Identity keeps its own port and its ledger stays as it is.
2. Hand in the owners' declaration files from `apps/fgos` (L1). Move the lookup of secret configuration (L3) and the policy of commands, workers and session ends (L2) out of the store and
   into the host: the store answers how old its data is and who holds a copy, the host decides when to call.
   Move the other host callers; only a reader that needs old history uses the legacy door.
3. Convert right after a release is activated, by that release, once the activation lock is free (its rank, 80, forbids
   `event-seal` under it). Activation and conversion are two steps: killed in between, the new release is active on `v: 1` and
   every store verb refuses with the command that finishes it. Activating the same release again finishes it too. If the
   conversion itself fails, activate the previous release again, only while the store is still at `v: 1`.
4. Add `fgos events revert-conversion` and its manifest and help rows. With `--release-hold` it only removes the hold marker, so that
   the clone may be converted again; activation refuses to convert while the marker is there and names that flag. `fgctl repair`, and any activation of a release that
   cannot read `v: 2`, refuses on a converted clone and names that verb.
5. Until conversion, a confined or lock-holding reader gets `store-not-converted`, naming the step that converts.

## Verify
`fgos coding test run --base store-fast-front/plan`. Pass: activation converts a scratch project once; a second activation of
a converted clone does nothing; one killed between the two steps is finished by activating again; `fgctl repair` refuses.

## Rollback
Revert; not landed before phase 12.
