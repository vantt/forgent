---
id: p-zbv4rdykvd
title: Retire three Node tests whose behaviour a Rust test already owns
status: done
statusC: done
priority: P3
area: packaging-distribution
workType: task
dependsOn:
  - p-a3pwwllx27
parent: p-tjt3be7edz
created: 2026-12-18
createdBy: agent:claude-oc4v@fg-server2
---

# Why

The measurement (plans/261218-2258-fast-p-e3sxm4rlv5/reports/lead-261218-2309-node-cli-tests-rust-duplicate-measurement.md) found three Node test files whose every behaviour is owned by a Rust test or is gone: test/cli/dispatch-operability.test.mjs (owned by apps/fgos/src/help.rs::the_whole_list_names_every_live_verb_with_its_effect_label), test/event-store/canonical-vectors.test.mjs (owned by packages/canonical-json/rust/src/lib.rs::tests::shared_vectors) and test/rust-host/verb-parity.test.mjs (dead: test/rust-host/parity-cases/ does not exist, so it registers no test). Design principle 8 retires a proof whose behaviour another named test owns or is gone. The measurement itself over-claimed duplicates on its first pass (3 of 6 DUP verdicts were lowered after a side-by-side read), so each pair must be read again before deleting.

# Done when

The three files are deleted; the commit names the Rust test that now owns each behaviour; before deleting, each pair was read side by side and any assertion the Rust test does not make is listed, with the file kept if one exists. For canonical-vectors, the lost JavaScript rawInput normalisation path is noted as addon wiring and out of scope. npm test -- on the touched directories and fgos coding test run --base <branch point> show no new red.

# Notes

Small enough for fgos supervisor fast-lane. Follow-up of p-e3sxm4rlv5, part of the move tracked in p-tjt3be7edz.
