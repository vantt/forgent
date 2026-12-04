# Phase 6 report: plan close lands its leftover report files

## What changed
- `packages/supervision/rust/src/land.rs`: new `leftover_reports`, called from `paths_attempt`. For each plan whose
  `plan.md` the land names and turns `done` (not done at the target tip), every untracked file under
  `plans/<dir>/reports/` joins the same commit. Through the git door (`preflight_commit` dirty list + `blob_at`);
  no `Command::new("git")`. Files are named in `LandOutcome.landed_paths`. Nothing is removed.
- `packages/supervision/rust/tests/land.rs`: `a_plan_land_that_turns_done_lands_and_names_the_untracked_files_under_its_reports_only`
  lands `p05-uncommitted.patch` and `handoff.md`, names them, and leaves untracked `elsewhere.txt` untracked.

## Commands
- `cargo test -p fgos-supervision --test land` -> `122 passed; 0 failed`
- `cargo fmt --all --check` -> clean (after `cargo fmt -p fgos-supervision`)

## Not done
Step 3 (supervisor host step landing files closed plans already left) needs an activated release; not run.
