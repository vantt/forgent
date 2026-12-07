# Phase 4 report: rules, exceptions and the check verb

## What changed

Crate `fgos-component-authority`, module `check` (no dependency added; the crate still never depends on `fgos-git`):

| File | Role |
|---|---|
| `check/rules.rs` | the three rule kinds as pure functions over edges and a `Basis` (`order_downward`, `isolation`, `port_wiring`, `check_rule`), `owner_of`, `layering_value_for_file`, `check_model_coverage`, `exception_changes_nothing`, `is_covered`, and `Judge` (memoised owners over a loaded `Model`) |
| `check/run.rs` | `check_all`, `check_diff`, `check_plan`, the `Report` shape, the `BacklogRows` port, the `Side`/`Change`/`DiffInput` inputs, `Report::text()` |
| `check/tree.rs` | `MemTree::located_at(root)` and `insert`, so a tree of another commit resolves absolute imports like a `DirTree` of the checkout |

Wiring, `apps/fgos`:

- `wiring/authority.rs`: `fgos authority check` next to `render`: projection (`CheckRun::{All, Diff, Plan}`), `check_answer`; the provider answers a `VerbAnswer` (text unless `--json`, exit 1 on failure).
- `wiring/authority_git.rs` (new, outside the phase footprint; the planned deviation): the git adapter of the `Tree` port. `Checkout` opens the repository through `GitDriver::open_at`, resolves the base with `resolve_commit_ref`, lists the head with `tracked_paths` and the base with `list_tree`, reads blobs with `read_paths_at` (source files only: `.mjs .js .cjs .rs Cargo.toml`), reads renames and touched paths with `diff(WorktreeAgainst, renames)`. No `git` is run by hand.
- `wiring/portfolio.rs`: `open_rows` and the new `backlog_row_ids` share one `tracked_rows` reader (tracked rows only, through the Git door); the exception rule asks `BacklogRows::exists` through it.
- `src/cli/command-registry.mjs` entry and the two generated contracts (`command-routes.json`, `command-manifest.json`, regenerated with `node scripts/export-command-selectors.mjs`).

## CLI shape (for phases 5, 6 and 7)

```
fgos authority check --all                     [--json]
fgos authority check --diff <base>             [--json]    # any revision git resolves: HEAD~1, origin/main, a sha
fgos authority check --plan [--input <file|->] [--json]    # rows from stdin (default or "-") or a file
```

Exactly one of the three. Without `--json` the answer is text (what a land gate logs); with `--json` it is the
`fgos.v1` envelope. Exit 0 = nothing failed, 1 = failed (a failing run still prints its report), 4 = unknown flag
(refused by the route table). In a project with no model every mode answers `{"authority":"inactive","ok":true}` and
exits 0. A model file missing or invalid, a base that is not a commit, or an unreadable backlog is exit 1 with the
cause on stderr and no report.

Text lines, in order: `land-report: exception <path> <layering>=<value> (<row>)` for each valid new exception
(`--diff` only), then one line per violation (`[layering/rule] from (value) -> to (value)`, suffixed ` (new)` or
` (old, report only)` in a diff), one per problem (`[code] detail`), and a last summary line
`authority check <mode>: ok|refused; ...`.

`--plan` rows: a JSON array of `{ "path": "...", "component"?: "<id>", "layerings"?: {"<layering>": "<value>"}, "uses"?: ["<path>", ...] }`
(unknown keys refused). `layerings` are declared layerings only; `uses` are the files the new code is expected to
depend on; the placement overlays the model for the row's own path.

## JSON result shape (one shape for the three modes)

```
{ "authority": "active", "root": "<tree>", "mode": "all"|"diff"|"plan", "ok": bool,
  "violations": [ { "layering", "rule", "from", "fromValue", "to", "toValue", "status": "found"|"new"|"old" } ],
  "unchecked":  [ "<covered source file no reader reads>" ],
  "exceptions": [ { "path", "layering", "value", "component", "reason", "row": "p-..."|null, "changesNothing": bool } ],
  "problems":   [ { "code", "detail" } ],
  "counts": { "files", "edges", "violations", "new", "old", "unchecked", "exceptions", "unowned", "ambiguous",
              "byRule": [ { "layering", "rule", "violations", "files" } ] } }
```

