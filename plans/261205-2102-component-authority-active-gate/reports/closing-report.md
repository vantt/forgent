# Closing report: component authority becomes an active architecture gate

Date: 2026-12-07. Branch: `component-authority-active-gate/integration` (pushed; to be landed whole from the main
machine, fg-server2). Nothing was landed or released from fg-server: its land and release doors are stuck, so the owner
asked for the whole plan on one branch and a single land at the end.

## Outcome

`fgos authority check` judges every layering rule in Rust in three places: `--plan` at plan review, `--diff {base}` as a
land gate (new edges refused, old edges reported), `--all --record` as a release check that records a score event. The
model directory is the configured `authority.modelDir`, read through one door. The duplicate Node layering guards and
readers are deleted. All eight phases are done; every phase report is in this directory.

## Acceptance criteria

| # | Evidence |
|---|---|
| 1 | Rust tests: `cargo test -p fgos-supervision --test land` (phase 2) and `cargo test -p fgos-component-authority` / `-p fgos --test authority_check` (phases 4, 6, fix). Real refusal on this tree (see "Probe" below): a new `infra -> kernel` edge is refused naming rule and edge, the old edges of the same file are reported only. Replay of the last 20 main commits (phase 7 report): 2 would have been refused, both for the real edge `packages/run-supervisor/rust/src/lib.rs -> packages/write-scope/src/lib.rs`. The land-door run of a probe branch is left to fg-server2 (below). |
| 2 | `git diff --stat --diff-filter=A origin/main...HEAD` adds no baseline or violation list; the check reads the model and the two trees only. |
| 3 | `check_rules.rs` and `authority_check.rs`: a new `exceptions` line without `reason` or backlog row fails; with both it passes and prints `land-report: exception …`, which phase 2 carries into `LandOutcome.gate_reports`. |
| 4 | 26 held lines (not 34: eight had already gone) carry true values; `git grep q-rvwbfgqkyh packages/component-authority/model` is empty; the Node layering guards, readers, coverage and measurement are deleted (phase 7 report maps each to its owning Rust test). |
| 5 | `test/scripts/plan-contract-check.test.mjs` (58 pass): an `at:` row with a value outside the model, a ring/stack-contradicting component and a rule-breaking `uses:` edge each fail; `plan-contract-check --all` output is unchanged on existing plans. |
| 6 | `check --all --record` appends `authority.score-measured` to the project store, reports every rising count and the top five components with their backlog rows, exits 0 whatever the counts; one `release.checks` entry runs it through the working-tree host (q-jgsdgjkkjz A). The real `fgos release check` run is left to fg-server2. |
| 7 | `authority.modelDir` in `core/config-standard`/`core/config-schema`, read by `apps/fgos/src/wiring/authority_model_dir.rs` for every reader; `MODEL_DIR` survives only as a test fixture constant inside `#[cfg(test)]` of `render.rs`. A fixture project other than fgOS is active and `check --diff` refuses there. |
| 8 | Spec §4 item 4, step B (built) and §7 history updated; aliases "architecture gate" and "layering check" added; `authority locate "check and rate the foundation architecture"` returns `component-authority` first. |
| 9 | See "Full gate" below. |

## Probe (a real refusal, run on fg-server)

In a linked worktree of the integration tip, `src/event-store/native.mjs` gained `import "./seal-coalescing.mjs";` and
was committed; `fgos authority check --diff <tip>` printed:

```
[hexagon/order-downward] src/event-store/native.mjs (infra) -> src/event-store/config.mjs (kernel) (old, report only)
[hexagon/order-downward] src/event-store/native.mjs (infra) -> src/event-store/consumers.mjs (kernel) (old, report only)
[hexagon/order-downward] src/event-store/native.mjs (infra) -> src/event-store/seal-coalescing.mjs (kernel) (new)
[hexagon/port-wiring] src/event-store/native.mjs (infra) -> src/event-store/config.mjs (kernel) (old, report only)
[hexagon/port-wiring] src/event-store/native.mjs (infra) -> src/event-store/consumers.mjs (kernel) (old, report only)
[hexagon/port-wiring] src/event-store/native.mjs (infra) -> src/event-store/seal-coalescing.mjs (kernel) (new)
authority check diff: refused; 594 violation(s) (2 new, 4 old), 0 problem(s), 2136 covered file(s)
```

