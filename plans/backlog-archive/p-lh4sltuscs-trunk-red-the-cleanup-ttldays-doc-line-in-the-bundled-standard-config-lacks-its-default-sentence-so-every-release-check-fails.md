---
id: p-lh4sltuscs
title: "Trunk red: the cleanup.ttlDays doc line in the bundled standard config lacks its Default sentence, so every release check fails"
status: done
statusC: done
area: config
workType: bug
created: 2026-12-25
createdBy: supervisor:fgos-uxgx@fg-server2
---

# Why

Commit 2f2ea1bf2d rewrote the doc line of cleanup.ttlDays in core/config-standard/cleanup.yaml by hand and left out the closing sentence 'Default: 7.' that the schema render adds. The test every_doc_line_in_a_bundled_standard_file_is_the_render_of_its_schema_node in packages/config/rust/tests/registry_defaults.rs fails on it, so release run c-2643413-1798202706646 ended checks-failed on 2026-12-25 at 20:16 (+07). No release can be made until it is fixed; the mailbox delivery fixes (1c598cf863) wait for one.

# Done when

The doc line of cleanup.ttlDays in core/config-standard/cleanup.yaml equals the render of its schema node, and every test in packages/config/rust/tests/registry_defaults.rs passes unchanged.

# Notes

One line: append ' Default: 7.' to the @fgos:doc comment above ttlDays in core/config-standard/cleanup.yaml. The committed .fgos/config.yaml already carries the sentence. After it lands, run fgos release run again.
