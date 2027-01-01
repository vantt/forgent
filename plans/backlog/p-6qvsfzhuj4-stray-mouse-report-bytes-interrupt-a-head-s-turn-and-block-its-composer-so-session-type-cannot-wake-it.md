---
id: p-6qvsfzhuj4
title: Stray mouse-report bytes interrupt a head's turn and block its composer, so session type cannot wake it
status: proposed
area: supervision
workType: task
created: 2026-12-31
createdBy: supervisor:fgos-jp2w@fg-server
---

# Why

On 2026-12-31 two live leads on fg-server held mouse-report bytes in their composer (<35;77;5MO and <35;182;31M). One of them had its turn interrupted at the same moment and then sat idle: fgos session type answered composer-not-empty, so the supervisor could only stop and restart it.

# Done when

The source of the stray bytes is proven, and either they no longer reach a head's composer or fgos session type can clear a composer that holds only mouse-report bytes; a test covers the chosen fix.

# Notes

Likely cause, not proven: an SGR mouse report was split, its ESC byte interrupted the turn and the rest was typed as text. Friction signature: stray-mouse-bytes-interrupt-head-and-block-composer.
