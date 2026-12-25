---
id: ds-uuipyoo5yv
title: "Discovery: A fresh clone of an fgOS project activates with a plain `fgctl init`: the pin names a downloadable release, and init writes the machine-local .fgos ignore rules"
status: open
source:
  - p-3mncwkvnda
created: 2026-12-25
case: wf-run-1798165510224-faa73941
---

# Discovery: A fresh clone of an fgOS project activates with a plain `fgctl init`: the pin names a downloadable release, and init writes the machine-local .fgos ignore rules

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A pin that records releaseVersion is already downloaded by a plain `fgctl init` on a machine that has not staged it, and a test covers that. A pin written from a local or URL source has a null releaseVersion and cannot be fetched. `fgctl init` writes no ignore rules; that half needs no owner decision.

**Open: the missing point**

> Owner decision, as the item states: is the existing `projectRuntime.releaseVersion` tag (recorded on download, downloaded by plain init) the accepted way for a pin to name a downloadable release, and what should apply to a pin with no tag (written from a local or URL source)? Options: (a, recommended) accept the existing mechanism, keep tagless pins needing --from, FGCTL_FROM or FGCTL_VERSION, and finish with a clone-download proof plus the ignore rules; (b) also make tagless pins downloadable, for example by having init or upgrade from a local or URL source record a tag or URL, which changes the pin contract. The spec's decision history (2026-10-12) already describes (a), but the 2026-12-09 closing report still lists the question as open for the owner.

**Evidence**

> packages/distribution/rust/src/init.rs:1061-1090 - with no explicit source, a pin that has a tag and an unstaged digest downloads that tag; a tagless pin falls to init_workspace
> packages/distribution/rust/src/init.rs:1274-1287 - an unstaged digest with no --from is refused because a digest names no download
> packages/distribution/rust/src/init.rs:1649-1664 - init writes a new pin with release_version taken only from the download tag, so a local source leaves it null
> test/rust-host/fgctl-upgrade.test.mjs:709-723 - a teammate with an empty store runs plain `fgctl init` and downloads the pinned tag
> docs/platform/packaging-distribution/contracts/distribution-pin.md:63 - releaseVersion contract: optional tag; absent means a digest-only pin that needs an explicit source
> docs/platform/packaging-distribution/spec.md:860 - 'The pin records the tag' rule, including digest-only behaviour
> docs/platform/packaging-distribution/spec.md:960 - decision history 2026-10-12: the pin records the tag so a pinned workspace downloads it
> .fgos/distribution.json:6 - this repository's pin already names v0.2.0-rc.53
> plans/261205-1709-stabilize-install-and-other-projects/reports/closing-report.md:60-62 - the pin question is listed as needing an owner decision
> plans/261205-1709-stabilize-install-and-other-projects/reports/closing-report.md:71-73 - init writes no ignore rules; the clone test supplies its own .gitignore
> test/rust-host/fgctl-init.test.mjs:434-478 - the clone test supplies the ignore entries and activates with --from

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A fresh clone of an fgOS project activates with a plain `fgctl init`: the pin names a downloadable release, and init writes the machine-local .fgos ignore rules
> 
> 
> # Why
> 
> A fresh clone carries a pin whose releaseVersion is not staged on the new machine, so a plain `fgctl init` cannot activate it; `test/rust-host/fgctl-init.test.mjs` activates a clone only with `fgctl init --from <staged release>`. Also, `fgctl init` writes no ignore rules for machine-local `.fgos` paths (`.fgos/runtime/`, `.fgos/installation/`, `.fgos/*.lock`), so a project that commits right after init tracks them and carries its activation into clones.
> 
> # Done when
> 
> A fresh clone activates with `fgctl init` without `--from` (the pin names a release the machine can download), proven by the clone test; a new project's init writes the machine-local `.fgos` ignore rules. How the pin names a downloadable release is an owner decision.
> 
> # Notes
> 
> Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-7lbid77g4g that is still open.

**Open point**

> Owner decision, as the item states: is the existing `projectRuntime.releaseVersion` tag (recorded on download, downloaded by plain init) the accepted way for a pin to name a downloadable release, and what should apply to a pin with no tag (written from a local or URL source)? Options: (a, recommended) accept the existing mechanism, keep tagless pins needing --from, FGCTL_FROM or FGCTL_VERSION, and finish with a clone-download proof plus the ignore rules; (b) also make tagless pins downloadable, for example by having init or upgrade from a local or URL source record a tag or URL, which changes the pin contract. The spec's decision history (2026-10-12) already describes (a), but the 2026-12-09 closing report still lists the question as open for the owner.

Source: p-3mncwkvnda
