# Phase 4 report: no timer from a scratch project

Cause. The install plan in `packages/distribution/rust/src/timer.rs` skipped only when the installing environment's state root differed from the default `<home>/.local/state/fgos`. It never looked at where the project lives. A bench project such as `/var/tmp/r/cli-bench-2` run with the default state root (real HOME, no private `FGOS_STATE_ROOT`) passed that guard, found an activated host, and installed a real systemd timer for a throwaway directory. When the directory and its release were cleaned up the timer kept ticking and failed (166 failures). The removal side already exists: each timer fix sweeps marked units whose binary or `--dir` no longer exists; it only runs on a later `doctor --fix`, so it is not a gap to close. This was a guard gap only.

Fix. One condition in the same `Plan::Skip` door: `Host::is_scratch_project` skips when the project root is under `/tmp`, `/var/tmp` or `$TMPDIR` and not under the home directory (a home under a temp folder, as in tests, still installs). The skip message names the project and the rule. No config key.

Proof. `a_project_in_a_scratch_folder_installs_no_timer_but_one_under_home_does` in timer.rs (scratch homes, fake scheduler runner). `cargo test -p fgos-distribution`: 266 lib tests plus integration tests green.

No remainder or debt. Not covered: macOS `/private/tmp` canonical form (the root list is `/tmp`, `/var/tmp`, `$TMPDIR`).
