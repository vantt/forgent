---
id: p-hegep72cd2
title: fgos session type answers unknown nothing was typed on every claude head pane again (regression of p-ljatpf2sfr)
status: done
priority: P1
area: session-host
created: 2026-12-07
createdBy: supervisor:fgos-pv2y@fg-server2
---

# Why

On 2026-12-07 09:08-09:10Z the supervisor's session type into two idle lead panes (claude-b7ye, claude-l55q, Claude CLI 2.1.337) failed four times with code unknown, detail 'nothing was typed', while the composer was empty; mailbox --wake also reported version-not-tested and could not nudge. The only way left to unstick an idle lead was session stop then start, which throws away its context. p-ljatpf2sfr (CLI 2.1.333) is marked done, so the fix did not hold for the next CLI version.

# Done when

session type into an idle claude head pane on the installed CLI version submits the line and answers submitted, and an unsupported CLI version yields a named refusal code instead of unknown; covered by the owning session-type proof.

# Notes

Evidence: supervisor wake 2026-12-07 ~09:10Z, roles head:lead-forgent-261205-1653-stabil-262cf and -16119. Related: p-ljatpf2sfr, p-cdsvrsfnui.

2026-12-12, plan 261207-1719-speed-stability-umbrella: ae0a0bdf5f and a80a431bc3: claude 2.1.337 typed from a recorded frame; an untested version answers untested-cli-version; landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