Exit 1. The probe branch and worktree were removed afterwards.

The probe found one defect, fixed on the branch (`reports/fix-stripped-worktree-model-dir.md`): in a linked worktree
made by `fgos worktree create` (which strips `.fgos`), the model directory fell back to the default and the check
printed `inactive` and passed. The land door's own candidate checkout keeps its `.fgos`, so the land gate was not
affected; worker worktrees were.

## Full gate (fg-server, integration tip before the last fix commit)

The release door was not used. The two commands of `release.checks` were run directly in the integration worktree,
and the same `npm test` was run on a worktree of main at the merged commit `88f734c2f9` to separate old failures.

- `cargo test --workspace --no-fail-fast`: 475 test binaries pass; one test fails,
  `session_rotation_hook::…a_session_opened_by_hand…` ("the project has no name"). It reads the checkout's `.fgos`,
  which a linked worktree lacks; it passes in the main checkout and its file is identical to main.
- `npm test`: main 6708 tests, 6 fail; branch 6696 tests, 9 fail. Seven fail only on the branch:
  - `CLI run against the real repo root…` (decision citation drift): the spec cited a discussion-local decision id.
    Fixed in 1973affb4c.
  - `node files only shrink…`: `git ls-files -z` of the whole repository passed the 1 MiB spawn buffer
    (1 049 652 bytes on the branch). The guard now lists only `src` and `scripts`. Fixed in 1973affb4c.
  - Two `test-select` cases: `.git/config.lock` could not be written (disk quota on `/tmp`, environment).
  - Three `terminal-control/client-route` cases: the socket path under `TMPDIR=/tmp/r-integration` passed `SUN_LEN`
    (the baseline ran with the shorter `/tmp/r-baseline`); environment.
  Both fixed tests pass after the fix. Four tests fail only on main (git status reporting), and two fail on both.
- An earlier `npm test` run showed 275 failures; they came from `/tmp` (16 GB tmpfs) reaching its quota, not from code.

Machine notes for whoever reruns this: `npm test` needs `TMPDIR` on `/tmp` (a `TMPDIR` under `$HOME` is refused
because `~/.fgos` sits above it), and its fixtures need several GB of free `/tmp`.

## For fg-server2

1. Land the branch: `fgos land --branch component-authority-active-gate/integration --message "land component-authority-active-gate"`.
   The land runs main's current gates; the new authority gate takes effect for the lands after it.
2. Host steps of the plan still to run there:
   - `fgos release check --worktree <checkout of the landed tip>` (the release entry records the first measure event:
     "first measure").
   - A real land refusal: make a probe branch adding `import "./seal-coalescing.mjs";` at the top of
     `src/event-store/native.mjs`, run `fgos land --branch <probe> --message "probe: one hexagon-violating edge"`,
     expect `land-gate-failed` naming `hexagon/order-downward` and the edge; then remove the probe branch and worktree.
3. Ask the secretary to close backlog rows `p-dcht2cwhlm`, `p-kconyfduxm`, `p-glsrogszi7`, `p-yd2a2j6ruy` once landed,
   and set this plan's status to `done`.

## Remainder (separate items, not done here)

- The real edge `packages/run-supervisor/rust/src/lib.rs -> packages/write-scope/src/lib.rs` breaks hexagon
  order-downward and port-wiring (already on main; reported, not refused).
- Two `exceptions` lines change nothing: `src/state/decision-question.mjs`, `src/runner/work-dispatch.mjs`.
- `session_rotation_hook` test reads the checkout's real `.fgos` and fails in any linked worktree.
- `fgos worktree create --detach --base <commit id>` refuses a bare object id (`worktree-base-not-direct`).
- `fgos doctor` is OOM-killed at about 16 GB (backlog `p-724nd5ouro`, filed on main).
- The scratch clone `/tmp/claude-1000/-home-vantt-projects-forgent/d31a8b39-28b4-45c3-81fc-fc4f42f1fe35/scratchpad/m`
  (with `m.wt`, `m.wt-fgos-aside`) is left on fg-server; the delete guard refuses removing it from an agent.
