# Phase 3 report: the land regenerates the effective rules file

Scope completed: Steps 1, 2, 3, 4, and 6 of
`plans/261201-1240-land-judges-only-what-it-writes/phase-03-land-regenerates-effective-rules.md`.
Step 5 (running the two supervisor host steps and a real rule-unit land) was intentionally not run.

## Step 1 — Compile host proof in a scratch linked worktree

In a scratch linked worktree of `HEAD` (`3e3cd4b4d3`) created under `/tmp/fgos-work/` with no
`.fgos/installation` and `FGOS_HOST_BIN` unset, `computeInstructionProjection` fails before
reaching the host:

Command:

```sh
node -e '
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";

const base = fs.mkdtempSync("/tmp/fgos-work/p03-step1-");
const repo = path.join(base, "repo");
const wt = path.join(base, "wt");
execFileSync("git", ["clone", "--quiet", "--no-local", ".", repo]);
execFileSync("git", ["-C", repo, "worktree", "add", "--quiet", "--detach", wt, "HEAD"]);
console.log("worktree:", wt, "has .fgos/installation:", fs.existsSync(path.join(wt, ".fgos/installation")));
const env = { ...process.env };
delete env.FGOS_HOST_BIN;
try {
  const { computeInstructionProjection } = await import(path.join(wt, "src/setup/instruction-projections.mjs"));
  const res = computeInstructionProjection(wt);
  console.log("UNEXPECTED SUCCESS:", res.effectiveSetRelativePath);
} catch (err) {
  console.log("ERROR:", err.code, err.message);
} finally {
  fs.rmSync(base, { recursive: true, force: true });
}
'
```

Output:

```txt
worktree: /tmp/fgos-work/p03-step1-ldHTYO/wt has .fgos/installation: false
ERROR: CONTEXT_ENGINE_HOST_UNAVAILABLE No fgos host binary found to compile the rule units (set FGOS_HOST_BIN or activate a release)
```

Also verified in a second scratch linked worktree with `FGOS_HOST_BIN` set to the active release
binary (`<releasePath>/bin/fgos`), running the exact shell one-liner used in `land-regenerate-rules.yaml`:

```sh
node --input-type=module -e 'import { computeInstructionProjection } from "./src/setup/instruction-projections.mjs"; const r = computeInstructionProjection("."); console.log("OK:", r.effectiveSetRelativePath, r.effectiveSet.digest);'
```

With `FGOS_HOST_BIN` set, `computeInstructionProjection` found the host and invoked
`fgos internal context-engine compile --protocol 1` (the currently installed release binary on this
machine predated `layers.yaml`'s `layerings` field, failing at model parse rather than host lookup).

## Step 2 — `FGOS_HOST_BIN` in the land runner

- `packages/supervision/rust/src/land.rs`:
  - Added `pub host_bin: Option<&'a Path>` to `LandPorts<'a>`.
  - Updated `Lander::run_logged` to export `FGOS_HOST_BIN` when `self.ports.host_bin` is `Some`
    and `$FGOS_HOST_BIN` is unset/empty, in the same prefix rule as `CARGO_TARGET_DIR`.
- `apps/fgos/src/wiring/supervision.rs`:
  - Supplied `host_bin: Some(&host_bin)` from `host_binary()` in `run_land`.
- `packages/supervision/rust/tests/land.rs`:
  - Added `a_land_command_exports_fgos_host_bin_unless_the_caller_names_one`.
- **Out-of-scope caller needing write (`needsWrites`):** `apps/fgos/src/wiring/session_write_publish.rs`
  also constructs `LandPorts` at lines 445 (`catch_up_within`) and 534 (`publish_within`), and is
  outside phase 3's write scope. Rather than adding a defaulted `CommandRunner` method (the
  anti-pattern retired in `p-guquezcx6b`), it is reported in `needsWrites` so the lead can widen
  the footprint and wire `host_bin` there too.

## Step 3 — Regenerated tracked `.fgos/` paths in `land`

- `fgos_write_scope::matches` unconditionally returns `Ok(false)` for any path starting with
  `.fgos/`. When `land.regenerate.files` contains `.fgos/instructions/effective/rules.json` (especially
  alongside globs like `.agents/skills/**`), `branch_attempt` conflict settling, `reusable`
  trunk-move checks, `walk_tree_matching`, and `walk_worktree_matching` would fail to match `.fgos/`
  paths.
- Added `Lander::regen_matches` and `Lander::glob_matches` in `packages/supervision/rust/src/land.rs`
  for `self.regen_files` matching only: non-`.fgos/` paths still delegate to
  `fgos_write_scope::matches`, and `.fgos/` paths match only entries in `self.regen_files` whose
  first segment is `.fgos` (never matched by general wildcards). Footprints continue to use
  `fgos_write_scope::matches` so units/branches still cannot edit `.fgos/` paths.
- Added `a_regenerated_tracked_fgos_file_reaches_the_landed_commit_and_a_branch_edit_still_refuses`
  in `packages/supervision/rust/tests/land.rs`, proving:
  - A branch modifying only `src.txt` lands with `.fgos/rules.json` regenerated in both the landed
    commit tree (`git show <sha>:.fgos/rules.json`) and the main checkout.
  - A branch that itself edits `.fgos/rules.json` is still refused `land-outside-footprint`.
  - A non-footprint branch conflicting with trunk on `.fgos/rules.json` settles via regeneration.

## Step 4 — `reports/land-regenerate-rules.yaml`

Wrote `plans/261201-1240-land-judges-only-what-it-writes/reports/land-regenerate-rules.yaml` in the
list-of-`{set, value}` format accepted by `fgos config patch` (`StrictConfig`), keeping the prior
`land.regenerate` values in a top comment for rollback.

Traced compile inputs (`apps/fgos/src/wiring/context_engine.rs`, `owners.rs`, `values.rs`, and
`packages/agent-context-engine/rust/src/store.rs`):
- `core/instructions/**` (also covered by `core/**`)
- `components/*/instructions/**` (added; not previously covered)
- `domains/*/instructions/**` (also covered by `domains/**`)
- `packages/component-authority/model/**`, `packages/agent-context-engine/pkm/**` (covered by `packages/**`)
- `core/agents/**`, `domains/*/agents/**`, `domains/*/workflows/**`, `domains/*/registry.yaml` (covered by `core/**` and `domains/**`)
- `fgos/agents/**` (added; workspace agent tier read by `tiers_of`)

Note: running `fgos config patch` inside a confined unit session refuses at the confinement gate
(`config-write-confined`, exit 65) before reading the file, so the supervisor host step applies it.

## Step 6 — Spec update

Updated `docs/platform/agent-context-engine/spec.md` (`Last reviewed: 2026-12-02` and §7) to state
that units edit only rule-unit sources (never `.fgos/instructions/effective/rules.json`), and
`fgos land` regenerates and commits `.fgos/instructions/effective/rules.json` through `land.regenerate`.

## Verification

- `cargo fmt -p fgos-supervision -p fgos`: passed (exit 0).
- `cargo test -p fgos-supervision --test land`: passed (109 passed, 0 failed, exit 0).
- `cargo check -p fgos`: fails only on `apps/fgos/src/wiring/session_write_publish.rs` lines 445
  and 534 (`missing field host_bin` in `LandPorts<'_>`), which is outside write scope and listed in
  `needsWrites`.
