---
contract: plan-v1
title: "Tier 9 closes: agent hooks, timers, fetch, init, doctor and the shell integration point at the activated release; the host keeps one door for confined calls and for moving main; the decision-citation helpers leave the scripts directory; the T9 model rows and specs say what the code is"
description: "Step 10, tier 9 (T9-surface), of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of packaging-distribution, host-surface, fgos-gateway and learning-docs-registry that no other plan owns and that tests can prove offline, re-checked on main 2026-12-04 at cacfe5778c by three read-only scouts. Phases 1-9 share no file with running tier 7 or ready tier 8; phase 10 holds on tier-8 phase 7, phase 12 on tier-7 phase 3 and tier-8 phase 9."
status: done
priority: P1
blockedBy: []
base: ba775933f9b9e800b77b6bbd6454655c8dce58ae
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-9.md
  - p-ato5756utm
  - p-c7e90b52
  - p-qqcf5lqqtn
  - p-eya6aj5vkk
  - p-g3erqtmmib
  - p-i3ljk3empb
  - p-riuh7xxdga
  - p-ls4tuvflrd
  - p-hrvbtwxhpi
  - p-abazvjazgt
  - p-33ldeduuhm
  - p-l23sjiury4
  - p-7e41b0d3
  - p-fllz2aajji
  - p-qyngb673pm
  - p-eyzxyvsbhx
  - p-ces4w7vbsi
  - p-blcw4nn6pl
