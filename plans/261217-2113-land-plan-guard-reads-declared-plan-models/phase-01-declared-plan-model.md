# Phase 1: declare the plan model in the pack and make the guard read it

## Inputs

- `plan.md` of this plan: Facts, Choices and the answer to its owner question. Do not start unless the answer is to go
  ahead.
- The landed result of plan `261217-2108-plan-contract-one-coding-verb`: the verb `plan check` in
  `domains/coding/pack.yaml`, its two host callers (`backlog_host.rs` before `ready`, `widen_refusal` in
  `backlog_checkpoint.rs`), the manifest key `generatedFiles`, and the fixture `apps/fgos/tests/pack_release.rs`.
- `packages/supervision/rust/src/plan_guard.rs` and its tests; `packages/host-runtime/rust/src/packs.rs` and its tests.
- `apps/fgos/src/pack_exec.rs` (`shipped`, `load_pack_rows`), `apps/fgos/src/legacy_exec.rs` (`resolve_payload`),
  `apps/fgos/src/wiring/head_relay.rs` (`plan_file_change_at`, `changed_plan_files`), `apps/fgos/src/wiring/land.rs`
  (the consent hook in `run_land`).

## Files this phase may write

The footprint of phase 1 in `plan.md`.

## Steps

1. Run impact analysis upstream on `plan_file_change`, `is_plan_file`, `plan_file_change_at` and `packs::parse`. Compare
   it with the caller list in `plan.md` and put the result in the phase note.
2. Add the optional key `planModel` to `domain-pack.v1.json` and to `packs::parse`: a mapping with exactly three strings.
   - `contract`: the id the plan's frontmatter carries.
   - `files`: one repository-relative glob whose first segment is literal, so a pack cannot claim the whole tree.
   - `check`: a verb the same pack declares, with its sub-command if it has one. The contract file says what the host
     passes it: a plan directory with `--as ready`, or with `--only fast-lane --input -`.

   A missing, extra or malformed field is `pack-manifest-invalid`. `PackManifest` gains an optional `plan_model`. Add
   the cases to `packages/host-runtime/rust/tests/packs.rs`.
3. Declare coding's model in `domains/coding/pack.yaml`: `contract: plan-v1`, `files: plans/*/plan.md`, and
   `check: plan check`.
4. In `plan_guard.rs`, add `PlanModel { contract, files }` and replace `is_plan_file` with a lookup of the model whose
   glob covers a path (`fgos_write_scope::matches`). `plan_file_change` takes the list of models. With no model the file
   passes. With one, the footprint, host and claim rules apply as today, and the marker rule uses that model's
   `contract` value. Delete `is_plan_file`. Keep the refusal codes; print the marker id from the model.
5. In `pack_exec.rs`, add the function that lists the models of every shipped pack.
   - It answers an empty list when the release ships no pack, or no pack declares a model.
   - It answers an error when the release or a manifest cannot be read, or when the globs of two packs can name the same
     file (`fgos_write_scope::globs_meet`).

   `land.rs` and `head_relay.rs` turn the error into the refusal `plan-model-unreadable`, and otherwise pass the list
   down. `plan_file_change_at` takes the list as an argument, so its own test needs no release. Then make the two host
   callers of the check take the pack and verb from the model that covers the plan file, and delete the verb they name.
   A plan file no model covers is not checked, like a pack that is not shipped.
6. Update the tests.
   - `packages/supervision/rust/tests/plan_guard.rs`: pass the coding model to every existing case and change no expected
     code. Move the `is_plan_file` cases to the lookup. Add three cases: an uncovered file passes with all four rules
     on; a covered new file with a `lead:` line is refused `claim-not-held` both with no `contract:` and with an
     unknown one; a second model with its own glob and id keeps its own marker.
   - `apps/fgos/tests/supervision_verbs.rs` and `apps/fgos/tests/head_relay.rs`: the fixture release ships a pack whose
     manifest is the repository's own `domains/coding/pack.yaml` (use `pack_release.rs`). The two
     existing refusal tests keep their codes. Add one case in `supervision_verbs.rs`: a broken manifest is refused
     `plan-model-unreadable` and the trunk does not move.
7. Update the three specs in place: the land spec (its "Must not own" entry on plan files, and the new refusal code), the
   supervision spec (the "Footprint escape" row) and the host invocation spec (the pack manifest). Add one decision
   history line that cites the owner's answer. Write the changelog fragment.
8. Run `verify.regenerate.run` and commit what it changed. The mutation census holds digests of two files of this phase.

## Verify

- `cargo test -p fgos-host-runtime -p fgos-supervision -p fgos-run-supervisor -p fgos-coding`: green.
- `cargo test -p fgos --test supervision_verbs` and `cargo test -p fgos --test all` (it holds `head_relay` and
  `pack_route`): green, run outside the fgOS gate, because the land tests skip themselves inside it. Check the output
  for `skip:` lines.
- The searches of acceptance criteria 1 and 6 find nothing.
- `fgos coding test run --base <branch point>`: green.

Pass: all of the above, and no existing guard case changed its expected code.

## Rollback

Revert the phase's commit. The manifest key, the guard and the wiring go back together.
