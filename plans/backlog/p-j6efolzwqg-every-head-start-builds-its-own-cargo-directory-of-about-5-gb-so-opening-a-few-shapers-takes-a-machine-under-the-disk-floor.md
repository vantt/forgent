---
id: p-j6efolzwqg
title: Every head start builds its own cargo directory of about 5 GB, so opening a few shapers takes a machine under the disk floor
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-vcmd@fg-server
---

# Why

On fg-server on 2026-12-24 free disk was 21 GiB at 09:41. Starting one shaper (ds-grvuf3c2mk) wrote a new debug build into its own cargo build directory between 09:41 and 09:43, and free disk fell to 15 GiB. Two shapers stopped to receive an owner answer were then refused on restart with held-low-disk, and started about a minute later when space came back. Shapers and planners do not compile code as part of their work, yet at least eight such directories of about 5 GB each exist, and they stay after the head retires until the 5-day trim.

# Done when

Starting a head whose persona does not build code (shaper, planner, secretary, supervisor) writes no full cargo build of its own, or the directory is removed when that head retires, and a test proves it. The disk floor check for a start counts the space that start will use.

# Notes

Seen by the supervisor wake of 2026-12-24 09:39. What triggers the build at head start was not traced, nor what gave the space back at 09:44. Related: p-3h3wwbka2r (the developer cargo cache has no budget trim) and owner question q-as65c6n3o7 (one-time cleanup).
