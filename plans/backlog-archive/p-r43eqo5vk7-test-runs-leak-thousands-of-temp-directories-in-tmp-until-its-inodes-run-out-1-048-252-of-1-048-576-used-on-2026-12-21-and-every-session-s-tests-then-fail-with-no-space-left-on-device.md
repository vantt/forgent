---
id: p-r43eqo5vk7
title: Test runs leak thousands of temp directories in /tmp until its inodes run out (1,048,252 of 1,048,576 used on 2026-12-21) and every session's tests then fail with No space left on device
status: done
statusC: done
area: process
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

On 2026-12-21 /tmp (tmpfs, 16 GB, 38 percent of bytes used) had 100 percent of its inodes used. About 51,900 top-level entries are named fgos-coding-verify-, fgos-identity-directory-, fgos_doctor_state_ and _home_, fgos-outside-text-, fgos-context-engine-, fgos-coding-verbs-, fgos-identity-mint-world-. The result: fgos-git publication test failed StorageFull on clean main, and a host-aware-claims run lost driving_definitions and pack_release. Nobody cleans these and no session owns them.

# Done when

Each test that creates a directory under the system temp dir removes it when it ends, including when it fails; a sweep over a full cargo and npm run leaves no fgos- entry behind; the leaked directories on this machine are removed through one named door after the owner agrees.

# Notes

Counts by name prefix were read without deleting anything. The owner decides whether and how the existing directories are removed (they belong to finished test runs of several sessions).
