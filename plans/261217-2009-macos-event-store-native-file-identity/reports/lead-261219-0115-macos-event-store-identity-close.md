# Closing report: the Event Store's native file identity on macOS

## Outcome

The plan branch `macos-event-store-native-file-identity/plan` landed on main as `2147ce3cf6` (land ticket
c-30731-1797617429316). On macOS the `fgos-event-store` crate now names a file by the volume UUID and inode. Production
appends refuse with `event-store-unsupported-platform` wherever `platform_supported()` is false, so macOS still records
no events. The crate's own tests run on a macOS runner, and the macOS leg of `ci.yml` no longer leaves the crate out.

## Evidence per criterion

| # | Criterion | Evidence | Status |
|---|---|---|---|
| 1 | own clone and moved clone open, copy refused, on macOS | `event-store-macos` run [50346719602](https://github.com/vantt/forgent/actions/runs/50346719602) on tip `166e905a8f` (the merged tip): `identity_is_stable_and_copies_moves_and_machine_changes_refuse ... ok`, `a_clone_moved_to_another_path_keeps_its_store_id ... ok` | met |
| 2 | store opens after a remount under another device number | same run: `a_store_opens_after_its_volume_comes_back_under_another_device_number ... ok` | met |
| 3 | unsupported platform refuses and leaves no `store.json` | same run: `a_production_append_is_refused_where_the_store_does_not_run ... ok` | met |
| 4 | crate tests pass on `macos-latest`, each gate names its need | same run green; the gates name a Git write or the supported-platform switch (phase 1) | met |
| 5 | Linux unchanged | release check c-15872-1797614373785: `fgos-event-store` lib 10 passed, `tests/all.rs` 187 passed / 1 ignored, `git_children`, `read_head_children`, `sync_unchanged_mirror`, `v_event` green | met |
| 6 | spec states the macOS identity and that writes stay refused | `docs/platform/event-store/spec.md`, landed | met |
| 7 | [debt-ok] macOS leg of `ci.yml` keeps `fgos-event-store` | landed; crate list and comment merged with the Git journal plan's text | met |
| 8 | [debt-ok] seal, sync and publish tests run on macOS | not done | debt, below |

The earlier run 50223804136 (tip `e0fc2959d6`) was also green. Main's merge changed `fgos-git`, which the crate
depends on, so the run was dispatched again on the merged tip rather than taken as still valid.

## Closing gate

`fgos release check --worktree <plan worktree>` ran twice on tip `166e905a8f`. Neither red is this plan's. The branch
changes no path under `apps/`, `packages/git`, `packages/terminal-control` or `packages/workflow`.

- c-13741-1797614031901: red on `apps/fgos` `wiring::mailbox_body::...a_missing_ref_or_blob_is_expired`
  (`git-driver-io: No such file or directory`), the load flake of row p-gh6ihriifc. The Rust step stopped there
  (p-jiyel5iw52), so the event-store tests did not run, and the gate was rerun. Friction recorded
  (`git-driver-io-enoent-under-gate-load`).
- c-15872-1797614373785: Node, authority and fmt green. Rust is red only on
  `herdr_driver_fake::commands_do_not_inherit_the_callers_descriptors` ("descriptor limit too low"), row p-4p463ojp5j.
  The `fgos` app binary passed (754). The step stopped there, so four crates after it did not run. The lead ran them
  by hand on the plan tip: `fgos-work-state`, `fgos-work-item` and `fgos-yaml-doc` are green. In `fgos-workflow`,
  `tests/admission.rs` `a_writing_unit_is_admitted_once_binds_its_worktree_and_its_settle_releases_it` fails the same
  way on main `d01be050aa`. It is trunk red, or a result of the lead's confined sandbox. It was raised for an owner
  (event 4ac177258c295dca).

`test/repo/ci-workflow-advisory-legs.test.mjs` cannot load the native addon from the lead's read-only worktree
(`git-addon-not-shipped`). That test asserts only the legs' structure. Parsing main's and the branch's `ci.yml` shows the
only difference is the `run` text of the macOS `cargo test` step.

## Named debt (criterion 8, `debt-ok`)

Phase 2 step 3 is not done. It would lift the in-crate gates that need only a Git write now that the journal port is on
main. That touches about 20 test files and needs more macOS runs. While this plan ran, a lead could not open a writing
case (`fgos workflow propose` output truncated, friction `workflow-propose-output-truncated`). The remainder belongs to
p-zsy3fmbcpd, which already asks for the whole crate on macOS, so no new row is opened. Those gated tests stay
red-by-gate on macOS until it lands.

## What stays red in the macOS `npm test`

The store is still switched off on macOS (owner decision 34). The ten direct store failures of CI run 49996400556
(status, sync, JSONL export, ownOrigin, write admission, raw append) still stop at `platform_supported()`. The init test
and the two release-harness tests that name the code also stay red. The topic register case of
`fgos-coding-knowledge grows an existing unit ...` now stops at the same refusal, not at the missing identity. All of
these belong to p-zsy3fmbcpd.

## Cleanup

The land removed the plan worktree and deleted the branch (`worktreesKept` empty). It kept retained chain
`land-33267-1797617442484342396-2` (`land-cleanup-deferred: operation-id-conflict`), which is the land door's own to free.
