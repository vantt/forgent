# Integration report: coding toolchain port, Rust first

Run 2026-12-20 on main at the land of phase 5 (commits 24f7d553e4, 942584855f, a2ce0a4047 line, 84d1fa6c14, 7a452bcff0).

| Criterion | Command | Result |
|---|---|---|
| 1 | `rg -n 'cargo::\|node::' domains/coding/rust/src --glob '!**/test/toolchain*' --glob '!**/authority/**'` | no hits. `coding test plan --json` equality before/after: `reports/plan-output-before-after.md` (phase 3, diff of the `data` objects is 0 lines on two bases). Moved tests pass (`cargo test -p fgos-coding`). |
| 2, 3 | `cargo test -p fgos-coding --test all verify` | 13 passed (default ladder order, clippy argv pinned to `.github/workflows/ci.yml`, declared checks win, `verify-checks-undeclared` kept, lint proposal present/absent) |
| 4 | `cargo test -p fgos --test all start_context`; `cargo test -p fgos-agent-start-context -p fgos-agent-context-engine` | 7 passed; 133 + 17 passed (list-fact vectors, `rule-when-value-invalid`, v2 set with `language` rule reads) |
| 5 | `rg -n -i 'cargo\|clippy\|rust'` on the discipline unit; `rg -n 'cargo '` on the implement skill | both empty; `coding-rust-compile-loop` carries `when: {domain: [coding], language: [rust]}` |
| 6 | `fgos coding authority check --all --json` | 0 violations, 0 problems. |

Closing gate: the owner's standing instruction for this run replaced `fgos release check` with `fgos coding verify --base origin/main` on the combined tree (plan-contract, authority diff, fmt, citations, affected tests). The last verify on the combined phases 3-5 tree was red only on `head_request` tests of `fgos-run-supervisor` that pass when run alone (load flakes, trunk red, none touched by this plan): a_release_check_step_holds_the_release_build_target_open..., a_waiting_marker_younger_than_60s..., a_red_check_names_its_log..., release_run_start_reaps_leftover... and three more of the same file.

Debt: none. Follow-up for projects with Node tests and no `package.json`: set `startContext.languages` (labeled assumption of phase 3).
