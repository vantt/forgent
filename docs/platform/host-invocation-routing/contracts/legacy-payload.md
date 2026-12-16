# Contract: Legacy Payload

```txt
Document type: Contract
Audience: Human reviewer, architect, maintainer, implementation agent
Purpose: Define how the host locates the active release's payload now that a release ships no Node payload
Design status: Draft
Canonical: Yes, after review
Owner: Host invocation
Last reviewed: 2026-12-16
Related:
- docs/platform/host-invocation-routing/architecture/legacy-cli-transition.md
- docs/platform/host-invocation-routing/contracts/command-route-descriptor.md
- docs/platform/packaging-distribution/contracts/release-manifest.md
Implementation: Release manifest schema version 2; no legacy lane
Provenance: `docs/platform/host-invocation-routing/contracts/legacy-payload.md` at `947dc310396071a4d530216d5c06d05993d63bf5`
Writer type: Original writer attribution not recorded; retained source provenance
Canonical for: The stated document scope; source implementation limits remain explicit
Use this when: Locate the active release's payload, or check what replaced the Node payload and its lane
Do not use this for: Authority beyond the declared scope or implementation truth without the cited verification
Supersedes: The mapped source location; source provenance is retained
Superseded by: None recorded
```

## 1. Contract

A release ships no Node payload. Since 2026-12-16 (D-ADR0094, harden 5q) the release builder writes release
manifest schema version 2: one content payload `components.payload` (`root`, `digest`) under `share/fgos`, which
nothing runs. The host has no legacy lane: every verb is native, and `fgos hook` refuses a kind it does not run by
itself (`apps/fgos/src/routing.rs`, `hook_refusal`). The recursion guard `FGOS_RUST_HOST_RECURSION_GUARD` is gone
with the lane.

A version 1 release (`components.legacyNode` with `root`, `entry`, `digest`) is still read, so `fgctl repair` or a
rollback can activate it; the host reads only its payload root.

## 2. Resolution Rule

The Rust host resolves the payload root of the active release:

```txt
join(activeReleasePath, components.payload.root)        (version 2)
join(activeReleasePath, components.legacyNode.root)     (version 1)
```

through `ReleaseManifest::payload` (`packages/distribution/rust/src/manifest.rs`) after verifying the release
(`apps/fgos/src/legacy_exec.rs`, `resolve_payload`). It must not resolve the payload through PATH, caller cwd, a
hardcoded source path, or a package-manager bin entry.

## 3. Compatibility Rule

The checkout's `bin/fgos.mjs` (deleted after 352bc104c0) and `src/` are not part of any release. The doctor's rows bridge, the last caller of
the Node launcher in `legacy_exec.rs`, goes with them; the launcher goes with the bridge.

## 4. Implementation Alignment

| Design claim | Implementation status | Evidence | Gap / next action |
| --- | --- | --- | --- |
| A release ships no Node payload. | `implemented` | [../../../../scripts/build-rust-distribution.mjs](../../../../scripts/build-rust-distribution.mjs), [../../../../test/rust-host/release-tree.test.mjs](../../../../test/rust-host/release-tree.test.mjs) | None. |
| The release manifest locates the payload root. | `implemented` | [release manifest contract](../../packaging-distribution/contracts/release-manifest.md) section 10 | None. |
| The host has no legacy lane. | `implemented` | [../../../../apps/fgos/src/routing.rs](../../../../apps/fgos/src/routing.rs), [../../../../apps/fgos/tests/mailbox_routes.rs](../../../../apps/fgos/tests/mailbox_routes.rs) | None. |
| The host answers every help form. | `implemented` | [../../../../apps/fgos/src/help.rs](../../../../apps/fgos/src/help.rs), [../../../../test/rust-host/help-routes.test.mjs](../../../../test/rust-host/help-routes.test.mjs) | None. |

## 5. Related Files

| Relationship | File |
| --- | --- |
| legacy transition | [../architecture/legacy-cli-transition.md](../architecture/legacy-cli-transition.md) |
| command route descriptor | [command-route-descriptor.md](command-route-descriptor.md) |
| release manifest | [../../packaging-distribution/contracts/release-manifest.md](../../packaging-distribution/contracts/release-manifest.md) |
| source transition | `../architecture/legacy-cli-transition.md#legacy-cli-transition` |
