---
id: p-yi63xsazox
title: "Live proof of the on-demand observer on the activated release: one watch from opening to report, and a wake on a second CLI"
status: proposed
area: workflow
workType: task
discoveredFrom: p-xtoff5w3za
notBefore: 2027-01-03T02:15:00Z
waitingOn: owner:supervisor
created: 2026-12-30
createdBy: lead:fgos-a5kw@fg-server
---

# Why

Plan 261229-1144-on-demand-observer landed as 3596d69c6e. Its criterion 9 can only be proven on an activated release with the clock row in this project's config, and criterion 10 is read from the same watch.

# Done when

(1) One real watch goes from opening to a landed report, with the session stopped once on the way and the same ledger continued, and one grave matter shown on the owner's screen. (2) A CLI other than Claude Code is woken at least two ticks in a row. (3) The tokens and the number of wakes are written down, or that they could not be read.

# Notes

Before it: the release carries 3596d69c6e, and the owner has run the two config commands of plan.md, Host steps, outside a sandbox (they were still open at close). Look at the main checkout first: on 2026-12-30 its uncommitted .fgos/config.yaml dropped mailbox.remote.bodyRef: true, and landing that file would carry the drop along; and check that the patch's scheduler.jobs list still holds every row of main.
Procedure: (a) `fgos scheduler jobs --json` lists observer-clock at 900 s. (b) `fgos session start observer --name forgent`, a scope and an end; let it be woken twice; stop it once in the middle (`fgos session stop observer --name forgent --reason "live proof"`) and start it again: the same ledger goes on; let it end by itself and land its report. Watch that the seat on the pane that never asks does not stall. (c) The grave matter: a real one if it comes; else the scope names beforehand one harmless event that counts as grave. (d) The other CLI: two wakes in a row on a Codex or pi seat; when the first watch sat on Claude Code, a plain session outside a sandbox does this in a scratch project whose runner.personas.observer.prefer names only that CLI and which has the clock row. This project's config is not touched. The Codex pane still asks for permission.
The due instant is provisional: the rule is 24 hours after the activation; move it when the release is later.

Supervisor, 2027-01-02 17:20 +07:00, fg-server. Parts 1 and 3 have evidence in plans/reports/observer-270102-1305-watch-forgent.md (main e6ee88f430): one watch from 13:05 to 17:00 landed its report; it was stopped and started once (06:54:34Z, 06:54:36Z) and went on in the same ledger; the matters it counted as grave were shown on its screen; 31 clock wakes and 2 restarts; tokens could not be read. Part 2 (a CLI other than Claude Code woken two ticks in a row) has no result: asked of lead:SUPERVISOR on fg-server2 in mail 78eb1a5d87d99213, no answer seen. The row stays open for part 2 only.
