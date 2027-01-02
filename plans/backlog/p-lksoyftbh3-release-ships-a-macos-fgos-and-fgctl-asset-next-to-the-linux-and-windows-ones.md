---
id: p-lksoyftbh3
title: Release ships a macOS fgos and fgctl asset next to the Linux and Windows ones
status: proposed
area: release
workType: task
created: 2026-12-21
createdBy: agent:claude-54vz@fg-server2
---

# Why

The owner's goal is a release on GitHub for Linux, Windows and macOS. Release v0.2.0-rc.52 carries only Linux and Windows archives (fgos, fgctl, install scripts, SHA256SUMS). macOS CI is green and binds the gate but nothing builds, packages or publishes a macOS archive, so a macOS user cannot install from the release.

# Done when

A tagged release publishes fgos and fgctl archives for macOS (arm64, and x86_64 if the runner pool allows) with entries in SHA256SUMS; install.sh picks the macOS asset on Darwin; a release run on a candidate tag proves the archive installs and `fgos doctor` runs on a macOS runner.

# Notes

Found while closing the rc.52 release. Start from release.yml (the publish job builds the Linux and Windows assets) and the macOS cross-os job in ci.yml. GitHub macOS runners sometimes fail to start for capacity reasons (seen on the rc.52 release run); the release job needs a rerun path for that infra failure.

Earlier work (checked 2026-12-29): branch feat/macos-release-target on origin, commit 41dfa87207 (2026-12-17) plus follow-up 4f621d8ad9, adds the aarch64-apple-darwin row to the target tables, install.sh, the doctor row and an assets leg with a proof that stops before fgctl init. Not landed: its publish gate lets a failed macOS asset leg drop only the macOS files, while main now refuses the whole publish on any red job, and release.yml, the packaging spec and the gate test conflict. Choose that rule first; only a tag run can prove the leg, and an installed macOS release also needs p-w2y7uf2lso for writing git verbs.
