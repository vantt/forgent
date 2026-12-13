---
id: p-uqbyq765fd
title: Redesign executors.agy-herdr's completion-detection to use agy's real interactive mode…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Redesign executors.agy-herdr's completion-detection to use agy's real interactive mode (-i/--prompt-interactive) instead of headless -p, so the herdr pane shows agy's real rich TUI (banner, live spinner, box-drawn UI) instead of a plain -p text dump, while still giving herdrSpawnAdapter a correct, deterministic exit code and auto-close -- via an adapter-driven two-phase completion sequence: (1) type 'agy -i {prompt}' directly into the pane (no disposable sh/bash script wrapper at all for this path -- the prompt goes straight to agy as its real initial interactive turn), (2) adapter polls the pane's own live text for a genuine 'model has stopped generating' signal, (3) once detected, adapter sends a SECOND herdr pane run typing '/exit' into the same pane, waits for the shell prompt to return, then sends a THIRD herdr pane run typing an echo of a sentinel plus the real exit status to capture agy's real process exit code, (4) parses that sentinel, closes the pane, returns {status, stdout} exactly like the current sentinel-based path.

Context already researched and empirically verified LIVE this session (not guessed):
- agy's own help output confirms -i / --prompt-interactive: "Run an initial prompt interactively and continue the session" -- real flag, already installed (agy 1.1.21).
- Live-tested "agy -i <prompt>" in a real herdr pane: shows a genuinely rich interactive TUI (banner, model info, live spinner "Generating..."/"Working...", box-drawn accept-edits status bar, "? for shortcuts" idle indicator) -- confirmed via herdr pane read polling every 1s during a real long-running prompt (multi-second essay generation), content visibly changing between polls (real live activity, not a frozen buffer).
- Live-tested that the agy process under -i NEVER exits on its own after answering (confirmed via a process listing showing the process still alive, CPU-active, sitting at its own "? for shortcuts" interactive prompt) -- this is why the CURRENT executors.agy-herdr config (tsk-5jl/tsk-2ii) deliberately kept -p, not -i: -p gives a real exit code the existing sentinel mechanism needs, at the cost of a plainer, non-interactive-looking pane (though -p's own output DOES stream live too, separately confirmed).
- Live-tested asking agy (via prompt text) to "run /exit" itself: agy explicitly REFUSES/explains it cannot -- real captured output: "As an AI assistant, I cannot directly execute slash commands such as /exit. You can type /exit in your chat interface to trigger it." -- confirms slash commands are UI-input-layer only, never something the model can trigger via its own text output. This rules out any "tell the agent to self-exit" prompt-engineering approach entirely.
- Live-tested the adapter-driven alternative instead (an EXTERNAL pane-run typing /exit into the pane from the herdr side, not the model): after the model finished responding (confirmed idle via the status bar), a follow-up pane-run command typing /exit made the agy process genuinely terminate (confirmed gone via a process listing), pane showed a "Resume with -c" hint and returned to a plain shell prompt. A further pane-run command echoing the shell's own exit status captured the real value 0, proving the shell's own status variable after /exit genuinely reflects agy's real process exit code, retrievable exactly like any other subprocess.
- Live-tested (and found a REAL bug to design around, not just a theoretical risk) that naive completion-detection by grepping the pane's raw text for a literal token (e.g. [DONE]) is UNRELIABLE the same way the ORIGINAL (pre-tsk-5jl) herdr-spawn sentinel design already learned the hard way: a prompt like "Print exactly this token when finished: [DONE]" gets ECHOED into the pane by the interactive UI itself, and a naive first-match grep found that echoed occurrence instantly, while the model was still visibly "Generating..." -- a genuine false positive, live-reproduced, not hypothetical. The real completion only showed up as the SECOND occurrence of the token, roughly 4 seconds later, correlating with the status bar changing from "esc to cancel"/"Generating..."/"Working..." to the idle "? for shortcuts" indicator. A subsequent research round (this item's own RESEARCH.md, discovery stage) found a much better real signal: herdr pane list/get exposes a structured "agent_status" field ("working" -> "idle") for the pane's detected foreground agent process, confirmed live -- any real implementation of this item MUST anchor on that structured field, never a first-occurrence token match or raw-text UI parsing, or it will reproduce the exact echo-pollution bug tsk-5jl's own iron-law-evidence.md already documents fixing once for the -p path.

Scope: executors.agy-herdr only (agy's own real slash-command/UI behavior is what was verified). Do NOT assume this generalizes to executors.claude-herdr/pi-herdr/codex-herdr without separately verifying each CLI's own interactive-mode flag, its own idle-state signal, and whether it also accepts an externally-typed exit-equivalent -- those are different CLIs with no verified interactive-mode behavior yet, out of scope for this item.

Required outcome: a real, live-tested (not mocked-only) proof that dispatching a real work item through the redesigned executors.agy-herdr shows the rich interactive TUI live in the pane, the pane auto-closes when genuinely done, and the adapter returns the correct real exit code and stdout -- same bar tsk-5jl's own required live proof already set. Preserve herdrSpawnAdapter's existing {status, stdout, paneId} return contract for every OTHER executor (claude-herdr/pi-herdr/codex-herdr/any future one) that does not opt into this new interactive completion-detection path -- this is a new, additional detection mode selected by config, never a replacement of the existing sentinel-based default.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-10j
old status: blocked
kind: feature
deps: none
refs: none
