# Cage diagnosis (phase 1, adapted: local reproduction, no live head)

Date: 2026-12-07 (Asia/Saigon). Read-only: no code, spec or plan file changed; this report is the only file written.
Release host used for `fgos`-dependent tests: `FGOS_HOST_BIN` = the active release binary of the main checkout
(`~/.local/state/fgos/releases/sha256:1f3d909d.../bin/fgos`).

## How each row was obtained (read this first)

| Label | Meaning |
|---|---|
| READ | Taken from code, contract or spec by reading. No process run. |
| REPRO | Run in a real `bwrap` (0.11.1) whose argv I assembled by hand to the shape `driver/bwrap.rs::build` produces for a supervisor/secretary head. NOT output of the production driver, NOT a live head. |
| LIVE | A measurement inside a confined head on an activated release. **None was possible here; there are no LIVE rows.** |

The REPRO argv (supervisor/secretary shape: peers + mailbox + `plans` writable; the order follows `build()`):

```
bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /tmp --setenv FGOS_CONFINED 1 \
  --bind <root>/plans <root>/plans                                 # workspace-paths grant (head-permissions "writes": ["plans", ...])
  --bind <root>/.fgos/runtime/mailbox <same>                       # mailbox-record grant (lock file bind omitted, see Gaps)
  --bind <private-home> <private-home>                             # private-home grant (scratch dir stands in)
  --tmpfs ~/.fgos/private --tmpfs /run/user/1000                   # machine-private masks (resolver step 6)
  --ro-bind ~/.cargo ~/.cargo --ro-bind ~/.rustup ~/.rustup \
  --ro-bind ~/.cache/ort.pyke.io ~/.cache/ort.pyke.io              # toolchain-cache (spec 9.4)
  --remount-ro ~/.fgos/private --remount-ro /run/user/1000
  [--unshare-pid --as-pid-1]                                       # present unless a peers head (PEERS=1 drops it)
  -- env -i PATH HOME TMPDIR=/tmp CLAUDE_CONFIG_DIR=<private-home> CARGO_HOME RUSTUP_HOME \
        CARGO_NET_OFFLINE=true GIT_TERMINAL_PROMPT=0 ORT_LIB_PATH=<dfbin/...> FGOS_CONFINED=1 FGOS_HOST_BIN <cmd>
```

Script kept at `/tmp/claude-1000/s/326047085131/scratchpad/ph/cage-final.sh` (scratch; may be cleared by a reboot).
Root of the project in the REPRO was this worktree (a stand-in for the main checkout where real heads run). The
worktree carried another session's uncommitted edits (staged deletions of the Node twins, modified door yaml,
rust wiring), so content-level test failures that are identical with and without the cage are not cage causes.

## Before table (declared verify commands, in the cage)

`land.gates` (from `.fgos/config.yaml`, `fgos config get` does not exist in this release, `config show` was used):
`plan-contract-check`, `check-decision-citation-drift`, `node scripts/run-tests.mjs test/architecture.test.mjs ...`,
`cargo fmt --all --check`, `export-command-selectors --check`. L5 names `npm test` and `cargo test --workspace`.

| # | Command (REPRO, cage argv above) | First failure | Open (no cage) comparison | Cause | Mark |
|---|---|---|---|---|---|
| 1 | `node --version`, `npm --version`, `cargo --version`, `rustc --version` | none, all run | n/a | binaries resolve through `--ro-bind / /`; no masked binary | n/a |
| 2 | `node --test test/architecture.test.mjs` | 2 of 102 fail: `host-unavailable` (before `FGOS_HOST_BIN` set), then `git-addon-not-shipped` and a stale door-row count | identical failures without the cage | not the cage: worktree is not an activated project (no addon) plus the other session's in-flight edits | not a cage cause |
| 3 | `npm test -- test/scripts/check-decision-citation-drift.test.mjs` | `error: Read-only file system (os error 30) at path ".../target7JA4Gb"`; then `run-tests: warning: failed to ensure host binary: Command failed: cargo build --locked -p fgos-node-addon`; then `no test was run: the per-file time limit could not start: the process door is unavailable` | would build normally | `run-tests.mjs` builds the node addon with cargo; cargo's build directory is read-only (cause A below) | role's own space |
| 4 | `cargo test -p fgos-execution-engine --test confinement_policy --locked` | `error: failed to open: /home/vantt/projects/forgent/.fgos/runtime/land/cargo-target/debug/.cargo-build-lock` / `Read-only file system (os error 30)` | builds into that dir | cause A below | role's own space |
| 5 | `cargo test --workspace --locked --no-run` with a private build dir inside `/tmp`/the private home | `Disk quota exceeded (os error 122)` (rustc-LLVM IO failure, ~2.4 GB written) | n/a | artefact of the sandboxed scratch volume (a quota on my session tmp), not of the cage; but see "size" note | sizing note for phase 3 |
| 6 | `cargo fmt --all --check` | exit 1, 14 `Diff in` hunks in `apps/fgos/src/wiring/execution_routes.rs` etc. | identical 14 hunks without the cage | another session's unformatted edits | not a cage cause |

