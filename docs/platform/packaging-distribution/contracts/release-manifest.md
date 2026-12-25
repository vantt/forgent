# Contract: Release Manifest

```txt
Document type: Contract
Audience: Maintainer, release engineer, implementation agent
Purpose: Describe the fgOS release manifest contract used by packaging-distribution
Design status: Accepted at atomic cutover
Contract design status: Frozen (V1); V2 accepted, reader implemented (section 10)
Implementation status: Implemented
Canonical: Yes, after review
Owner: Packaging-distribution
Source type: Code scan of scripts/build-rust-distribution.mjs, packages/distribution/rust/src/manifest.rs, and packages/distribution/rust/tests/schema_golden.rs
Last reviewed: 2026-12-15
Related:
- docs/platform/packaging-distribution/verification/implementation-alignment.md
- packages/distribution/rust/src/manifest.rs
- packages/distribution/rust/tests/schema_golden.rs
- scripts/build-rust-distribution.mjs
Implementation: Original section-specific implementation statements retained; provenance does not certify current implementation
Provenance: Existing area document plus source-detail carriage at 77830ba77eb05991d95b005919776ee6254e833b
Writer type: Human + agent coauthor
Canonical for: The topic stated by this document, subject to the unchanged switchboard route and independent review
Use this when: Reading this area topic and its retained design details
Do not use this for: Claiming a truth review or an authority cutover from carriage alone
Supersedes: No authority transition in this carriage pass
Superseded by: None recorded
```

## 1. Purpose

`manifest.json` is the release identity and verification record for a staged fgOS runtime. It is located at the root of every staged release tree under `machineReleaseStore/releases/<artifactDigest>/manifest.json`.

## 2. Frozen Schema V1 Shape

Schema version 1 is frozen as shown here. Schema version 2 (section 10) replaces its Node fields with one content payload entry; both versions are read through one door. Rust serde definitions live in `packages/distribution/rust/src/manifest.rs` (`ReleaseManifest`).

```json
{
  "schemaVersion": 1,
  "artifactDigest": "sha256:<64-hex>",
  "digestKind": "sha256",
  "releaseVersion": "0.1.0",
  "sourceRevision": "abcdef123456",
  "createdAt": "2026-09-14T00:00:00.000Z",
  "target": {
    "os": "linux",
    "arch": "x86_64",
    "libc": "gnu"
  },
  "entries": {
    "fgos": "bin/fgos",
    "fgosRunner": "bin/fgos-runner"
  },
  "components": {
    "legacyNode": {
      "root": "libexec/legacy-node",
      "entry": "bin/fgos.mjs",
      "digest": "sha256:<64-hex>"
    },
    "runner": {
      "path": "bin/fgos-runner",
      "digest": "sha256:<64-hex>"
    },
    "workshop": {
      "skillsDigest": "sha256:<64-hex>",
      "agentsDigest": "sha256:<64-hex>",
      "proseDigest": "sha256:<64-hex>"
    }
  },
  "requires": {
    "node": ">=20.0.0",
    "git": ">=2.30.0"
  },
  "stateSchemas": {
    "read": ["1"],
    "write": ["1"],
    "migrations": []
  },
  "files": [
    {
      "path": "bin/fgos",
      "kind": "file",
      "digest": "sha256:<64-hex>",
      "mode": "0755",
      "class": "binary"
    }
  ]
}
```

## 3. Field Specifications & Optionality

