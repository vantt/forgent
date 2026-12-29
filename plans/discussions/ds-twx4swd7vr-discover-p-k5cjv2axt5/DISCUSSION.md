---
id: ds-twx4swd7vr
title: "Discovery: Doctor warns when the installed fgos shim is older than the active release"
status: open
source:
  - p-k5cjv2axt5
created: 2026-12-25
case: wf-run-1798166843513-f0b050b0
---

# Discovery: Doctor warns when the installed fgos shim is older than the active release

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's premise does not match the code and records, so what to build is not settled. The launcher that a release install puts on PATH has no release of its own: it runs whatever the project activated. An old host binary in its place is already failed by doctor row project-fgos-launcher as a foreign fgos. Version 0.2.0 is the version of the current source too, so it does not identify an old release. A related open row says the worktree refusal was caused by a missing .fgos/config.yaml, not by an old host.

**Open: the missing point**

> Two points need a person. (1) Which file is the 'installed shim' and what is still unflagged: an old host binary first on PATH (already failed by project-fgos-launcher, without naming releases), an old binary at ~/.local/bin/fgos that is not first on PATH but is pointed at by FGOS_HOST_BIN or a script (not flagged by that row, which reads only the first fgos on PATH), or neither, which would leave nothing to build or only a better message on the existing row. A foreign binary's release identity would also need a defined source, since the version string does not tell releases apart. (2) Whether the hook part is still wanted and what 'the release to activate' means: the hook picks FGOS_HOST_BIN or an activated release and never ~/.local/bin/fgos by itself, and p-uih4diqreo attributes the rule-owner-unknown refusal to a missing config.yaml and asks for the refusal to name that instead. The target machine's ~/.local/bin/fgos could not be inspected from this session.

**Evidence**

> packages/distribution/rust/src/launcher.rs:6 - the launcher walks up to the nearest activation and runs the release it names
> packages/distribution/rust/src/launcher.rs:110 - project-fgos-launcher inspects the first fgos on PATH; a non-launcher file is Foreign
> packages/distribution/rust/src/launcher.rs:202 - Foreign fails the row and names the file, but no release
> apps/fgos/src/wiring/doctor/packaging.rs:234 - the row is skipped as passing only when the running payload is a source checkout
> packages/distribution/rust/src/release_rows.rs:522 - active-release-matches-checkout compares the active payload with the source tree, not anything on PATH
> package.json:3 - version is 0.2.0, the same as in Cargo.toml:88
> scripts/lib/host-bin.mjs:156 - the hook's host comes from FGOS_HOST_BIN or an activation, not from ~/.local/bin/fgos
> .githooks/pre-commit:654 - the rule-unit refusal advice says to activate a release with the context-engine door and names none
> packages/agent-context-engine/rust/src/check.rs:40 - rule-owner-unknown is raised when the owner registry does not know the unit's owner
> plans/backlog/p-uih4diqreo-worktree-pre-commit-rule-unit-check-answers-rule-owner-unknown-when-the-worktree-has-a-fgos-directory-without-config-yaml.md:25 - the true cause is the missing config.yaml, not the host version
> plans/261220-1334-fast-p-guggj5ur4z/plan.md:33 - the doctor warning for a stale ~/.local/bin/fgos shim was left to its own row

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Doctor warns when the installed fgos shim is older than the active release
> 
> 
> # Why
> 
> The host at ~/.local/bin/fgos can be an old release (0.2.0 was seen) while another release is active. A hook or script that is pointed at it answers rule-owner-unknown for rule units the old host does not know, and agents learn of the mismatch only when a commit is refused. fgos doctor's active-release check does not flag it.
> 
> # Done when
> 
> fgos doctor reports a read-only warning that names both the installed shim's release and the active release when they differ, and the hook's refusal names the release to activate.
> 
> # Notes
> 
> Split from p-kjljfqhh3h, whose worktree-commit half was fixed by plan 261220-1334-fast-p-guggj5ur4z. A doctor row needs an entry in packages/distribution/contracts/doctor-registry.v1.json.

**Open point**

> Two points need a person. (1) Which file is the 'installed shim' and what is still unflagged: an old host binary first on PATH (already failed by project-fgos-launcher, without naming releases), an old binary at ~/.local/bin/fgos that is not first on PATH but is pointed at by FGOS_HOST_BIN or a script (not flagged by that row, which reads only the first fgos on PATH), or neither, which would leave nothing to build or only a better message on the existing row. A foreign binary's release identity would also need a defined source, since the version string does not tell releases apart. (2) Whether the hook part is still wanted and what 'the release to activate' means: the hook picks FGOS_HOST_BIN or an activated release and never ~/.local/bin/fgos by itself, and p-uih4diqreo attributes the rule-owner-unknown refusal to a missing config.yaml and asks for the refusal to name that instead. The target machine's ~/.local/bin/fgos could not be inspected from this session.

Source: p-k5cjv2axt5
