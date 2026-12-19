# Closing report: the Event Store records on macOS

Delivered by applying the existing Event Store commit of `macos-es-writes-manual` (`1f27c9cdd0`) on top of main,
re-gating the lifted tests with the platform switch (so a Windows build still compiles), and bringing five crates back
into the macOS leg of `ci.yml`. Nothing of the holder-lock parts of that branch was applied.

## Criteria

| # | Result | Evidence |
|---|---|---|
| 1 | met | run 50530726624, step `First recorded write through the coding verb`: `authority_check_verb::recording_a_whole_tree_run_appends_one_score_event_to_the_projects_store_and_a_rise_leaves_the_run_green ... ok` (the target is `--test all authority_check_verb`: the coding tests are aggregated into `all`) |
| 2 | met | `lifecycle::platform_supported()` is `cfg!(any(linux, macos))`; `fgos-questions` calls it and has no `cfg!(target_os)` of its own (`rg 'cfg!\(target_os' packages/questions packages/event-store/rust/src` finds only the switch) |
| 3 | met | `a_production_append_is_refused_where_the_store_does_not_run` and `every_verb_refuses_on_a_platform_the_event_store_does_not_run_on` are gated `not(any(linux, macos))`; `cargo check --all-targets` for `x86_64-pc-windows-msvc` (fgos-event-store, fgos-questions) is clean |
| 4 | met except one named flake | every lifted test runs on macOS (steps `Event Store tests`, `Questions tests`: run 50530726624 green, 50532075892 green, 50533639200 green). Runs 50536084535 (4 tests) and 50537897786 (2 tests) were red on `publication-borrow-unavailable` in `sync_review`, `three_clones`, `walk_certified`: the lock-scope validation of `fgos-git` (`refs.rs`) refused. No gate was added for it; row p-f2bllhvhxm |
| 5 | met | Linux: `cargo test --locked -p fgos-event-store -p fgos-questions` green (188 + 32 + others, 0 failed); `cargo fmt --all --check` clean |
| 6 | met | each removed crate has a green whole-crate macOS run (below) |
| 7 | met | `docs/platform/event-store/spec.md` section 22 and the dated clarifications say Linux and macOS, `F_FULLFSYNC`, the matrix runs in `event-store-macos.yml`, power loss unmeasured; the packaging spec list equals the `ci.yml` list |
| 8 | debt-ok, partly | five crates returned; five stay out with a cause each (below), rows p-hjqlw76umc and p-kvujumakn7 |
| 9 | debt-ok | the APFS power-loss proof on a real Mac stays unmeasured; the spec and doctor say so |

## Crates back in the macOS leg

Run 50533639200 (`event-store-macos`, step `Crates the macOS leg leaves out for the Event Store`, one result line per
crate): `CRATE-RESULT fgos-questions green`, `fgos-work-state green`, `fgos-checkout green`, `fgos-observe green`,
`fgos-coding green`. Run 50530726624 shows the same five green. All five left the exclusion loop of `ci.yml`.

Still out of the macOS leg (run 50533639200 lines `CRATE-RESULT ... red`), none because of the Event Store:

| crate | what fails | cause | row |
|---|---|---|---|
| `fgos` | 60 tests (`mailbox_routes`, two `pack_release`) | hook facts of the tested CLIs are measured on Linux only so every CLI is quiet as untested (`unknown-name`, `Candidates: none`); `/bin/true` is missing on macOS (`agent-cli-missing`, `NotFound`) | p-hjqlw76umc, p-6vo5qjaaks |
| `fgos-mailbox` | 63 + 3 tests | same hook facts (`every drained CLI has a measured step bound`) | p-hjqlw76umc |
| `fgos-execution-engine` | 5 tests | machine private roots, launch pipeline, template discovery, the attempt lock lent to the supervisor, a stub-agent round | p-hjqlw76umc |
| `fgos-run-supervisor` | 46 tests | `caller-not-under-head`, closed reply: the gate process tree is not found | p-hjqlw76umc |
| `fgos-distribution` | 1 test, `a_head_target_is_listed_and_trimmed_to_its_own_budget_unless_a_process_uses_it` | green in 50530726624, red in 50533639200 and 50536084535: intermittent, so it was not returned | p-hjqlw76umc |
| `fgos-workflow` | advance-lock tests | unchanged: native lock (holder-lock plan) | p-kvujumakn7 |

## Changes beyond the commit taken

- The lifted gates are `cfg(any(linux, macos))`, not removed: without them the crates do not compile for Windows
  (`std::os::unix`, `fgos_process::test_support::install_script`). The gate is the switch itself, so no test is hidden by guess.
- `event-store-macos.yml`: the coding write runs through `--test all authority_check_verb`; a step reads every
  left-out crate whole and prints the first line after each panic, by count.

## Legs for the pushed branch (dispatch `ci.yml` run 50536081514, tip 02b36cccd; main was already red on the same Linux jobs, run 50531631491)

See the final message of the lead for the per-OS table of the pushed main tip.
