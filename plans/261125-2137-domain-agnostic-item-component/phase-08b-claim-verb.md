# Phase 8b: The `claim` verb over the Git Remote port

Parked: reviewed and tested on branch domain-agnostic-item-component/p08b (tip c699fda664); every branch land fails 'prepare: git-output-limit' in the git door; lifts: supervisor (event d3a3fef371a29bc6)

Status: ready (q-zgdzw5lgfm answered A: add refs/fgos/claims/ to the port). Capability: code:implement. Decisions: D2 of `ds-aj3jnoasai` (an exclusive cross-machine claim is a
compare-and-swap on origin); criterion 16.

Split from phase 8 when phase 8 landed (`13fe2bd868`): everything of phase 8 except step 5b's adapter and the
registration of `claim` is on main. The claim logic already lives in the door behind `ClaimRef` and is proven against an
in-memory `ClaimRef` (`two_machine_claims_end_with_one_holder`, `a_released_claim_frees_the_ref_for_another_holder` in
`apps/fgos/tests/backlog_door.rs`). See `reports/phase-08-backlog-door.md` ("Deviations", "Second unit").

## Steps
1. After q-zgdzw5lgfm is answered: when the answer extends the port (option A), the port change in `packages/git/rust/**`
   needs a widen for criterion 16 (`fgos supervisor widen`), then the `ClaimRef` adapter over the Git Remote port
   (`packages/git/rust/src/remote.rs` `push_refs`, plain non-force push of a parentless claim commit to
   `refs/fgos/claims/<kind>/<id>`; on rejection fetch that one ref and refuse `held-other-machine:<host>` or
   `held-claimed:<role>`; release deletes the ref). Any other answer: follow it and record the deviation here.
2. Register `claim` beside the other five verbs (`BACKLOG_SUBCOMMANDS`, routing, the command manifest, `touchesState`).
3. Extend `two_machine_claims_end_with_one_holder` to two clones of one bare origin through the real adapter.

## Validation
`cargo test -p fgos --test backlog_door`; `fgos backlog --help --json` lists `claim`; `cargo fmt --all -- --check`.