### After giving the cage one writable build directory (REPRO of the phase 3 fix, not a code change)

Same argv plus `--bind <dir> <dir>` and `CARGO_TARGET_DIR=<dir>` in the env (env beats `.cargo/config.toml`):

| Command | Result |
|---|---|
| `cargo test -p fgos-execution-engine --test confinement_policy --locked` | 23 passed (cold, 18 s, with the toolchain cache read-only) |
| `cargo test -p fgos-execution-engine --test confinement_driver --test confinement_request --locked` | 33 and 11 passed |
| `cargo test --workspace --locked --no-run` | exit 0, every test binary linked (cold build took roughly ten minutes and left 46 GB; I deleted the dir afterwards) |
| `npm test -- test/scripts/check-decision-citation-drift.test.mjs` | 26 passed, exit 0 (cargo built the addon into that dir; `TMPDIR=/tmp` tmpfs and read-only `~/.npm` caused no failure) |
| `node scripts/run-tests.mjs test/architecture.test.mjs` | 102 passed, 0 failed (the addon exists once built) |

Not run to completion: the full `cargo test --workspace` run phase and the full `npm test` suite (hours; not smoke).

## Causes

**A. No writable cargo build directory. Mark: role's own space (phase 3 fixes).** Evidence: rows 3 and 4 above.
`.cargo/config.toml` (tracked) sets `[build] target-dir = "/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target"`,
the land door's shared build directory under the main `.fgos`. The cage mounts the project read-only and never opens
`.fgos`, so every cargo write fails EROFS. Row 3 shows the same failure through `npm test` because `run-tests.mjs`
runs `cargo build --locked -p fgos-node-addon`. The existing toolchain-cache resource (spec 9.4) covers reading
`~/.cargo` and `~/.rustup`, not writing a build tree. Nothing here needs `.fgos` writable: an `CARGO_TARGET_DIR`
elsewhere overrides the config (proved above).

**B. Size and location constraint on that directory (shapes the fix of A). Mark: role's own space.**
A full workspace debug build is large (46 GB on disk here; over 2.4 GB it already hit a quota). The cage's `/tmp` is a
`--tmpfs` (RAM), so a build dir there is the wrong place; the private home is deleted when the head settles, so it
is cold on every rotation. The directory therefore wants to be real disk, outside `.fgos`, outside every machine-private
root and confinement root (those are masked), writable by the head only, and stable across rotations of the same
persona so it stays warm.

**C. No masked binary, no read-only TMPDIR, no lock under `.fgos` in the declared verify path.** Checked: `node`,
`npm`, `cargo`, `rustc` all run (row 1); `TMPDIR=/tmp` is a writable tmpfs; `touch plans/x` works, `touch foo` and
`touch .fgos/z` give `Read-only file system` as designed; `~/.npm` is read-only but `npm test`/`npm run` wrote nothing
there (it would matter only for `npm install`, `npm ci`, `npx` fetches, none of which is a declared gate).
Not reproduced, so unproven: the `npm cache` hypothesis in the phase file.

