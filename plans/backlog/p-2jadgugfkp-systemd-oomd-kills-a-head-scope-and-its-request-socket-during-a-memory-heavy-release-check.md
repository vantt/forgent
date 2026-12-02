---
id: p-2jadgugfkp
title: systemd-oomd kills a head scope and its request socket during a memory-heavy release check
status: proposed
priority: P1
area: runner
created: 2026-12-02
createdBy: supervisor:fgos-2bei@fg-server2
---

# Why

On 2026-12-02 23:41 systemd-oomd killed the 1740 lead head scope at a 16G peak during fgos release check; the head request socket died with it, every fgos verb answered request-socket-unavailable, gate ticket c-32314 was orphaned at running, and the lead could not record its findings. OOMPolicy=continue only covers the kernel OOM killer.

# Done when

A memory-heavy release check run from a head cannot take that head request socket down (gate runs outside the head scope or oomd policy excludes it), and an orphaned gate ticket is reaped automatically.

# Notes

Found by the lead of plan 261202-1740 (ops blockers); weakens its criterion 1. Head scope unit was fgos-run-cmd_1796226826651_0f081065.scope.
