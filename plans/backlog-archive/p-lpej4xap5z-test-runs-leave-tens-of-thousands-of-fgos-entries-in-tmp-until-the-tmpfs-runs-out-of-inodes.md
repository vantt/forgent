---
id: p-lpej4xap5z
title: Test runs leave tens of thousands of fgos* entries in /tmp until the tmpfs runs out of inodes
status: wontfix
statusC: dropped
area: process
workType: bug
mergedInto: p-27whxsqinh
created: 2026-12-24
createdBy: agent:claude-66w2@fg-server2
---

# Why

On 2026-12-24 the /tmp tmpfs of this machine reached 100% of its inodes (1,045,173 of 1,048,576 used, with 19 GB of bytes still free) while `cargo test -p fgos-git` ran. A fixture test failed with `No space left on device` (ENOSPC). Most entries at the top of /tmp were named fgos*: more than 27,000, plus several thousand more under fgos-sup, fgos-tc, fgos-gt and fgos-ca prefixes. A later measurement read 59% of inodes. Byte-based `df -h` showed only 21%, so the exhaustion is easy to miss.

# Done when

A full test run leaves no fixture directory of its own behind in the temp directory, also when a test fails; the leaking fixtures are named with their owning tests; after repeated full runs the /tmp inode use stays under a stated budget.

# Notes

Which tests leak the entries, and why the use later fell to 59%, was not traced. Nothing under /tmp was deleted by hand. Related but different: p-e2cj4h32jl (tests fail on a full /tmp, about bytes), p-7svdtjfsij (a confined head's private tmpfs fills RAM). Goal p-o63guh5vrp names inode exhaustion in its done-when.
