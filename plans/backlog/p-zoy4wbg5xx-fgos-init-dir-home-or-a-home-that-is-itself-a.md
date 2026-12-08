---
id: p-zoy4wbg5xx
title: "`fgos init --dir $HOME`, or a HOME that is itself a Git repository, creates `$HOME/.fgos` (init, priority low; needs the owner's decision)"
status: done
priority: P3
area: packaging-distribution
created: 2026-11-21
---

# Why

The base release does the same; it pairs with the S4 close's refusal of `/`, `$HOME` and their ancestors in `fgos uninstall`.

# Done when

`fgos init` either refuses `$HOME` and `/` as a project root (a precondition refusal, exit 2, as `uninstall` does) or the behaviour is stated and tested as intended.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

2026-12-08: done on the integration branch `stabilize-install-and-other-projects/w1` in 2e5d211fc7 and 6da15314ed: `fgos init` refuses `$HOME`, `/` and their ancestors as a precondition, through the one `refuse_broad_root` in `apps/fgos/src/wiring/broad_root.rs` that `fgos uninstall` shares.
