---
id: p-tumh6qponp
title: Reusing a finished worker pane types the next command into a live claude session instead of a
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Reusing a finished worker pane types the next command into a live claude session instead of a shell, and the operation tab has no recovery path. Review findings in herdr-plugin after tsk-2sj, distinct from the launch-guard cluster. (1) herdr pane run is send-text plus Enter, so it types into whatever process holds the pane. Since tsk-1zq dropped --autoClose nothing ends a finished worker session: close.sh only runs on the explicit autoClose branch, and claude with an initial prompt stays interactive in a TTY after it finishes. So a reused pane's foreground process is an idle claude REPL and the reuse arrives as a chat message rather than a command. The sharpest case is an item parked at awaiting-human, which frees the logical slot by design, while the operator is looking elsewhere so the pane is not focused: that parked session gets prompt-injected. The closing report landing on the item removed the data-loss half of this but not the injection half. Needs one live check to close: finish a worker in a workers tab pane, then herdr pane run that pane with a trivial echo and see whether it lands in a shell or in the old session. (2) next_split_target requires an exactly full-height pane, so an fg:operation tab a person happened to split top and bottom has none, the split fails, operation_panes stays None and all three admin loops silently never launch, leaving one last_error line that the next tick overwrites. ensure_operation_tab also runs only from main, so a loop pane closed later leaves launch calls firing at a dead pane id until the cockpit restarts. (3) fetch_worker_slots has no timeout: a blocking Command::output on the single-threaded UI loop means a hung node freezes the whole cockpit, which is the one failure mode the otherwise careful fail-open handling does not cover. (4) operation_tab_error unconditionally overwrites cockpit_error at main.rs:66-71 so only one startup error is ever visible. (5) The same config section is read twice per tick by two independent readers, settings::read_settings and read_herdr_orchestrator_toggles, and the OrchestratorSettings auto_merge, auto_retro and auto_cleanup fields are dead - a drift trap. (6) app.rs:97-99 hardcodes the clarify, discovery and exploring stage list and claims to mirror CANDIDATE_STAGES in discover-pool.mjs, a constant that no longer exists since the pool now asks discoverableStages per domain; it matches coding today and drifts for any domain whose entry stage is named differently.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1nih
old status: todo
kind: bug
deps: tsk-40g
refs: none