- `--all`: `violations` are every violation (`found`); they never fail the run. `exceptions` is every line in the
  model. `problems` carry `unowned-file` and `ambiguous-owner`; any problem fails. `counts.byRule` is the score
  phase 6 records (one entry per layering rule, counts as in the parity report).
- `--diff`: `violations` lists the new ones (`new`, they fail) and the old ones on touched files (`old`, report only);
  `counts.violations` is the head total, `new`/`old` the listed numbers. `exceptions` lists only the lines new at
  head (a line is the same line when its path and layering values match; a reworded reason is not new).
  `problems`: `exception-no-reason`, `exception-no-row` (no `p-...` word in the reason), `exception-row-unknown`
  (named row not in the backlog), `exception-changes-nothing`, and `unowned-file`/`ambiguous-owner` for files the
  change adds.
- `--plan`: all violations are `new`; `problems`: `path-invalid`, `unknown-component`, `unknown-layering`,
  `layering-derived`, `unknown-value`, `layering-order-conflict` (ring against stack, the check `declare` runs),
  `unowned-file`.

How `--diff` judges: edges are read at the base tree and at the working tree, both over the head model's file
selection and judged by the head model; a violation absent from the base (after the renames git reports, old path
mapped to new) is new, one present is old and listed only when its file is touched. A model kept in the tree is also
loaded at the base (its files written to a scratch directory and removed) to find the new `exceptions` lines; a model
untracked or kept outside the tree has no history, so it is compared with itself. A model absent at the base makes
every line new.

## Verify

`CARGO_TARGET_DIR=/home/vantt/projects/forgent-worktrees/targets/cag-p04`, `-j 8`:

- `cargo test -p fgos-component-authority`: 57 lib, 11 `check_edges`, 21 `check_rules`, 28 `model_checks` pass.
- `cargo test -p fgos --test authority_check`: 3 pass (the wiring proof: fixture project that is not fgOS, model at `docs/architecture-model`, real commits).
- `cargo test -p fgos --test authority --test portfolio_check --test backlog_add --test cli_tests`: pass.
- `cargo test -p fgos --bin fgos`: 654 pass, 1 fails, `session_rotation_hook::...a_session_opened_by_hand_gets_the_rules_scoped_...` ("the project has no name"): reads project config this worktree lacks (its `.fgos/config.yaml` is skip-worktree and absent on disk); unrelated to this change.
- `node --test test/cli/fgos-manifest.test.mjs test/rust-host/command-routes.test.mjs test/cli/unknown-flag-rejection.test.mjs` against the dev host: all pass except `--dir ... accepted by every verb` (`decision-index`: Node git addon not shipped here). `test/rust-host/help-routes.test.mjs` needs a release build and was not run.
- `cargo fmt --all --check` clean; `cargo clippy -p fgos-component-authority --all-targets` clean.
- Parity: `phase-04-parity.md`, equal counts and equal violation lists per layering and rule.

Findings outside this phase: `test/architecture.test.mjs` test "config has one test door" fails on `test/report/decision-index.test.mjs`, which writes `.fgos/config.yaml` directly (left by the model-directory phase). The 13 `changesNothing` exceptions listed by `--all` are for phase 7's clean-up.

## Reused / deleted

Reused: the phase 3 readers and `covered_files`, `check_component_ring_stack_order` for `--plan`, the portfolio's tracked-rows reader, the Git door's read verbs, `VerbAnswer` for text and exit status. Nothing deleted: the Node guards and readers in `test/architecture.test.mjs` stay for phase 7.

## Deferrals

- `--all --record` and the measure event: phase 6.
- Gate entries, `{base}` use, the release check: phase 7 (no gate calls the verb yet).
- `--plan --input -` reads stdin inside the provider, not through the `native_invocation_reads_stdin` door of `main.rs` and `cli_projector.rs`, to stay inside the footprint; moving it is a few lines there if the lead prefers.
- The Node-only "after re-rank" hexagon variant is not ported (see parity).
- `SHARED_CORE_DIR` (`core/`) is a named constant in `run.rs`: the domain-scope reader also reads tracked `core/**/*.mjs` outside the model's covered roots, as the Node measurement did.
