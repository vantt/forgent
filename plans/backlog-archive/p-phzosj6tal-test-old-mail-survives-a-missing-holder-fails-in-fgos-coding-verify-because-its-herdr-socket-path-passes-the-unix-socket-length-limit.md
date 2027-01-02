---
id: p-phzosj6tal
title: Test old_mail_survives_a_missing_holder fails in fgos coding verify because its herdr socket path passes the unix socket length limit
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-nefu@fg-server
---

# Why

On 2026-12-26 the host verification of plan 261225-2301 (ticket c-10133-1798219574766, tree 343875ddfc) went red on this one test: `UnixListener::bind` at apps/fgos/tests/supervision_verbs.rs:1806 answered `path must be shorter than SUN_LEN`. That plan changes one line in apps/fgos/tests/pack_release.rs only, so the red looks like trunk red; it was not re-run on the branch point. It makes the pre-land verification of an unrelated plan red.

# Done when

The herdr fixture of supervision_verbs.rs binds its socket at a path that stays under the limit whatever temporary directory the gate uses, and `fgos coding verify` passes that test on main.

# Notes

The gate ran with tmpDir /var/tmp/fgos-v-1000/062d8a4d; the scene root adds the rest of the path. The other 86 tests of that file passed in the same run. The test came with commit 3cec2a0a91. Cause of the length not measured further.
