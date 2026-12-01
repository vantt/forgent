# Phase 11 report: every item names its component

Branch `component-authority-layerings/p11`, landed as `e7257eae96`. Mapping, unplaced reasons and per-tier
counts: `reports/area-mapping.md`.

## Rounds

1. `aacb2c4473` (`claude`, gemini rate-limited): 371 open rows carry a component id or `unplaced` (305 placed,
   66 unplaced with reasons); `check_portfolio` refuses another area on a proposed row and warns on `unplaced`;
   `fgos backlog add` refuses `area-not-a-component` naming nearest ids; plans created on or after 2026-12-01
   need a footprint at every status; `plan-contract.md` and its rendered copies updated.
2. `2c4590232a` (`claude`): review fixes below.

The land pushed but failed writing its record (`git-wal-corrupt`, ticket `c-112562-1796132719618`); the
supervisor ran `fgos git recover` (event `07b62d38d5224602`) and the next land synced main.

## Verify

Worker: `cargo test -p fgos --test portfolio_check --test backlog_add` 18 + 20, plan-contract-check 47,
`cargo fmt` clean; the real backlog checks with 0 errors and one warning (66 unplaced). Reviewer re-ran
17 + 20 and 47 on `aacb2c4473` and checked all 371 open rows against the model: none invalid; only `area`
lines of `proposed` rows changed. The land gate passed.

## Review findings and dispositions

| # | Finding | Disposition |
|---|---|---|
| 1 | area check keeps its own model-directory lookup beside `authority::model_dir` | deferred as named debt: the test crates compile `portfolio.rs` by `#[path]` and cannot reach `authority.rs`; the fix moves `model_dir` to a leaf both use, outside this footprint. Backlog row opened. Today only a non-fgOS project's linked worktree is affected. |
| 2 | a corrupt model let `backlog add` accept any area | accepted; refuses `area-model-unreadable`, with a test |
| 3 | `copy_tree` written twice | deferred: also copied in `doc_locate.rs`; a shared test module is outside this footprint; noted in the same backlog row |
| 4 | two arguable placements, one inconsistency | accepted; `p-kqs6fjalvh` seat-binding, `p-l342hyqutt` config, `p-lkbkcthzmi` session-rotation |
| 5 | no `changelog.d/` fragment for `area-not-a-component` | deferred to phase 9, which owns this plan's changelog fragment |
| - | default area `unplaced`; no check without a model | reviewer judged both right; unchanged |
