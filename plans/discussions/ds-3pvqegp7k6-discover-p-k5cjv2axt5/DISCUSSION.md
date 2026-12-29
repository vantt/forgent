---
id: ds-3pvqegp7k6
title: "Discovery: Doctor warns when the installed fgos shim is older than the active release"
status: settled
source:
  - p-k5cjv2axt5
created: 2026-12-25
case: wf-run-1798166357188-5e43889d
---

# Discovery: Doctor warns when the installed fgos shim is older than the active release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No existing row names the two releases. active-release-matches-checkout compares the payload with the source tree, and project-fgos-launcher only says a foreign fgos is not the launcher. The work is bounded: one warning row beside activation-matches-pin, plus a release name in the hook's rule-unit refusal. No product decision is open.

## 4. Quyết định đã chốt

**D1**

> Proposed: the project launcher has no release of its own, so the row is ok for it. It warns only when the fgos in the installers' bin directory is another binary that differs from the active release's bin/fgos.

**D2**

> Proposed: identify releases by binary digest against the release store (release tag or short digest, else 'unknown release'), not by --version, because package.json and the Cargo workspace say 0.2.0 while the pin says v0.2.0-rc.53.

**D3**

> Proposed: warn on any difference, as the done-when says, without ordering 'older'; the row never fails and has no fix.

**D4**

> Proposed: the hook refusal names the activated release, and the FGOS_HOST_BIN host when that override is in use. It must not blame a stale host for every rule-owner-unknown, since p-uih4diqreo records another cause (a worktree .fgos without config.yaml).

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

**Verify command**

> cargo test -p fgos-distribution && fgos coding test run --base main

**Evidence**

> packages/distribution/rust/src/release_rows.rs:522 - active-release-matches-checkout compares the active payload with the source working tree, not an installed host binary
> packages/distribution/rust/src/launcher.rs:5 - the launcher runs the release of the nearest project activation, so it has no release of its own
> packages/distribution/rust/src/launcher.rs:202 - a foreign fgos first on PATH already fails project-fgos-launcher, but the message names no release
> packages/distribution/rust/src/release_rows.rs:769 - activation-matches-pin is the existing warn-never-fail pattern over the activation
> packages/distribution/rust/src/machine_binary.rs:84 - installers_bin_dir resolves FGCTL_INSTALL_DIR, the Windows folder or ~/.local/bin
> scripts/lib/host-bin.mjs:159 - FGOS_HOST_BIN, when set, is the hook's only host; otherwise the hook uses the activation and never looks in ~/.local/bin
> .githooks/pre-commit:654 - CONTEXT_ENGINE_FIX says to activate a release with the context-engine door and names none
> .githooks/pre-commit:706 - rule-unit refusals such as rule-owner-unknown are printed without any release
> package.json:3 - version is 0.2.0, while .fgos/distribution.json pins releaseVersion v0.2.0-rc.53

Source: p-k5cjv2axt5

discussion: settled