| Field | Type | Required? | Description |
| --- | --- | --- | --- |
| `schemaVersion` | integer | Yes | `1` for V1, `2` for V2 (section 10). Any other value is refused by its version, before the shape is read. |
| `artifactDigest` | string | Yes | Canonical SHA-256 tree digest over manifest without `artifactDigest`. |
| `digestKind` | string | Optional | Defaults to `"sha256"` if omitted. |
| `releaseVersion` | string | Optional | Semantic release version (e.g. `"0.1.0"`). |
| `sourceRevision` | string | Optional | Git commit hash from which release was built (section 11). |
| `createdAt` | string | Optional | ISO 8601 UTC time of the source commit, not of the build (section 11). |
| `target` | object | Yes | Target platform info (`os`, `arch`, optional `libc`). |
| `entries` | object | Yes | Native executable entry points (`fgos`, optional `fgosRunner`, optional `fgctl`, `fgosd`, `messageBus`; see sections 9 and 11). |
| `components` | object | Yes | Payload component locators (see sections 4 and 10). Exactly one payload entry. |
| `requires` | object | Yes in V1, optional in V2 | System prerequisites (optional `node`, `git` semver range strings). `node` is a V1 field. |
| `stateSchemas` | object | Optional | Work-state schema compatibility (`read`, `write`, `migrations`). In V1, `migrations` is reserved and must be empty. |
| `files` | array | Yes | Array of manifest file entries (`path`, `kind`, `digest`, `mode`, `class`). |

## 4. Legacy Node Ownership Boundary Invariant

`components.legacyNode.root` and `components.legacyNode.entry` remain the **ONLY** legacy Node payload locator across the entire platform.

- The Rust host resolves the Node CLI entrypoint exclusively through `manifest.components.legacyNode`, never `PATH`, never `cwd`, and never hardcoded outside the manifest.
- A V1 manifest without `components.legacyNode` carries no payload entry and is refused at every manifest read (`ReleaseManifest::payload`).
- Empty, absolute, or parent-traversing `root`, `entry`, or `digest` fails `ReleaseManifest::validate_payload_invariant`.
- `entry` is relative to `root`; it must not repeat the `root` prefix.

## 5. Digest Rule

`artifactDigest` is the canonical manifest/tree identity. It is recomputed by canonicalizing the manifest without `artifactDigest` using pure Rust SHA-256 (`packages/distribution/rust/src/verify.rs`), not from archive bytes.

## 6. Safety Rules

Release staging and preflight reject:
- symlinks anywhere in payload;
- entries escaping the source checkout or staged tree (path traversal);
- corrupt or mismatched file digests;
- non-canonical manifest file ordering;
- unsafe tar extraction paths and Windows drive letter paths.

## 7. Evidence

| Claim | Evidence |
| --- | --- |
| Manifest struct frozen and documented | `packages/distribution/rust/src/manifest.rs` |
| Manifest builder (writes V2, section 10) | `scripts/build-rust-distribution.mjs` |
| Artifact digest reproducible | `test/rust-host/release-tree.test.mjs` |
| Stage, preflight, and host verify manifest and release files (`verify_release_files` + `verify_payload`) | `packages/distribution/rust/src/store.rs`, `packages/distribution/rust/src/verify.rs`, `apps/fgos/src/legacy_exec.rs`, `test/rust-host/fgctl-stage.test.mjs` |
| Payload safety and digest enforcement regression tests (commits 19000200, 3b3a95fc: symlink-component refusal, path traversal, legacyNode digest verification) | `packages/distribution/rust/src/verify.rs`, `apps/fgos/tests/cli_tests.rs`, `test/rust-host/fgctl-stage.test.mjs` |
| Schema golden tests (full, minimal, forward-compat, invariant, V2 and the exactly-one-payload rule) | `packages/distribution/rust/tests/schema_golden.rs`, `packages/distribution/rust/tests/goldens/release-manifest-*.json` |
| Content payload digest and verification (hashing and stamp paths) | `packages/distribution/rust/src/verify.rs` (`content_payload_digest`, `verify_payload`), `apps/fgos/tests/cli_tests.rs` |

## 8. Combined native addon (additive V1)

`components.nativeAddon` is optional and omitted when absent (never synthesized as
`null`); historical payload identities remain unchanged. When present it contains:

```json
{"path":"libexec/native/fgos.node","digest":"<64 lowercase hex>","target":"linux-x64","napiVersion":8,"crateChecksums":{"napi@2.16.17":"<Cargo.lock checksum>","napi-derive@2.16.13":"<Cargo.lock checksum>","napi-build@2.2.4":"<Cargo.lock checksum>"}}
```

