# Phase 3 report: land --paths commits only named paths

- Removed `leftover_reports` and its call in `paths_attempt` (`packages/supervision/rust/src/land.rs`). Only caller was `paths_attempt` (rg cross-check; GitNexus not consulted). Door-written files (index, closed rows, widens) unchanged.
- Retired test: `a_plan_land_that_turns_done_lands_and_names_the_untracked_files_under_its_reports_only` (behaviour removed).
- Owning proof: `a_plan_land_that_turns_done_commits_only_the_named_paths_and_leaves_untracked_report_siblings_untracked` in `packages/supervision/rust/tests/land.rs` (siblings stay untracked after the plan-done land; naming `reports/**` lands both).
- Spec: `docs/platform/supervision/spec.md` "Lead to land" gained the named-only sentence; one decision-history entry dated 2026-12-08.
- Skill text: `rg` over `core/skills` and `domains` found nothing telling leads that reports land by themselves.
- Historic `CHANGELOG.md` line 93 still describes the removed behaviour; it is release history and was left alone.
