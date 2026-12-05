---
contract: plan-v1
title: "Agent shell tool calls run under one pinned bash; tracked scripts name and keep to their shell"
description: "From the settled discussion ds-4pvvm7mrig (D1-D4): a trap report across zsh, bash, sh/dash, fish, PowerShell and Git Bash; fgOS pins each agent CLI's shell tool to the absolute bash path through the project settings it already writes, with a doctor row and a trap-check fallback for a CLI that cannot pin; one always-loaded rule; a shebang check in npm test and shellcheck in CI."
status: running
priority: P2
blockedBy: []
base: 724448a2c7e3a0c84ed93b10a87305be08489132
footprint:
  - plans/261204-1306-agent-shell-pinned-bash/**
  - packages/distribution/rust/src/agent_hooks.rs
  - packages/distribution/rust/tests/**
  - packages/distribution/contracts/agent-hooks.v1.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - apps/fgos/src/wiring/doctor/packaging.rs
  - apps/fgos/src/wiring/doctor/mod.rs
  - src/git/main-checkout-delete-guard.mjs
  - test/git/main-checkout-delete-guard.test.mjs
  - packages/distribution/contracts/delete-guard-prefilter.v1.json
  - core/instructions/agent-shell-commands.md
  - test/repo/tracked-shell-scripts.test.mjs
  - .github/workflows/ci.yml
  - install.sh
  - scripts/**/*.sh
  - packages/**/tests/fixtures/**/*.sh
  - test/**/fixtures/**/*.sh
  - dogfood-fixture/scripts/*.sh
  - plugins/fgOS/skills/terminal/*.sh
  - plugins/fgOS/skills/terminal-close/*.sh
  - packages/distribution/rust/src/launcher.sh
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/**
  - scripts/lib/git-one-door-declarations.v1.json
  - packages/component-authority/model/doors/packaging-doctor-judgments.yaml
  - scripts/main-checkout-delete-guard-hook.mjs
  - .fgos/runtime/tmp/agent-shell-live-proof/**
  - test/setup/registrations.test.mjs
  - test/rust-host/closing-block.test.mjs
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
source:
  - plans/discussions/ds-4pvvm7mrig-agent-shell-traps/DISCUSSION.md
  - p-4pvvm7mrig
created: 2026-12-04
lead: head:lead-forgent-261204-1306-agent-f734a
host: fg-server2-jdp2bv
---

# Agent shell tool calls run under one pinned bash

Mode: standard. The discussion settled the shape (D1-D4); this plan only fixes the order, the owners and the proofs.

## Outcome

In every project where fgOS wires an agent CLI, the CLI's shell tool runs one known bash (absolute path, resolved
when fgOS writes the settings), so a bash-idiom snippet means what the agent intended, whatever the person's login
shell is. A doctor row says which bash each CLI is pinned to and fails loudly when the pin or bash is missing. One
always-loaded rule tells agents what that bash is and how to write for it (3.2 floor). A CLI that cannot pin its
shell through a project file gets a narrow trap check in the existing PreToolUse shell door instead. Tracked shell
scripts name their shell by shebang, and CI lints each with the dialect it names.

## Acceptance criteria

1. [core] A trap report `reports/agent-shell-traps.md` covers zsh, bash 3.2 and 5, sh/dash, fish, PowerShell and Git
   Bash; each trap row has a repro command, its output on this host (or the cited source where the shell is not
   installed) and repo evidence. It also holds the per-CLI shell-pin facts table (Claude Code, codex, agy, omp, pi).
   Phase 1.
2. [core] Claude Code is pinned: the settings fgOS writes for a project carry `CLAUDE_CODE_SHELL=<absolute bash>`; the
   agent-hooks golden vectors include it (`cargo test -p fgos-distribution`); a live Claude Code shell tool call in a
   scratch project, started with `SHELL=/usr/bin/zsh`, runs `IDS="a b c"; n=0; for i in $IDS; do n=$((n+1)); done;
   echo $n` and prints `3` (transcript in `reports/live-proof.md`). Phases 3, 6.
3. [core] `fgos doctor --json` has a row `agent-shell-pinned` that reports, per wired CLI, the pinned path and
   `bash --version` first line; it fails (not warns) when a pin is absent, its path is missing or not executable, or no
   bash is on PATH; it never falls back silently. Owning proof: the doctor packaging test in
   `packages/distribution/rust/tests/`. Phase 3.
4. [core] `core/instructions/agent-shell-commands.md` is a live rule unit and appears in the regenerated
   `.fgos/instructions/effective/rules.json` and the AGENTS.md rules block: bash 3.2 floor, lists as arrays or one per
   line, quoted expansions, quoted globs not meant to expand, and the fallback note. Phase 4.
5. [core] `npm test` runs `test/repo/tracked-shell-scripts.test.mjs` (or the existing owner of repo-file rules, if
   phase 2 finds one): every tracked `.sh` outside `docs/` and `plans/` has a shebang naming `sh` or `bash`, and none
   names zsh or fish. `.github/workflows/ci.yml` runs `shellcheck` on the same list with the dialect each shebang
   names. Both pass on main after the live scripts they flag are fixed; a planted `#!/bin/sh` file using `[[` fails
   both (recorded in the phase report). Phase 2.
6. [core] codex, agy and omp run their shell tool under the same bash, each through the project settings fgOS writes
   for it (phase 3); where phase 1 finds a CLI with no project-level shell setting, the trap check in
   `main-checkout-delete-guard` covers that CLI only (phase 5), proven on the word-split case for that CLI. Each CLI's
   live word-split proof is in `reports/live-proof.md`. Phases 3, 5, 6.
7. [debt-ok] The same pin, or the fallback, for pi.
8. [debt-ok] A rule for Windows CLIs that run only PowerShell, under p-ffz65fjo6u.

## Non-goals

- Windows runtime work (p-ffz65fjo6u); only criterion 8 touches it, as debt.
- Policing every trap at run time; the fallback trap check exists only for a CLI that cannot pin (D1).
- Changing a person's login or interactive shell, global agent config, or any file outside the project (D1 scope, the
  agent-hook table's "project only" rule).
- Linting `docs/` and `plans/` scripts (frozen proof records, D3) and `.ps1` files (P7).
- A skip switch: shellcheck lives in CI only, and `npm test` needs no new tool (D3, L5 q5).

## Authority map

`fgos authority locate` returned `agent-hook-table` for the pin, `packaging-doctor-judgments` for the doctor row,
`delete-guard-keyword-list` for the fallback, `agent-context-engine/rule-unit.v1` for the rule, and nothing above
noise for the script check and the CI step; those two are repository rules of the packaging layer, which owns
`install.sh`, the CI scripts and the release check.

| New thing | Model row | Note |
|---|---|---|
| Shell pin written with each CLI's hook rows (`CLAUDE_CODE_SHELL` and the per-CLI setting) | agent-hook-table | survivor: `packages/distribution/rust/src/agent_hooks.rs` install path; no second writer, fill-only rule kept |
| Doctor row `agent-shell-pinned` | packaging-doctor-judgments | one more row in `doctor-registry.v1.json`, judged in `apps/fgos/src/wiring/doctor/packaging.rs` through the hook table's own reader; its fix is the existing hook-row install |
| Trap check for a CLI that cannot pin | delete-guard-keyword-list | survivor: the tokenizer in `src/git/main-checkout-delete-guard.mjs`; grows only by a per-CLI trap table, no second parser |
| Rule unit `agent-shell-commands` | agent-context-engine/rule-unit.v1 | a unit in `core/instructions/`, built by `npm run build:skills` at land |
| Tracked-script shebang check and CI shellcheck step | packaging-distribution | a repository test and one CI step; no component, door or contract |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Trap report and per-CLI shell-pin facts](phase-01-trap-report-and-pin-facts.md) | - | plans/261204-1306-agent-shell-pinned-bash/reports/agent-shell-traps.md | 1 | done |
| 2 | [Tracked scripts name their shell: shebang test and CI shellcheck](phase-02-tracked-script-check.md) | - | test/repo/tracked-shell-scripts.test.mjs, .github/workflows/ci.yml, install.sh, scripts/**/*.sh, packages/process/rust/tests/fixtures/**, packages/run-supervisor/rust/tests/fixtures/**, packages/terminal-control/rust/tests/fixtures/**, test/fixtures/git-one-door/**, test/rust-host/fixtures/**, dogfood-fixture/scripts/**, plugins/fgOS/skills/terminal/*.sh, plugins/fgOS/skills/terminal-close/*.sh, packages/distribution/rust/src/launcher.sh, plans/261204-1306-agent-shell-pinned-bash/reports/phase-02-script-check.md | 1 | done |
| 3 | [Pin each agent CLI's shell tool to bash, with the doctor row](phase-03-pin-agent-shell.md) | 1 | packages/distribution/rust/src/agent_hooks.rs, packages/distribution/rust/tests/**, packages/distribution/contracts/agent-hooks.v1.json, packages/distribution/contracts/doctor-registry.v1.json, apps/fgos/src/wiring/doctor/packaging.rs, apps/fgos/src/wiring/doctor/mod.rs, plans/261204-1306-agent-shell-pinned-bash/reports/phase-03-pin.md, `scripts/lib/git-one-door-declarations.v1.json`, `packages/component-authority/model/doors/packaging-doctor-judgments.yaml` | 2 | done |
| 4 | [Always-loaded agent shell rule](phase-04-agent-shell-rule.md) | 1 | core/instructions/agent-shell-commands.md, plans/261204-1306-agent-shell-pinned-bash/reports/phase-04-rule.md | 2 | done |
| 5 | [Trap-check fallback for a CLI that cannot pin](phase-05-trap-check-fallback.md) | 1, 3 | src/git/main-checkout-delete-guard.mjs, test/git/main-checkout-delete-guard.test.mjs, packages/distribution/contracts/delete-guard-prefilter.v1.json, plans/261204-1306-agent-shell-pinned-bash/reports/phase-05-fallback.md, `scripts/main-checkout-delete-guard-hook.mjs`, `packages/distribution/rust/src/agent_hooks.rs`, `packages/distribution/rust/tests/**`, `packages/distribution/contracts/agent-hooks.v1.json` | 3 | done |
| 6 | [Integrate, prove live per CLI, record, gate](phase-06-integrate-and-prove.md) | 2, 3, 4, 5 | plans/261204-1306-agent-shell-pinned-bash/reports/live-proof.md, plans/261204-1306-agent-shell-pinned-bash/reports/closing.md, docs/platform/packaging-distribution/spec.md, changelog.d/**, `.fgos/runtime/tmp/agent-shell-live-proof/**`, `test/setup/registrations.test.mjs`, `test/rust-host/closing-block.test.mjs`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md` | 4 | parked |

Phases 1 and 2 share no file and start at once. Phases 3 and 4 both read phase 1's report (the pin facts and the trap
rows they are written from) and share no file. Phase 5 follows phase 3 because the hook row of a CLI that falls back
may need its matcher or prefilter changed, and phase 3 owns `agent_hooks.rs`; when phase 1 finds every core CLI
(codex, agy, omp) pinnable through a project file, the lead marks phase 5 `withdrawn` with that finding as the
reason. Phase 6 is the integration phase. Capabilities: phase 1 `docs:write`, phases 2-5 `code:implement`, phase 6
`code:test`.

Checked: `node scripts/plan-contract-check.mjs --plan plans/261204-1306-agent-shell-pinned-bash` and
`fgos resource-check --plan plans/261204-1306-agent-shell-pinned-bash`.

Prior art reused: the agent-hook table's fill-only install, its golden vectors and its per-CLI hook files
(`agent_hooks.rs` `hook_file`, `install_hook`); the hook-wired doctor rows and their `agent_hook_row` judge in
`packaging.rs`; the delete guard's tokenizer and prefilter contract; the rule-unit build of `npm run build:skills`.
`git log -S CLAUDE_CODE_SHELL` finds no earlier pin, so nothing was removed before. Missing and added: the pin key per
CLI, one doctor row, one rule unit, one repo test, one CI step.

Decisions taken here inside the settled frame (reported, not asked):

- **The pin goes into the CLI's machine-local project file where one exists** (for Claude Code,
  `.claude/settings.local.json` `env`), because D4 makes the value a machine-specific absolute path and a project may
  track its shared settings file (this repository tracks `.claude/settings.json`). Where a CLI has only one project
  file, the pin goes there and the doctor row fails on a machine where the recorded path does not exist; the hook-row
  fix rewrites it.
- **A value already set by someone else is kept** when it names an executable bash, and the doctor row reports it as
  the pin; a value naming anything else fails the row. fgOS replaces only an absent value or one it wrote earlier
  (fill-only rule of the hook table).
- **A CLI whose only shell setting is global (outside the project) counts as "cannot pin"** and gets the fallback
  (non-goal: no global config change).
- **Sourced shell libraries** (`scripts/fgos-shell-integration.sh`, `plugins/fgOS/skills/terminal/terminal-port.sh`
  today carry no shebang) get a `#!/usr/bin/env bash` first line; a shebang on a sourced file is inert and lets
  shellcheck pick the dialect. Generated copies under `plugins/fgOS/skills/` are edited at their source and rebuilt.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule. Phase 6's live proofs run in scratch project directories under `.fgos/runtime/tmp/`; the phase removes
them and any agent process it started before it reports.

### Beyond the rule

None. The pin goes only into project files the hook table already writes or their machine-local twin; no grant, no
global config, no locked law, nothing irreversible (discussion round 4 scan).

### Split

Split by owner and file boundary into parallel phases (research and the script check at once, then the pin and the
rule, then the fallback) with one integration phase; no staged releases, because every change is additive to
project-written settings and reverts with one revert of the landed commits.

## Owner questions

None.

## Risks and rollback

- **A CLI ignores or mis-reads its shell setting** (version drift). Proof: phase 6's live word-split run per CLI; a
  CLI that fails it moves to the fallback within this plan (criterion 6) rather than shipping an untested pin.
- **The run supervisor's trust store hashes hook bytes**; a changed settings file could fail a trust check. Phase 3
  runs the trust-store tests named in `agent_hooks.rs`'s header and keeps the hook rows byte-identical (the pin is a
  separate key).
- **A project whose machine has no bash** (Alpine, busybox): the doctor row fails loudly by design (D4); nothing
  falls back silently.
- **shellcheck flags more scripts than expected**: phase 2 fixes each in scope; a finding it cannot fix without
  changing behaviour is disabled inline with a one-line reason, never by excluding the file.
- Rollback: revert the plan's landed commits; the next hook-row install removes nothing it did not write, so a
  reverted release leaves at most an inert `CLAUDE_CODE_SHELL` key, which the person may delete.
