# Phase 1: turn the switch on for macOS and prove the first write

Parked: 2026-12-20 01:40, validate gate answers ask (size-not-covered, open-items) after judge and validate passed in case wf-run-1797704400343-7cc29814; the owner's grant is asked as q-un37y7oxmr (the lead sandbox cannot append a gate ask); lifts: q-un37y7oxmr

Resume note: `fgos workflow propose` for this slice answered `reply-too-large` (120-153 KB, cap 60 KB; shown as `host-output-unreadable` when larger), because its test scan still lists copies under `.claude/worktrees/agent-*` and `plans/*/reports` (46 of 61 in a small probe). On resume: commit 1f27c9cdd0 of `macos-es-writes-manual` already does steps 2, 3, 4, 6 and 7 and lifts the phase 2 gates; main has not changed its 32 files since its parent. Step 5 needs no edit. The unit fast-forwards the plan worktree to main, applies that commit and rewrites nothing. Slice list: `slices-phase-01.json` (writes name the commit's 32 files, not whole crates, which keeps the propose answer under its cap).

## Inputs

- `plan.md` of this plan, sections Facts and Choices.
- `packages/event-store/rust/src/lifecycle.rs` (`platform_supported`), `append.rs` (`append`),
  `tests/registry_identity_layout.rs`, `tests/all.rs`.
- `packages/questions/rust/src/usecase.rs` (`platform`), `packages/execution/node-addon/src/event_store.rs`,
  `apps/fgos/src/wiring/doctor/event_store.rs`.
- `domains/coding/rust/tests/authority_check_verb.rs`.
- `.github/workflows/event-store-macos.yml`.
- `docs/platform/event-store/spec.md`: the Linux-only bullet near section 22 and the open item 10.

## Files this phase may write

`packages/event-store/rust/**`, `packages/questions/rust/**`, `packages/execution/node-addon/src/event_store.rs`,
`apps/fgos/src/wiring/doctor/event_store.rs`, `.github/workflows/event-store-macos.yml`,
`docs/platform/event-store/spec.md`.

## Steps

1. Run impact analysis (upstream) on `platform_supported` and `append::append`; put the result in the phase note. Reuse
   what exists: `rg platform_supported` lists every asker, and no asker changes except as below.
2. In `lifecycle.rs` make `platform_supported()` true for `target_os` linux and macos; fix its doc comment and the
   section 16 wording it points at.
3. In `fgos-questions` `usecase.rs` delete the private `cfg!(target_os = "linux")` in `platform()` and ask
   `fgos_event_store::lifecycle::platform_supported()` (the crate already depends on the store). Keep the refusal code and
   change its text so it does not say "Linux only". Adjust `store_usecases.rs` and `store_real_event_store.rs` gates the
   same way (tests that only waited for the switch run everywhere it is on).
4. In `registry_identity_layout.rs` change the gate of the refusal test from `not(linux)` to `not(any(linux, macos))`; its
   name and assertions stay.
5. Check the doctor event-store row and the node addon message for "Linux only" text; make the text name the real rule
   (supported platform) and, on macOS, report the filesystem guarantee as unmeasured rather than failing.
6. Extend `event-store-macos.yml`: add `domains/coding/**`, `packages/questions/**` to the push `paths`, and a step
   `cargo test --locked -p fgos-coding --test authority_check_verb --no-fail-fast` after the Event Store tests. Keep
   `TMPDIR: /private/tmp`.
7. Update the spec: remove "Linux only" and the refused-until-proof sentence; state that writes run on macOS on
   `F_FULLFSYNC`, and that the APFS power-loss proof is unmeasured (section 22 item 10 stays open).
8. Run the Linux checks below, push the branch, and read the run with `gh run list --workflow event-store-macos.yml
   --branch <plan branch>` then `gh run view <id> --log-failed`. If GitHub is out of reach, ask the supervisor
   (`fgos supervisor raise --kind coordination-help --ref plan:261219-0244-macos-event-store-writes --reason "read the
   event-store-macos run of <branch>"`) and carry on with what does not need it.
9. For each failure in the new step, give one cause: a Linux assumption in a fixture (fix the fixture), a macOS defect
   in the code (fix the code: a `/proc` read, a missing primitive, a path or permission difference), or a cause owned
   by another row (name it). Never gate a test to hide a macOS defect. Push and read again until the first-write test is `ok`.

## Verify

- `cargo test --locked -p fgos-event-store -p fgos-questions` and `cargo test --locked -p fgos-coding --test authority_check_verb`: green on Linux.
- The `event-store-macos` run on the branch tip shows
  `recording_a_whole_tree_run_appends_one_score_event_to_the_projects_store_and_a_rise_leaves_the_run_green ... ok`
  and `a_production_append_is_refused_where_the_store_does_not_run` still in the Linux/Windows-gated set.
- `rg 'cfg!\(target_os = "linux"\)' packages/questions packages/event-store/rust/src`: no match for the switch.

Pass: all of the above.

## Rollback

Revert the commit; the switch is Linux only again.