created: 2026-12-04
footprint:
  - plans/261204-0915-tier-9-surface/**
  - packages/distribution/rust/src/agent_hooks.rs
  - packages/component-authority/model/doors/agent-hook-table.yaml
  - packages/distribution/rust/src/timer.rs
  - packages/component-authority/model/doors/managed-timer.yaml
  - packages/distribution/rust/src/fetch.rs
  - packages/distribution/rust/tests/fetch_download.rs
  - packages/distribution/rust/src/fgctl_refresh.rs
  - packages/distribution/rust/src/git_gate.rs
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/src/lib.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/routing.rs
  - apps/fgctl/src/main.rs
  - install.sh
  - scripts/install.ps1
  - test/install/install-sh.test.mjs
  - test/install/install-ps1.test.mjs
  - test/rust-host/fgctl-upgrade.test.mjs
  - packages/distribution/rust/src/init.rs
  - packages/component-authority/model/doors/fsync-a-file-or-directory-from-rust.yaml
  - scripts/fgos-shell-integration.sh
  - test/scripts/fgos-shell-integration.test.mjs
  - packages/distribution/rust/src/rc_lines.rs
  - packages/distribution/rust/src/doctor.rs
  - apps/fgos/src/wiring/doctor/git.rs
  - apps/fgos/src/wiring/doctor/packaging.rs
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/component-authority/model/doors/shell-rc-fgos-lines.yaml
  - packages/component-authority/model/doors/packaging-doctor-judgments.yaml
  - packages/distribution/rust/src/skill_stamp.rs
  - apps/fgos/src/wiring/uninstall.rs
  - packages/component-authority/model/doors/read-a-yaml-frontmatter-block.yaml
  - src/cli/command-registry.mjs
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/src/wiring/dispatch_subs/probes.rs
  - apps/fgos/src/wiring/dispatch_subs/tests.rs
  - .github/workflows/ci.yml
  - .github/cargo-deny.toml
  - apps/fgos-gateway/Cargo.toml
  - apps/fgos-gateway/Cargo.lock
  - scripts/check-decision-citation-drift.mjs
  - src/state/retrospective-doors.mjs
  - bin/fgos.mjs
  - test/scripts/check-decision-citation-drift.test.mjs
  - test/state/decision-relation.test.mjs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/main.rs
  - apps/fgos/tests/questions_head.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/skills/fgos-supervisor/SKILL.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/README.md
  - docs/platform/ui-spec/spec.md
  - docs/platform/herdr-web-dashboard/spec.md
  - docs/platform/supervision/spec.md
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - test/architecture.test.mjs
  - changelog.d/**
  - plans/backlog/p-ato5756utm-*.md
  - plans/backlog/p-c7e90b52-*.md
  - plans/backlog/p-qqcf5lqqtn-*.md
  - plans/backlog/p-eya6aj5vkk-*.md
  - plans/backlog/p-g3erqtmmib-*.md
  - plans/backlog/p-i3ljk3empb-*.md
  - plans/backlog/p-riuh7xxdga-*.md
  - plans/backlog/p-ls4tuvflrd-*.md
  - plans/backlog/p-hrvbtwxhpi-*.md
  - plans/backlog/p-abazvjazgt-*.md
  - plans/backlog/p-33ldeduuhm-*.md
  - plans/backlog/p-l23sjiury4-*.md
  - plans/backlog/p-d3vxsgz6to-*.md
  - plans/backlog/p-7e41b0d3-*.md
  - plans/backlog/p-fllz2aajji-*.md
  - plans/backlog/p-qyngb673pm-*.md
  - plans/backlog/p-eyzxyvsbhx-*.md
  - plans/backlog/p-ces4w7vbsi-*.md
  - plans/backlog/p-blcw4nn6pl-*.md
  - plans/backlog/p-k4tf5aerpc-*.md
  - plans/backlog/p-x2ta6ba5aj-*.md
  - plans/backlog/p-cgf7ssy6ua-*.md
  - plans/backlog/p-5d2e1c9a-*.md
  - packages/distribution/rust/tests/goldens/agent-hooks-vectors.json
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - packages/distribution/contracts/agent-hooks.v1.json
  - packages/holder-lock/rust/src/route.rs
  - packages/component-authority/model/doors/installation-shim-location.yaml
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - apps/fgos/src/wiring/doctor/mod.rs
  - packages/host-runtime/contracts/command-routes.json
  - test/rust-host/fgctl-init-download-sources.test.mjs
  - test/setup/agent-hooks.test.mjs
  - test/setup/checks-doctor-config.test.mjs
  - test/setup/registrations.test.mjs
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - apps/fgos/tests/cli_tests.rs
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
lead: head:lead-forgent-261204-0915-tier-9-4329f
host: fg-server2-jdp2bv
---

# Tier 9 closes: the surface points at the activated release and keeps one door

This is step 10, tier 9, of the order of all work (D4 of `ds-mqxkeqf44j`), the last tier of step 4.

**Amended 2026-12-04 11:4x** (supervisor order relaying the owner's 11:32 agreement, option A: rows go to the tier of
their component). Added: p-ces4w7vbsi (the owner's agreement lifts its "owner pick"), p-blcw4nn6pl (fix site
`apps/fgos/src/wiring/worktree.rs`, host-surface) and p-k4tf5aerpc (the refusal comes from `git_gate.rs`,
packaging-distribution), as Outcome 13 and phase 14, and phase 3. Moved out: p-t2dhvgxby5, to the late-rows plan
`261204-1134-tiers-0-8-late-rows`, so that one plan alone writes `scripts/lib/git-addon-stage.mjs` (its phase 9 also
fixes p-lw2ozhscp5 and p-3rynn6ad5a there). The rows of finished tiers from the same order went to that plan. Tiers 0-6 are
done, tier 7 (`261204-0552`) runs and tier 8 (`261204-0825`) is ready. Tier 9 is the stack value `T9-surface`. The
model now puts four components there: `packaging-distribution` (`src/setup/`, `packages/distribution/`),
`host-surface` (`bin/`, `src/cli/`, `src/verbs/`, `apps/fgos/`, `apps/fgctl/`), `learning-docs-registry`
(`src/report/`) and `fgos-gateway` (`apps/fgos-gateway/`). The 2026-11-30 scan (`scan-tier-9.md`) was written before
the layerings plan deleted the rows `claude-plugin`, `decision-citation-drift`, `ui-spec` and `host-invocation-routing`
and moved `documentation`, `write-door` and `document-identity` to tier 8.

**Scope.** Every open backlog row whose fix site sits in a T9-owned file, the rows earlier tiers handed up
(p-qyngb673pm from tier 2, p-fllz2aajji from tier 3, p-d3vxsgz6to from tier 5, the `knowledge-resolver.mjs` exception
from tiers 7 and 8), and the scan's model and spec defects, re-checked on main at `cacfe5778c` (2026-12-04) by three
read-only scouts. Their claims were spot-checked against the code before this plan was written (`agent_hooks.rs:712`,
`fetch.rs:439`, `rc_lines.rs:7`, `apps/fgctl/src/main.rs:50`, `questions.rs:839,928`, `init.rs:1586`,
`command-registry.mjs:1828`, `fgos-shell-integration.sh:101`).

Rows this plan works on but does not close (each stays open with a named reason in the closing report, so they are not
in `source`, which the land door closes on plan done): p-x2ta6ba5aj (its Done-when asks for 20 consecutive CI runs), p-k4tf5aerpc (owner answer q-hpop5mji6y: the gc-test clause is debt, no process-table port) and p-d3vxsgz6to (item 1 remains: direct-leg probe rows can carry a null reason).

Rows closed with evidence at close, no code: p-eyzxyvsbhx (`src/setup/agent-hooks.mjs` deleted in `4259868c5b`,
`test/architecture.test.mjs` retired-row check). Two more are closed by the integration phase only if its recorded run
proves them, and otherwise named in the closing report: p-cgf7ssy6ua (the `fgos-distribution` git-probe tests, green in
the unconfined release check `0fd51f0b0e`; the run names the tests) and p-5d2e1c9a (fixture modes kept since
`7e6f34a062`; one recorded run under `umask 002`). Neither is in `source`, so the plan close cannot mark them by
mistake.

Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-qejablaj6w, p-7bpw76lws4 (release recipe installs "latest", pin file left dirty) | the recipe is `.fgos/config.yaml` `release`, a `protectedConfigPaths` key, and the proof is a live release; owner pick |
| p-sh2geqn5zz, p-zqhl44dv3e, p-yzt2tjdtfi | fix site is session-host (T3), run-supervisor (T4) or git (T2); removing the leftover checkouts needs a grant |
| p-vyzy7isj3z (release test design), p-g3btj3bpqc (scratch clones arm live timers), p-68be2ae3 (`doctor --fix --dry-run`, per-fix time limit, backups) | new mechanisms or verbs (RUL104); owner picks |
| p-yfpixqfmdq, p-xagoeec2i4, p-zoy4wbg5xx | each row asks the owner to decide the behaviour first |
| p-4vd4wcbl5d, p-vhofak3qik, p-4qbpdv2cfw, the `install.ps1` proof of p-g3erqtmmib on Windows | Windows or macOS runners; the owner accepts the refusal or provides a runner |
| p-7lbid77g4g (fresh clone activates) | the final proof is a clone on another machine, and today's pin has `releaseVersion: null`, so a clone has nothing to download; owner pick on the pin |
| p-7eb9e65b, p-bssnrehp7e | the fault sits in an outside tool (`ak`); needs an ownership contract with it |
| p-6ectcp6jyg (skill render to Rust) | L; the row says a discussion comes first |
| p-3c9e7a15 (upgrade record per dependency) | spread across every component; not T9 code |
| p-bv4xcs2xdl, p-73d99989, p-mepuhdcxuy | fix site is execution (T5), runner (T8) or a test-support crate whose home is undecided |
| p-265qfonr5w (recursion-guard removal in six places) | the helper's home is host-runtime (T0) and four of six sites are T3, T4 and T8; the row asks for an OPC review |
| p-tnxbnqboeb, p-xpc327btjz, p-rnruofhvvi, p-2a39f940, p-09351985, p-eoxnl7prii | Work verbs and Node arms on the store frozen as history (D-ADR0082 §6); close as superseded or keep for the Work batch is an owner pick |
| p-810b034e, p-7kxvzimrbp, p-eiwz6yypdg, p-vhbgs3rtva | the row asks for a decision first, or the proof is a live timing |
| p-i33nf2avje, p-ond3qatb7k, STR38, STR48 | the gateway cluster waits on `ds-64l3h22msc`; the spike needs two machines |
| p-gzi4phphm5 | fixed by `fdc2877735` with a different approach than its Done-when names; the owner accepts the fix or not |
| `plugins/fgOS/` ownership (D-T9-3), a `learning-docs-registry` area spec (D-T9-10), `apps/fgctl/` moving to packaging (D-T9-6 part) | model scope picks; `plugins/` sits outside `coverage.roots` by design |
| D-T9-1, D-T9-2, D-T9-12 | now tier-8 rows; tier-8 phases 9 and 10 own them |
| plans `261115-1501` (status), `261113-0124`, `261006-1445`, `261124-1026` (draft, its "Layer T9" phase overlaps this plan), discussions ds-aixmrwypbg, ds-q7gqhcfobu, ds-heog63l6a7, ds-2uvyt2sey5, ds-sp7t7toqjx, ds-gw33h3nzwg, the scan's five landed branches | step-0 cleanup (`cleanup-list.md`), the supervisor's; the closing report lists those still open |

## Outcome

1. **Agent hooks run from any working directory and none bypasses the guard.** The Codex and agy rows carry the same
   guard as the Claude rows (p-ato5756utm); the OMP and Pi extension names the shim by its absolute path and a missing
   shim fails loudly instead of skipping the guard (p-c7e90b52).
2. **The timer names only the activated release and refuses `$`.** The managed timer names the release the machine
   store holds for the project's activation, never a tier-0 shim (p-qqcf5lqqtn), and a `$` in an interpolated value is
   refused (p-eya6aj5vkk, the Node half is gone).
3. **Fetch needs an explicit version when a base is set, and `fgctl upgrade` refreshes the machine fgctl.** The three
   download doors (`fetch.rs`, `install.sh`, `install.ps1`) read the version variable the same way and refuse a base
   with no version by name (p-g3erqtmmib); `refresh_fgctl` judges the installed fgctl path, not `current_exe`
   (p-i3ljk3empb). The git gate's process scan no longer refuses because an unrelated process on the machine is
   unreadable, so its upgrade test passes beside other confined workers (p-k4tf5aerpc).
4. **Init writes `root.json` durably and its gate test has a named budget.** `root.json` goes through the durable-file
   door like `activation.json`, and the fsync door row admits no other writer in `init.rs` (p-riuh7xxdga); the
   gate-time test asserts behaviour, or a budget whose source is named, with no hiding retry (p-x2ta6ba5aj, code part).
5. **Doctor and the shell integration point at the activated release.** `fgos-shell-integration.sh` runs the release
   the machine store holds for the activation (the launcher's rule) and refuses a committed shim (p-ls4tuvflrd);
   doctor reports a profile `source` line whose target is missing, and the row is rewritten to what is left
   (p-hrvbtwxhpi); doctor on an unactivated project says activation comes first and stops suggesting itself
   (p-abazvjazgt); `rc_lines.rs` names no deleted file (D-T9-11).
6. **One frontmatter reader for skill stamps.** `skill_stamp.rs` and `uninstall.rs` read the frontmatter through the
   YAML frontmatter door (p-33ldeduuhm).
7. **The host's text and probe tell the truth.** `questions answer --option` says it takes the option letter
   (p-l23sjiury4); a probe without `--record` leaves no assignment directory, and a failing leg always carries a reason
   code (p-d3vxsgz6to; its `--help` and stderr items are already done on main and are recorded).
8. **CI audits the gateway's dependencies.** `cargo deny` runs on the gateway manifest too, and each remaining finding
   is fixed in its lock or carries a recorded reason (p-7e41b0d3).
9. **The decision-citation helpers leave the scripts directory.** `bin/fgos.mjs` and `src/state/retrospective-doors.mjs`
   no longer import `scripts/check-decision-citation-drift.mjs`; the helpers live in the work-state file that uses
   them and the script is a thin CLI over them (D-T9-4).
10. **The host keeps one door for confined calls and one for moving main.** `questions` goes through the host's one
    confined arm and its second routing is deleted (p-fllz2aajji); `fgos land --catch-up` runs the land door's own
    catch-up step (`fgos_supervision::land::catch_up`, under the merge slot), so a plain sync of the main checkout
    never races a land, and the supervisor skill names it in place of a raw `git merge --ff-only` (p-qyngb673pm).
11. **The T9 specs say what the code is.** The packaging spec drops the retired `fgos setup` text, states the `$` rule
    once and describes phases 1-6; `ui-spec` and
    `herdr-web-dashboard` headers say they are folded into the gateway. The supervision spec names `land --catch-up` and
    the one confined arm (written by phase 10).
12. **The T9 model rows say what the code is.** `packaging-distribution` owns `install.sh`, `scripts/install.ps1`,
    `scripts/fgos-shell-integration.sh` and `docs/platform/packaging-distribution/`; `fgos-gateway` points at a spec
    that describes it; the stale "path prefix did not cover" notes for those paths in `contracts.yaml` go;
    `scripts/check-decision-citation-drift.mjs` has an owner; `docs/platform/README.md` no longer lists retired areas
    as portals; the `knowledge-resolver.mjs` exception carries its
    settled reason.
13. **Closed-lane cargo targets are reaped through one verb, and a dirty-worktree refusal keeps its name.** `fgos
    worktree targets` lists the cargo target directories this project created, the lane or worktree each belongs to and
    whether a process uses it; `--reap` removes those of closed lanes with `cargo clean --target-dir`, never the
    shared land target while a build runs (p-ces4w7vbsi). `fgos worktree remove` on a dirty worktree answers
    `worktree-dirty-preserved` through the one refusal mapping the land path already uses (p-blcw4nn6pl).

## Acceptance criteria

1. [core] `agent_hooks.rs` tests show every Codex and agy row guarded and an OMP/Pi hook run from an unrelated cwd
   reaching the shim (no exit 127, no silent skip); `cargo test -p fgos-distribution agent_hooks` passes.
2. [core] `timer.rs` tests show the unit naming the activated release (never the tier-0 shim) and one refusal per
   rule (`%`, control character, `$`); `cargo test -p fgos-distribution timer` passes.
3. [core] `packages/distribution/rust/tests/fetch_download.rs`, `test/install/install-sh.test.mjs` and
   `test/install/install-ps1.test.mjs` each show "base set, no version" refused naming `FGCTL_VERSION`, and the
   "latest follows the redirect" tests are retired; `test/rust-host/fgctl-upgrade.test.mjs` runs upgrade from another
   fgctl binary and shows the machine fgctl matches the release. `cargo test -p fgos-distribution --test
   fetch_download` and `node --test test/install/install-sh.test.mjs test/rust-host/fgctl-upgrade.test.mjs` pass;
   the ps1 test passes where `pwsh` is present and its skip is reported where it is not. The gc upgrade test in
   `fgctl-upgrade.test.mjs` passes with an unreadable unrelated process present (a fixture process table through the
   gate's existing process port), and still refuses for the project's own live process.
4. [core] `init.rs` writes `root.json` through the durable-file door and the fsync door row lists no other writer in
   it; the gate-time test asserts no bare 1000 ms budget, or names the budget's source; `cargo test -p
   fgos-distribution init` passes.
5. [debt-ok] p-x2ta6ba5aj's 20 consecutive CI runs. Debt-ok: CI history after merge; the closing report records the
   count reached or names the wait, and the row stays open until then.
6. [core] `test/scripts/fgos-shell-integration.test.mjs` shows the activated release run and a committed shim
   refused; `rc_lines.rs` and doctor tests show a dead `source` line reported, with a row in
   `packages/distribution/contracts/doctor-registry.v1.json`; a doctor test on an unactivated project answers
   "activate first" without suggesting `--fix` again; `rg -n 'shell-rc.mjs' packages/distribution/rust/src` finds
   nothing.
7. [core] `rg -n 'fn cut_frontmatter_body|fn frontmatter_source' packages/distribution apps/fgos` finds no private
   reader; the frontmatter door row lists both callers; `cargo test -p fgos-distribution skill_stamp` and `cargo test
   -p fgos uninstall` pass.
8. [core] The manifest (regenerated, never hand-edited) and the registry say the option letter; `dispatch_subs`
   tests show no assignment directory without `--record` and a reason code on a failing leg; `cargo test -p fgos
   dispatch_subs` and `node --test test/cli/command-registry.test.mjs` pass.
9. [core] `.github/workflows/ci.yml` runs `cargo deny` on `apps/fgos-gateway/Cargo.toml`; a local `cargo deny
   --manifest-path apps/fgos-gateway/Cargo.toml --config .github/cargo-deny.toml check advisories bans sources` is
   clean or every finding has a recorded reason in the config.
10. [core] `rg -n 'check-decision-citation-drift' bin src` finds nothing; `node --test
    test/scripts/check-decision-citation-drift.test.mjs test/state/decision-relation.test.mjs` passes; `test/node-files-baseline.txt` is unchanged or shorter.
11. [core] `rg -n 'HEAD_SOCKET_ENV|fn through_socket' apps/fgos/src/wiring/questions.rs` finds nothing and
    `apps/fgos/tests/questions_head.rs` passes through the one arm; `apps/fgos/tests/supervision_verbs.rs` runs
    `land --catch-up` concurrently with a paths land and shows neither fails with a ref-write error; `cargo test -p
    fgos --test questions_head --test supervision_verbs` passes.
12. [core] The specs as in Outcome 11; `node --test test/scripts/doc-health.test.mjs` passes.
13. [core] The model as in Outcome 12; `node --test test/architecture.test.mjs` passes with no violation in T9 paths.
14. [core] Each source row is set `done` with its commit; p-cgf7ssy6ua and p-5d2e1c9a are closed only on the recorded
    run, otherwise named; `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check
    --worktree <integration worktree>`).
15. [core] `packages/distribution/rust/tests/targets.rs` shows a closed-lane target removed, a target in use refused and
    the land target kept while a build runs; a test in `apps/fgos/src/wiring/worktree.rs` shows a dirty worktree's
    refusal answered as `worktree-dirty-preserved`; `cargo test -p fgos-distribution --test targets` and `cargo test
    -p fgos worktree` pass.
16. [debt-ok] The first `--reap` on this machine and the disk it frees. Debt-ok: it runs after the release carrying
    phase 14 is activated; the closing report records it or names the wait.
17. [core] p-hzs2roh4y3's done-when, owner-approved scope widening (q-jtbidjexpx, answer A, 2026-12-04): the plan
    contract check reads answered and acked questions through a flag the host accepts, a failed read is reported
    instead of swallowed, and `node --test test/scripts/plan-contract-check.test.mjs` shows an acked question counts
    as answered. Only `scripts/plan-contract-check.mjs` and its test are added; the tier-9 lead lands the fix.

## Non-goals

- Every item in the table above.
- New Node files. `test/node-files-baseline.txt` only shrinks.
- Any change to the `land` or `release` config, another `protectedConfigPaths` key, a grant or confinement.
- New verbs. `--catch-up` is one flag on the existing land verb over the land door's existing first step (L10);
  `targets` is one subcommand of the existing `worktree` verb, owner-agreed 2026-12-04.
- Windows or macOS proof.

## Authority map

`fgos authority locate` ranks by word overlap only (backlog p-peokivdmox) and put none of the sentences below on an
owner above score 3; each row id was taken from the model row whose `owns` or door `job` names the job, and every id
is in the model.

| New thing | Model row | Note |
|---|---|---|
| Guarded Codex, agy, OMP and Pi hook rows | agent-hook-table | survivor: the guarded Claude row builder in `agent_hooks.rs`; retired: the bare `shim_command` rows |
| Timer names the activated release, refuses `$` | managed-timer | survivor: the launcher's activation rule; retired: the tier-0 shim preference in `timer.rs` |
| Explicit version for a set base, machine fgctl refresh | packaging-distribution | survivor: `fetch.rs` download door, `fgctl_refresh.rs`; retired: `resolve_latest_tag` and `current_exe` judgment |
| Durable `root.json` | fsync-a-file-or-directory-from-rust | survivor: the durable-file door already used for `activation.json`; retired: the plain `std::fs::write` |
| Dead rc `source` line report, unactivated-project doctor answer | shell-rc-fgos-lines | survivor: `dead_source_lines` (`rc_lines.rs`) wired into the packaging doctor judgments (`packaging-doctor-judgments`); nothing new in the reader |
| One frontmatter reader for skill stamps | read-a-yaml-frontmatter-block | survivor: the frontmatter door; retired: `cut_frontmatter_body`, `frontmatter_source` |
| Decision-citation helpers in work-state | work-state | survivor: `src/state/retrospective-doors.mjs`; retired: the helper exports of `scripts/check-decision-citation-drift.mjs` (it stays a CLI) |
| Questions through the one confined arm | questions | survivor: the host's confined arm in `apps/fgos/src/wiring/supervision.rs`; retired: `HEAD_SOCKET_ENV` and `through_socket` in `questions.rs` |
| Closed-lane target listing and reaping | packaging-distribution | survivor: `cargo clean --target-dir` as the only deletion, `fgos_git::LAND_CARGO_TARGET` as the kept target, the process facts door for "in use"; added: `worktree targets` |
| Dirty-worktree refusal name | host-surface | survivor: `worktree_removal_refusal_code` (`supervision.rs`); retired: the catch-all in `refusal_of` (`worktree.rs`) |
| `land --catch-up` | supervision | survivor: `fgos_supervision::land::catch_up`, already used by `session_write_publish.rs`; added: one flag on the land verb |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Agent hooks run from any cwd and none bypasses the guard](phase-01-agent-hooks.md) | - | packages/distribution/rust/src/agent_hooks.rs, packages/component-authority/model/doors/agent-hook-table.yaml, `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json`, `packages/distribution/contracts/agent-hooks.v1.json`, `test/setup/agent-hooks.test.mjs` | 1 | done |
| 2 | [The timer names only the activated release and refuses `$`](phase-02-timer.md) | - | packages/distribution/rust/src/timer.rs, packages/component-authority/model/doors/managed-timer.yaml | 1 | done |
| 3 | [Fetch needs a version when a base is set; upgrade refreshes the machine fgctl](phase-03-fetch-and-fgctl-refresh.md) | - | packages/distribution/rust/src/fetch.rs, packages/distribution/rust/tests/fetch_download.rs, packages/distribution/rust/src/fgctl_refresh.rs, packages/distribution/rust/src/git_gate.rs, apps/fgctl/src/main.rs, install.sh, scripts/install.ps1, test/install/install-sh.test.mjs, test/install/install-ps1.test.mjs, test/rust-host/fgctl-upgrade.test.mjs, `packages/holder-lock/rust/src/route.rs`, `test/rust-host/fgctl-init-download-sources.test.mjs` | 1 | done |
| 4 | [Init writes root.json durably; its gate test has a named budget](phase-04-init-durable-and-gate-budget.md) | - | packages/distribution/rust/src/init.rs, packages/component-authority/model/doors/fsync-a-file-or-directory-from-rust.yaml | 1 | done |
| 5 | [Doctor and the shell integration point at the activated release](phase-05-doctor-and-shell-integration.md) | - | scripts/fgos-shell-integration.sh, test/scripts/fgos-shell-integration.test.mjs, packages/distribution/rust/src/rc_lines.rs, packages/distribution/rust/src/doctor.rs, apps/fgos/src/wiring/doctor/git.rs, apps/fgos/src/wiring/doctor/packaging.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/component-authority/model/doors/shell-rc-fgos-lines.yaml, packages/component-authority/model/doors/packaging-doctor-judgments.yaml, `packages/component-authority/model/doors/installation-shim-location.yaml`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`, `apps/fgos/src/wiring/doctor/mod.rs` | 1 | done |
| 6 | [One frontmatter reader for skill stamps](phase-06-frontmatter-reader.md) | - | packages/distribution/rust/src/skill_stamp.rs, apps/fgos/src/wiring/uninstall.rs, packages/component-authority/model/doors/read-a-yaml-frontmatter-block.yaml | 1 | done |
| 7 | [The host's text and probe tell the truth](phase-07-host-text-and-probe.md) | - | src/cli/command-registry.mjs, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/dispatch_subs/probes.rs, apps/fgos/src/wiring/dispatch_subs/tests.rs | 1 | done |
| 8 | [CI audits the gateway's dependencies](phase-08-gateway-deny.md) | - | .github/workflows/ci.yml, .github/cargo-deny.toml, apps/fgos-gateway/Cargo.toml, apps/fgos-gateway/Cargo.lock | 1 | done |
| 9 | [The decision-citation helpers leave the scripts directory](phase-09-citation-helpers.md) | - | scripts/check-decision-citation-drift.mjs, src/state/retrospective-doors.mjs, bin/fgos.mjs, test/scripts/check-decision-citation-drift.test.mjs, test/state/decision-relation.test.mjs | 1 | done |
| 10 | [The host keeps one door for confined calls and for moving main](phase-10-host-one-doors.md) | 7, 14 | apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/main.rs, apps/fgos/tests/questions_head.rs, apps/fgos/tests/supervision_verbs.rs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-manifest.json, core/skills/fgos-supervisor/SKILL.md, docs/platform/supervision/spec.md, `plugins/fgOS/skills/fgos-supervisor/SKILL.md` | 3 | done |
| 11 | [The T9 specs say what the code is](phase-11-specs.md) | 1, 2, 3, 4, 5, 6, 10, 14 | docs/platform/packaging-distribution/spec.md, docs/platform/ui-spec/spec.md, docs/platform/herdr-web-dashboard/spec.md | 4 | done |
| 12 | [The T9 model rows say what the code is](phase-12-model-rows.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14 | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, test/architecture.test.mjs, docs/platform/README.md | 4 | done |
| 13 | [Integrate, gate, close the rows](phase-13-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15 | plans/261204-0915-tier-9-surface/reports/**, changelog.d/**, plans/backlog/p-ato5756utm-*.md, plans/backlog/p-c7e90b52-*.md, plans/backlog/p-qqcf5lqqtn-*.md, plans/backlog/p-eya6aj5vkk-*.md, plans/backlog/p-g3erqtmmib-*.md, plans/backlog/p-i3ljk3empb-*.md, plans/backlog/p-riuh7xxdga-*.md, plans/backlog/p-ls4tuvflrd-*.md, plans/backlog/p-hrvbtwxhpi-*.md, plans/backlog/p-abazvjazgt-*.md, plans/backlog/p-33ldeduuhm-*.md, plans/backlog/p-l23sjiury4-*.md, plans/backlog/p-d3vxsgz6to-*.md, plans/backlog/p-7e41b0d3-*.md, plans/backlog/p-fllz2aajji-*.md, plans/backlog/p-qyngb673pm-*.md, plans/backlog/p-eyzxyvsbhx-*.md, plans/backlog/p-ces4w7vbsi-*.md, plans/backlog/p-blcw4nn6pl-*.md, plans/backlog/p-k4tf5aerpc-*.md, plans/backlog/p-x2ta6ba5aj-*.md, plans/backlog/p-cgf7ssy6ua-*.md, plans/backlog/p-5d2e1c9a-*.md, `test/setup/checks-doctor-config.test.mjs`, `test/setup/registrations.test.mjs`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `apps/fgos/tests/cli_tests.rs`, `docs/platform/component-boundary.md`, `docs/platform/architecture-map.md` | 5 | done |
| 14 | [Closed-lane cargo targets are reaped through one verb; a dirty refusal keeps its name](phase-14-worktree-targets-and-dirty-refusal.md) | 7 | packages/distribution/rust/src/targets.rs, packages/distribution/rust/src/lib.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/worktree.rs, apps/fgos/src/routing.rs, src/cli/command-registry.mjs, packages/host-runtime/contracts/command-manifest.json, `apps/fgos/src/wiring/supervision.rs`, `packages/host-runtime/contracts/command-routes.json` | 2 | done |
| 15 | [The plan contract check sees acked questions](phase-15-contract-check-acked.md) | - | scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs | 1 | done |

Phases 1-9 share no file and may run at once; each owns its own door row file under `model/doors/`, which no other
ready or running plan writes. Phases 7, 14 and 10 run in that order: all three write `command-registry.mjs` and the
generated manifest. Phases 11 and 12 describe the final code. Waves state only what may run together; the lead starts no more
phases at once than the machine's capacity allows (one release gate per machine). Capabilities: phases 1-12 and
14 `code:implement`, phase 13 `code:test`.

**Dependence on tiers 7 and 8.** Phases 1-9 and 11 do not depend on them: no tier-7 or tier-8 phase writes
`packages/distribution/`, `apps/fgctl/`, the install scripts, `dispatch_subs/`, the citation script, `bin/fgos.mjs`,
`src/state/retrospective-doors.mjs`, the door row files named here or the specs of phase 11. The running late-rows plan
`261203-1922` wrote `probes.rs`, `uninstall.rs` and `distribution/rust/src/lib.rs` in phases now done; its open phases
7 (parked) and 8 (integration) write none of this plan's files. So the supervisor may admit this plan once a slot is
free. Two phases hold, written as `draft` with a Hold line (not parked, p-qo6dsjzbfu):

- Phase 10 writes `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
  `core/skills/fgos-supervisor/SKILL.md` and `docs/platform/supervision/spec.md`, which tier-8 phases 1, 6, 7 and 10
  write; it lifts once tier-8 phases 6, 7 and 10 have landed.
- Phase 12 writes `components.yaml`, `contracts.yaml`, `test/architecture.test.mjs` and `docs/platform/README.md`,
  which tier-7 phase 3 (widened 2026-12-04 by the README) and tier-8 phase 9 write; it lifts once both have landed.

Phase 13 closes the tier only after them, so tier 9 is checked after tiers 7 and 8 land (D4).

Checked: `node scripts/plan-contract-check.mjs --plan plans/261204-0915-tier-9-surface` and `fgos resource-check
--plan plans/261204-0915-tier-9-surface`.

Prior art reused: the guarded Claude hook row builder; the launcher's activation rule (`launcher.sh`); the
durable-file door used for `activation.json`; `cargo clean --target-dir` and `LAND_CARGO_TARGET`; the land path's
`worktree_removal_refusal_code`; `dead_source_lines`; the YAML frontmatter door; the land door's
`catch_up`, already composed in `session_write_publish.rs`; the host's confined arm in `supervision.rs`; the workspace
`cargo deny` step (`ci.yml:429-430`). Missing and added: one flag on `land`, one subcommand of `worktree`, one doctor row.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change, no new component, no `protectedConfigPaths` key: phase 8 edits the
CI workflow and the deny config, which are repository files, not fgOS config; phase 10 adds a flag over an existing
door, not a new trust boundary (the catch-up step already runs for `session write` heads). The new doctor row goes
through `packages/distribution/contracts/doctor-registry.v1.json` and warns, never repairs. Every step reverts with
its merge.

### Split

Parallel phases by file boundary, landed as one plan; two phases hold on named landings of tiers 7 and 8 rather than
blocking the plan. Every phase is code and text inside the repository with no state outside it, so the reverse path of
each is a revert of its merge.

## Owner questions

- q-ndntnkx57f (answered 2026-12-04 06:51 UTC, option A): code:implement runs on claude on this machine; the deepseek/thehive failure is investigated separately. Wave 1 reruns at most 4 units at once with claude as the run's soft preference until the supervisor reorders `capabilities.code:implement.prefer`.
- q-hpop5mji6y (answered 2026-12-04, option A): phase 3 closes without the gc-test clause of criterion 3 (the git gate's scan reads the real /proc and has no fixture port; scoping it is a new mechanism). The clause is named debt in the closing report and p-k4tf5aerpc stays open with that finding.

None other asked here. The closing report lists for the owner, with reason and benefit (RUL104): the release recipe pair
(p-qejablaj6w, p-7bpw76lws4), the new mechanisms (p-vyzy7isj3z, p-g3btj3bpqc, p-68be2ae3), the decide-first
rows (p-yfpixqfmdq, p-xagoeec2i4, p-zoy4wbg5xx, p-810b034e, p-7kxvzimrbp, p-eiwz6yypdg, p-vhbgs3rtva), the Windows and
macOS rows, p-7lbid77g4g's pin, the outside-tool pair, p-6ectcp6jyg, p-265qfonr5w, the frozen-Work rows, the gateway
cluster, p-gzi4phphm5's fix, and the model scope picks (`plugins/fgOS/`, a `learning-docs-registry` spec, `apps/fgctl/`).

## Risks and rollback

- **The plan's own close runs through today's land door.** A plan close marks every `source` row done; so `source`
  lists only rows this plan expects to close. If a remainder keeps a source row open (for example p-d3vxsgz6to's
  reason code cannot be reproduced offline), the lead reopens that row in the same land and names it.
- **Agent hook and timer changes reach live sessions.** They take effect only when a release carrying them is
  activated and `fgos init` rewrites the hooks and timers; the tests pin both the guard and the activated-release
  rule. Revert restores the old rows on the next init.
- **Refusing a base with no version breaks a mirror user.** Done-when asks for exactly that; the refusal names
  `FGCTL_VERSION`, so the fix is one variable.
- **`land --catch-up` misused as a land.** It runs only the catch-up step, commits and pushes nothing, and refuses
  `land-target-ahead` as `session write` already does.
- **Gateway deny finds advisories.** Each finding is fixed in the gateway lock or given a recorded reason; the CI step
  is not merged red.
- **Reaping removes a target still needed.** `--reap` removes only targets whose lane has no registered worktree and no
  process using them, through `cargo clean --target-dir`; a removed target is rebuilt by the next build, so the reverse
  path is a rebuild.
- **Held phases.** If tier 7 or 8 stalls, phases 1-9 and 11 still land; phases 10 and 12 wait and the closing report
  names the wait. Nothing is half-done on main.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