The path is a canonical, release-relative `.node` file and must occur in `files[]`
with the same digest (the file entry uses the usual `sha256:` prefix). Neither the
file nor any path component may be a symlink. The target is `linux-x64` or
`win32-x64` (Node platform spelling), matching the release's Linux/Windows x64
target. The ABI line is Node-API 8 for the combined Git + Event Store addon.
`crateChecksums` records exactly the three pinned napi toolchain packages and their
crates.io checksums from the producing build’s `Cargo.lock`. Staging/CI checks
equality there; later verifiers check exactly three named `name@semver` keys and
64-hex values, independent of their own build lockfile. Checksums attest declared build inputs; the binary digest authenticates
payload bytes. CI builds with `--locked`, audits crates with `cargo deny check`,
and compares the addon digest with a second independent build on the same target.
`git-wal-v1` is admitted on the registered Linux and Windows x64 targets: the
controller's C5 scan and fence placement exist on both (activation-binding.md
section 9). A linux-x64 release must carry the addon with `git-wal-v1`; a
windows-x64 release that claims `git-wal-v1` must carry it too
(`git-addon-missing` otherwise), and one that makes no claim remains
activatable. Targets with neither the scan nor the fence (macOS) refuse a claim
with `git-wal-unsupported-platform`.

Every staging and activation preflight verifies a present addon, including ABI,
target, checksum provenance and bytes. Absence remains accepted in this phase.
**M10 switch point:** the release carrying Git phase 05 makes the addon mandatory
for linux-x64 activation. That future switch must explicitly reject missing
`components.nativeAddon`; this additive step does not impose it on older releases.

The combined addon reports Git port/receipt/WAL and Event Store envelope contract
versions separately from package versions; the ABI doctor row checks each.

## 9. Shipped fgctl (additive V1)

