# Phase 1: declare the plan model in the pack and make the guard read it

## Inputs

- `plan.md` of this plan: Facts, Choices and the owner's answer (build now, 2026-12-17).
- What plan `261217-2108-plan-contract-one-coding-verb` landed (done, `28d303d2ed`): the verb `plan check` in
  `domains/coding/pack.yaml`; its asker `install_coding_pack` in `apps/fgos/src/main.rs` and `plan_check` in
  `apps/fgos/src/wiring/backlog_host.rs`, called by `check_ready` and by `widen_refusal` in `backlog_checkpoint.rs`;
  the manifest key `generatedFiles` and its reader; the one walk `pack_exec::shipped_all` and its land reader
  `derived_files` in `land.rs`; the fixture `apps/fgos/tests/pack_release.rs`.
- `packages/supervision/rust/src/plan_guard.rs` and its tests; `packages/host-runtime/rust/src/packs.rs` and its tests.
- `apps/fgos/src/wiring/head_relay.rs` (`plan_file_change_at`, `changed_plan_files`) and `apps/fgos/src/wiring/land.rs`
  (the consent hook in `run_land`).

## Files this phase may write

The footprint of phase 1 in `plan.md`.

## Steps

1. Run impact analysis upstream on `plan_file_change`, `is_plan_file`, `plan_file_change_at`, `packs::parse`,
   `shipped_all` and `plan_check`. Compare it with the caller list in `plan.md` and put the result in the phase note.
2. Add the optional key `planModel` to `domain-pack.v1.json` and to `packs::parse`, the way `generatedFiles` was
   added: a mapping with exactly three strings.
   - `contract`: the id the plan's frontmatter carries.
   - `files`: one repository-relative glob whose first segment is literal, so a pack cannot claim the whole tree.
   - `check`: a verb the same pack declares, with its sub-command if it has one. The contract file says what the host
     passes it: a plan directory with `--as ready`, or with `--only fast-lane --input -`.

   A missing, extra or malformed field is `pack-manifest-invalid`. `PackManifest` gains an optional `plan_model`.
   Extend the malformed-manifest proof in `packages/host-runtime/rust/tests/packs.rs`
   (`a_pack_manifest_loads_its_verbs_and_rows_and_each_malformed_one_is_refused_by_name`) with its cases.
3. Declare coding's model in `domains/coding/pack.yaml` beside `generatedFiles`: `contract: plan-v1`,
   `files: plans/*/plan.md`, `check: plan check`. Update the file's header comment, which lists what the host reads.
4. In `plan_guard.rs`, add `PlanModel { contract, files }` and replace `is_plan_file` with a lookup of the model whose
   glob covers a path (`fgos_write_scope::matches`; the crate is already a dependency). `plan_file_change` takes the
   list of models. With no model the file passes. With one, the footprint, host and claim rules apply as today, and
   the marker rule uses that model's `contract` value. Delete `is_plan_file`. Keep the refusal codes; print the marker
   id from the model.
5. In `pack_exec.rs`, beside `shipped_all`, add the function that lists the models of the shipped packs.
   - It reads the result of one `shipped_all` walk, so `run_land` reads the packs once: make `derived_files` and the
     model list take that one walk (for example, `run_land` calls `shipped_all` once and passes it to both).
   - An invalid pack is refused with its own code, as `derived_files` already does. No verified release, no pack, or
     no pack with a model answers an empty list. Two packs whose globs can name the same file
     (`fgos_write_scope::globs_meet`) answer `pack-manifest-invalid` naming both.

   `land.rs` and `head_relay.rs` pass the list down; `plan_file_change_at` and `changed_plan_files` take it as an
   argument, so their unit tests in `head_relay.rs` need no release. The head land port (`plan_file_change_in`) reads
   the list itself through the same function.
6. Make the check asker generic. `AskCoding`/`install_coding_pack` become an asker that takes the plan file
   (`plans/<dir>/plan.md`) and the check's arguments; the one `main.rs` installs finds the model that covers the file
   and runs its pack's `check` verb through `pack_exec::capture(<pack>, <check words + args>, ...)`, answering
   `Ok(None)` when no model covers it or its pack is not shipped. `backlog_host::plan_check` stops prepending
   `["plan", "check"]`; `check_ready` and `widen_refusal` pass the plan file. `PlanCheck::NotShipped` keeps its meaning
   ("nothing checked it"), so `supervision.rs` and the answers that carry `planCheck: "not-shipped"` do not change.
   Adapt the fake asker in `apps/fgos/tests/backlog_checkpoint.rs` to the new signature.
7. Update the tests.
   - `packages/supervision/rust/tests/plan_guard.rs`: pass the coding model to every existing case and change no
     expected code. Extend `a_path_that_is_not_a_plan_file_and_an_unchanged_plan_file_always_pass` (the owning proof
     of an uncovered file) so an uncovered file passes with all four rules on; move the `is_plan_file` asserts of
     `the_frontmatter_readers_the_checkpoint_reuses_read_the_plan_shape` to the lookup. Add two cases to
     `a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass` and
     `dropping_the_plan_v1_marker_refuses_and_a_legacy_plan_without_it_passes`: a covered new file with a `lead:` line
     is refused `claim-not-held` both with no `contract:` and with an unknown one; a second model with its own glob
     and id keeps its own marker.
   - `apps/fgos/tests/supervision_verbs.rs` and `apps/fgos/tests/head_relay.rs`: the two guard wiring proofs named in
     `plan.md` move onto a fixture release whose pack manifest is the repository's own `domains/coding/pack.yaml`
     (`pack_release.rs`, `Scene::with_pack`; the stub binary is never started for a land). They keep their codes. Add
     one case in `supervision_verbs.rs`: a release whose two packs declare meeting globs is refused
     `pack-manifest-invalid` and the trunk does not move.
   - `pack_release.rs`: the ready and widen cases keep their answers; give the stub manifest a `planModel` so the
     stub is still asked. Touch `pack_route.rs` only if the fixture's signature changes.
8. Update the three specs in place: the land spec (its "Must not own" entry on plan files, and the paragraph that says
   an unconfined `fgos land` is not guarded by the plan-file rules, which is stale since the consent hook), the
   supervision spec (the "Footprint escape" row) and the host invocation spec (the pack manifest). Add one decision
   history line that cites the owner's answer to q-dhuqnp3llv. Write the changelog fragment. Then re-pin the census
   (`node scripts/git-one-door-scan.mjs --root . --write-census`, and the declarations file if the scan asks), run
   `verify.regenerate.run` and commit what they changed.

## Verify

- `cargo test -p fgos-host-runtime -p fgos-supervision -p fgos-run-supervisor -p fgos-coding`: green.
- `cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos --test backlog_checkpoint` and
  `cargo test -p fgos --test all` (it holds `head_relay`, `pack_release` and `pack_route`): green, run outside the
  fgOS gate, because the land tests skip themselves inside it. Check the output for `skip:` lines.
- The searches of acceptance criteria 1 and 6 print nothing.
- `cargo fmt --all --check`; `cargo clippy -p fgos -p fgos-host-runtime -p fgos-supervision --all-targets -- -D warnings`.
- `fgos coding authority check --diff <branch point>`: no new violation.
- `fgos coding test run --base <branch point>`: green.

Pass: all of the above, and no existing guard case changed its expected code.

## Rollback

Revert the phase's commit. The manifest key, the guard and the wiring go back together.