**D. Not cage causes (worktree artefacts), do not carry to phase 3:** `host-unavailable` (no `FGOS_HOST_BIN` in the
bare env), `git-addon-not-shipped` (the worktree has no activation; a real head runs on the activated release),
the architecture door-row count and `cargo fmt` hunks (other session's edits).

Nothing found needs `.fgos` writable, so there is no "needs `.fgos`" mark in this table and no window job for
plan 261124-0004's permission table from the verify commands.

## friction record, mailbox send, questions answer (READ only, no process run)

Backlog `p-ndortdckid`, `p-ia2v33b54u`, `p-btxvtb34u3` are `done` on main. Reading says the cage already covers them:

- `friction record`: `head-permissions.v1.json` row `allow` (inherited by every head), default policy `forward`:
  `confined_head_call` in `apps/fgos/src/routing.rs` sends it over the request socket, so the host writes outside the
  cage. Not a cage-binding matter.
- `mailbox send`: rows `allow` for shaper, supervisor, secretary (default `forward`, recipient restricted for lead
  and planner via `args --to`). Same route: executed by the run supervisor outside the sandbox. The in-cage
  `mailbox-record` bind (lock file plus `.fgos/runtime/mailbox`) is therefore not what makes send work; spec 13.5
  already says it stays only until this plan moves the bind. Observation for phase 3 under RUL104: it looks removable.
- `questions answer`: secretary row `allow`, policy `node` (served over the socket); supervisor row inherits `deny`.
  Same door.
- Gap: none of this was exercised live (spec 13.5 "proof pending live audit"; `p-44ykzsqy3b` is the open row for the
  live mail suite).

## Pid namespace (feeds phase 4; REPRO)

Same argv with and without `--unshare-pid --as-pid-1`: with it the head sees 4 processes and `kill -0 <systemd pid>`
fails; without it (the peers shape) it sees 655 processes and `kill -0` succeeds. This reproduces the accepted escape of
spec 9.1 on this machine. It says nothing about whether ListAgents/SendMessage survive a pid namespace; that is
phase 4's spike (existing report `reports/cage-pid-namespace-spike.md`), and it needs a live head.

## Phase 3: exactly which bindings to add

1. One writable build-directory binding for cargo, per head persona, on real disk, outside `.fgos`, outside machine-private
   and confinement roots, with env `CARGO_TARGET_DIR=<that dir>` supplied by the same resource (env of a resource
   already reaches the launch, see `toolchain_cache_resources`). Must be stable across rotations (warm), exclusive to
   the persona, and never an alias of the owner's `~/.cache/forgent-cargo-target` or of the land door's
   `.fgos/runtime/land/cargo-target`. Proof per the plan's risk rule: a test that it is writable and not under `.fgos`,
   `.git` or the release.
2. Nothing else is needed for the declared gates: no npm cache, no TMPDIR change, no `.fgos` path.
3. Open design question for the implementer (not decided here): who owns eviction of that directory, given 46 GB for a cold
   workspace debug build.

## Live rows the owner must still run on fg-server2

Run in a confined supervisor head and a confined secretary head on the active release (each in its own head):

1. `node test/live/head-grant-probe.live.mjs` (run as is; add `--dry-run` first). Record its JSON table.
2. Smoke, then one real run, in each head: `node --version && npm --version && cargo --version`, then
   `cargo test -p fgos-execution-engine --test confinement_policy --locked` and
   `npm test -- test/scripts/check-decision-citation-drift.test.mjs`. Expected before the fix: the errors of rows 3 and 4.
3. `fgos friction record` (with the flags its `--help` names) then `fgos friction list`; `fgos mailbox send --to head:supervisor-<name> "cage probe"`
   from Miu; `fgos questions answer <unknown-id>` from Miu (expect `question-unknown`).
4. The pid-namespace spike of phase 4 (needs a throwaway head): `ls /proc | grep -c '^[0-9]'` inside a peers head, and ListAgents/SendMessage after the change.
5. Print the real argv the driver produced for one head to replace this report's hand-built shape: read `bwrapPrefix` of the head's attempt record under `.fgos/runtime` or run `fgos session read <head>` and compare against the REPRO argv.

## Status

Cause A is the only real, reproduced cage failure of the declared verify commands. Everything else failing here is a
worktree artefact. The report has no LIVE measurement.