`entries.fgctl` is optional and omitted when absent (never `null`), so the digest of
a release built before it is unchanged. When present it is the release-relative
path of the release's own `fgctl` binary (`<release>/bin/fgctl`, or
`<release>/bin/fgctl.exe` on a Windows target). It must be a canonical path (no `\`, no `:`, no empty, `.` or `..` segment) with
a matching `kind: "file"` entry in `files[]`; that entry's `digest` is the `fgctl`
digest. `ReleaseManifest::validate_invariants` refuses a manifest that breaks
this, at every manifest read. Staging and preflight verify the bytes like every
other `files[]` entry. `fgctl upgrade` installs this binary as the machine's
`fgctl` (activation-binding contract section 10; packaging spec RUL110 (a release ships its `fgctl` and `fgctl upgrade` installs it)).

## 10. Schema version 2: one content payload, no Node

A release that ships no Node package declares `schemaVersion: 2`. It differs from V1 in
three places and nowhere else:

| V1 | V2 |
| --- | --- |
| `components.legacyNode` (`root`, `entry`, `digest`) | `components.payload` (`root`, `digest`); there is no `entry`, because nothing in the payload is run |
| `components.nativeAddon` (optional) | absent; a manifest that carries it is refused |
| `requires.node` (optional) | absent; a manifest that carries it is refused. `requires` itself may be omitted |

```json
{
  "schemaVersion": 2,
  "components": {
    "payload": { "root": "share/fgos", "digest": "sha256:<64-hex>" }
  },
  "requires": { "git": ">=2.30.0" }
}
```

**Exactly one payload entry.** Every manifest carries exactly the payload entry its
version names: `components.legacyNode` in V1, `components.payload` in V2. A manifest with
none, with both, or with the other version's entry is refused at every manifest read
(`ReleaseManifest::payload`, called by `validate_invariants`). Code reaches the payload
only through that accessor, never through the version-specific fields.

**Payload digest.** `components.payload.root` is a release-relative directory (no
absolute path, no `..`, no symlink component; `.` means the whole release tree).
`components.payload.digest` is

```txt
"sha256:" + sha256(canonical-json([{ "path", "digest", "mode" } of every files[] row under root]))
```

with rows in canonical path order, `path` release-relative, and the same canonical JSON
as `artifactDigest` (`verify::content_payload_digest`). The file verifier proves each row
byte by byte, so the payload digest binds the entry to those rows without a second read
of the tree; `verify_payload` refuses a mismatch (`components.payload.digest mismatch`)
and a root that is not a directory, on both the hashing path and the stamp path.

**What follows from "no Node".** `fgctl` never asks the Node on PATH for its version, for
either version: a V1 release's `requires.node` is read but not checked, and activation
records `resolvedDependencies.node` only for a V1 release that declares it. Activation no
longer asks any release for the native addon (`require_git_addon` is retired). The host
has no Node lane: every verb is native, and a `fgos hook` kind it does not run is refused
by the host itself.

**Compatibility, both directions.**

- A reader that knows V2 still reads every V1 manifest unchanged, so `fgctl repair` and a
  rollback to an older activated release keep working. The V1 fields stay readable for as
  long as a V1 release can be the rollback target.
- An `fgctl` released before V2 requires `components.legacyNode` and cannot read a V2
  manifest: it stops with `json deserialization error: missing field \`legacyNode\`` and
  stages nothing. The repair is to install the new release's own `fgctl` with its install
  script first; the release notes of the first V2 release say so.
- A reader given a version it does not know refuses it by version before reading the
  shape: `schemaVersion is unsupported; expected 1 or 2 (a newer release needs a newer
  fgctl: install that release's fgctl with its install script first)`.

**Status.** The reader, the verifiers and the host accept V2 since 2026-12-15. The release
builder (`scripts/build-rust-distribution.mjs`) writes V2 since 2026-12-16: the two binaries
under `bin/` and the content payload under `share/fgos` (the files `package.json` declares),
with no Node code, no production dependencies and no native addon. V1 is read only so an
older release can still be activated by `fgctl repair` or a rollback.

## 11. Shipped fgosd, message-bus and the source commit

`entries.fgosd` is optional and omitted when absent (never `null`), so the digest of a
release built before it is unchanged. When present it is the release-relative path of the
machine daemon (`<release>/bin/fgosd`, or `<release>/bin/fgosd.exe` on a Windows target), under the path and
`files[]` rules of `entries.fgctl` (section 9), refused at every manifest read when
broken. The shipped binary is at most 5 MB. A reader without the field ignores the entry
name and reads the rest of the manifest, so an older `fgctl` can stage and activate the
release.

`entries.messageBus` is optional and omitted when absent, under the same rules: `<release>/bin/fgos-message-bus`
(`.exe` on a Windows target), the program `fgosd` keeps as a part. The door that installs `fgosd` installs it beside
`fgosd` (`docs/platform/message-bus/spec.md`, section 11).

The builder writes `sourceRevision` (the HEAD commit of the packaged checkout) and
`createdAt` (that commit's committer time, UTC). Both are omitted when the packaged
directory is not a git checkout. One commit therefore gives the same manifest on every
build of the same binaries. Both fields are part of `artifactDigest`, so each commit
gives a new release digest, even when no shipped byte changed.

## Retained Runtime Identity And Activation Source Detail

Retained source material — complete source units from `docs/architect/packaging-distribution/runtime-identity-and-activation.md` at `77830ba77eb05991d95b005919776ee6254e833b`. Source design, dated status and obligations are preserved here; this carriage does not certify current implementation. Relative links retain their destination.

## Canonical Release Tree Rules

This section is the single holder of the selected V1 ReleaseManifest design, including canonicalization. Implementation amendments elsewhere in this contract still qualify the retained design; carriage does not undo them.

#### 5. ReleaseManifest

The release manifest is the immutable statement of what an fgOS release
contains.

The canonical artifact digest is computed from this release tree manifest, not
from a `.zip`, `.tar.gz`, npm package archive, or transport wrapper. Archive
digests may still be recorded for download/integrity diagnostics, but they are
not runtime identity. Runtime identity must survive different compression
formats, package transports, and mirror locations.

The digest formula is:

```txt
fileDigest = sha256(file bytes as emitted by the release build)
artifactDigest = sha256(canonical-json(release tree manifest without artifactDigest))
```

The release build, not the installer, owns byte normalization. Install should
not rewrite line endings or file contents to make a digest pass.

Minimum fields:

```json
{
  "schemaVersion": 1,
  "artifactDigest": "sha256:...",
  "digestKind": "release-tree-manifest",
  "releaseVersion": "0.1.0",
  "sourceRevision": "...",
  "createdAt": "2026-09-04T00:00:00Z",
  "target": {
    "os": "linux",
    "arch": "x64",
    "libc": "glibc"
  },
  "entries": {
    "fgos": "bin/fgos",
    "fgosRunner": "bin/fgos-runner"
  },
  "components": {
    "legacyNode": {
      "root": "libexec/legacy-node",
      "entry": "bin/fgos.mjs",
      "digest": "sha256:..."
    },
    "runner": {
      "path": "bin/fgos-runner",
      "digest": "sha256:..."
    },
    "workshop": {
      "skillsDigest": "sha256:...",
      "agentsDigest": "sha256:...",
      "proseDigest": "sha256:..."
    }
  },
  "requires": {
    "node": ">=20 <23",
    "git": ">=2.39"
  },
  "adapter": {
    "protocolVersion": "1",
    "entry": "bin/fgos adapter",
    "capabilities": []
  },
  "stateSchemas": {
    "read": ["1"],
    "write": ["1"],
    "migrations": []
  },
  "files": []
}
```

`components.legacyNode` names a payload **root** plus an **entry** inside it, not a single file (proposed 2026-09-10 by the host-invocation stream, see [Legacy CLI Transition](../../host-invocation-routing/architecture/legacy-cli-transition.md) §2): the legacy payload is the whole Node package as `package.json` `files` defines it, staged with its source-relative layout intact so `bin/fgos.mjs` needs no import changes, and `bin/fgos-runner.mjs` lives in the same root. The Rust host resolves `join(activeReleasePath, root, entry)` and nothing else. A `dev:<rev>` source activation declares `root: "."`, `entry: "bin/fgos.mjs"`, `entries.fgos: "target/release/fgos"` — the same fields serve dogfood and a staged release. (removed in `6943966d04`)

##### Release Tree Canonicalization

V1 uses a logical release file tree, not raw filesystem metadata.

| Field / Rule | V1 Decision |
|---|---|
| Path root | All paths are relative to the release root. Absolute paths are invalid. |
| Path separator | Always `/`, including on Windows. |
| Path normalization | UTF-8 NFC normalization before ordering and digesting. |
| Path order | Lexicographic byte order after normalization. |
| Case collision | Refuse a release if two paths collide under case-insensitive comparison. |
| File digest | SHA-256 of exact release-build bytes. |
| Line endings | Included in file bytes. Build must normalize if needed; install must not rewrite. |
| Executable bit | Included as `mode`, at least `755` vs `644`. |
| Directory entries | Not hashed as separate entries; directories are inferred from file paths. |
| Symlink | Refused in V1. Add explicit `kind: "symlink"` later only with relative, non-escaping targets. |
| mtime / owner / group | Excluded from runtime identity. |
| Archive digest | Optional `transportDigest`; never the runtime identity. |

Each file entry should include an ownership class:

```json
{
  "path": "bin/fgos",
  "kind": "file",
  "digest": "sha256:...",
  "mode": "755",
  "class": "immutable-entry"
}
```

Initial classes:

| Class | Meaning |
|---|---|
| `immutable-entry` | Public executable entry included in the release. |
| `immutable-runtime` | Runtime implementation/provider file. |
| `immutable-workshop-source` | Canonical skills, agents, or prose shipped with the runtime. |
| `immutable-doc` | Shipped documentation/prose used by users or agents. |
| `metadata` | Manifest or metadata file that participates in release identity. |

Generated workspace projections are not recorded as release-tree files at
their projected workspace paths. The release manifest records their canonical
source material; `ProjectionLedger` records where that material was projected
inside the workspace.

`files` may eventually contain every immutable release file and digest. The
minimum useful fingerprint set is:

- public entry binaries;
- provider descriptors;
- active host entry at `<release>/bin/fgos` whether implemented by Node first or Rust
  later;
- legacy Node payload;
- runner;
- adapter metadata/entry;
- init/doctor registries;
- skills, agents, prose source;
- manifest files themselves.
