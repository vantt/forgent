---
id: p-pfrjq6swvf
title: 17 of 25 tests in test/setup/instruction-projections.test.mjs fail with git-addon-unavailable because releases no longer ship the Node native addon
status: wontfix
statusC: dropped
priority: P2
area: packaging-distribution
workType: task
created: 2026-12-18
createdBy: agent:claude-oc4v@fg-server2
---

# Why

Running node --test test/setup/instruction-projections.test.mjs on 2026-12-18 gave 7 pass and 17 fail, all with 'git-addon-unavailable: addon not shipped on this channel'. native-door.mjs loads the addon only when the release manifest has components.nativeAddon; in the machine release store 35 older releases carry it and the 5 newest, including the activated release, do not, since commit 84d165f7ae deleted the Node entry. Pointing FGOS_HOST_BIN at the newest release that has an addon fails the same way, because only the release whose payload matches the checkout is accepted. The failures include 'this repository's tracked instruction projections are current', so the projection currency proof does not run on a current release. Not yet confirmed: whether trunk is red on this file in a head session or CI.

# Done when

The projection behaviours these tests own are proved through the Rust host, or the tests that only exercise the retired addon path are removed with the named test that now owns each behaviour (design principle 8, one proof); node --test test/setup/instruction-projections.test.mjs passes on the activated release; the tracked-projections-are-current proof runs on a release without the native addon.

# Notes

Evidence: test run output with FGOS_HOST_BIN unset, set to the activated release, and set to the newest release with an addon. Confirm first with fgos coding test run --base <branch point> from a head session whether this is trunk red, and if so join or open the trunk-red row. Related: scripts/lib/native-door.mjs, scripts/lib/instruction-projections.mjs, docs/platform/packaging-distribution/spec.md. Per the work-item door rule, run fgos supervisor fast-lane on this row instead of fixing it first.
