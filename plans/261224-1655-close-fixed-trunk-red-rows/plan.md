---
contract: plan-v1
title: "Close the trunk-red rows that no longer fail"
lane: fast
status: done
blockedBy: []
source:
  - p-2gepw5ndww
  - p-33a7ad4wrk
  - p-4k7nx6y7yu
  - p-6g4ooxy2yq
  - p-6hf2iirsx5
  - p-smpjat452m
  - p-uckp5nct43
  - p-elyifnn2my
  - p-zzbn4x6idg
  - p-fasmjr6vos
  - p-fx4b5judsa
  - p-gi4nvg63nf
  - p-omkvnnclad
  - p-qgb3hetbef
  - p-zay2fvvqi4
  - p-asil2r35e4
  - p-6vo5qjaaks
  - p-c7joj4gc6v
  - p-n7d7akmonw
  - p-w4xzcbssv4
  - p-ef3z4balgk
  - p-ehlf7hjj27
  - p-5hfbb6fdwk
  - p-ubm2sm2w6d
  - p-o6vzj27iuv
  - p-tihkmihglu
  - p-yzjvdsi733
  - p-zfn2pn7s2c
  - p-2bs36vzzlc
footprint:
  - plans/261224-1655-close-fixed-trunk-red-rows/**
created: 2026-12-24
---

# Close the trunk-red rows that no longer fail

## Outcome

29 open rows report a red test or a blocked release that no longer happens. This plan records the evidence for each and closes them. It changes no code.

Checked on 2026-12-24 against `origin/main` `0f1a14a125`, by local runs in a detached worktree and by the CI runs named below. The owner approved closing them in the session of 2026-12-24.

## Evidence

| Row | Evidence |
|---|---|
| p-2gepw5ndww | `cargo fmt --all --check` exits 0. |
| p-33a7ad4wrk | doc-health and one-door pass locally. |
| p-4k7nx6y7yu | All 5 Linux Node shards green on `5396002b31` (CI run 51529985139). |
| p-6g4ooxy2yq | `architecture.test.mjs` passes. |
| p-6hf2iirsx5 | `instruction-projections.test.mjs` passes. |
| p-smpjat452m | `instruction-projections.test.mjs` passes. |
| p-uckp5nct43 | `instruction-projections.test.mjs` passes. |
| p-elyifnn2my | The door-row test and the sync custody test pass. |
| p-zzbn4x6idg | Door and census tests pass; the row records a release at `9b97e7c38b`. |
| p-fasmjr6vos | `skill-wrappers.test.mjs` passes. |
| p-fx4b5judsa | Doc-anchor and retired-decision tests pass; CI shards green. |
| p-gi4nvg63nf | The whole `fgos` and `fgos-work-item` suites pass. |
| p-omkvnnclad | The manifest test passes; the verb was retired in `318337fded`. |
| p-qgb3hetbef | doc-health passes (`f66a6cf656`). |
| p-zay2fvvqi4 | The convention conformance test passes. |
| p-asil2r35e4 | `agent-wiring.test.mjs` passes (`1a9de7e5c9`). |
| p-6vo5qjaaks | macOS job green in CI run 51477775395. |
| p-c7joj4gc6v | Windows `cargo test` green in CI (`1853c8389c`). |
| p-n7d7akmonw | Windows asset job green (`1853c8389c`). |
| p-w4xzcbssv4 | CI run 51529985291 green, including the ubuntu-22.04 assets check. |
| p-ef3z4balgk | rc.48, rc.49, rc.52 and rc.53 are on GitHub releases. |
| p-ehlf7hjj27 | rc.52 release run 50890181702 green. The rc.53 run is red at `publish` for a different cause (no macOS runner). |
| p-5hfbb6fdwk | The test uses `install_script` (`identity.rs:835`) and passes. |
| p-ubm2sm2w6d | The test uses `install_script`; 15 of 15 runs pass. |
| p-o6vzj27iuv | Fixed by `c2f53aece8`; the test passes. |
| p-tihkmihglu | Fixed by `f9e70d6a3d`, which re-scans a process with an empty argv. |
| p-yzjvdsi733 | Fixed by `d73296b92b`; passes with `config.yaml` removed from the worktree. |
| p-zfn2pn7s2c | Fixed by `c5b24acd76`; 53 of 53 pass with `rules.json` removed. |
| p-2bs36vzzlc | The test finds the entry by path and polls; Windows `cargo test` green. |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Record the evidence and close the rows | - | `plans/261224-1655-close-fixed-trunk-red-rows/**` | 1 | done |

## Not closed here

`p-jt3zm5q5r6` passes outside the sandbox, but the row says it may fail only inside one and that was not checked. Rows still red, rows that fail only under load and the one unverified row stay open.
