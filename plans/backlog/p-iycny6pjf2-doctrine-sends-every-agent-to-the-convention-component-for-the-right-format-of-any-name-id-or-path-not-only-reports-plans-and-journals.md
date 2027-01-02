---
id: p-iycny6pjf2
title: Doctrine sends every agent to the convention component for the right format of any name, id or path, not only reports, plans and journals
status: proposed
area: convention
workType: task
created: 2026-12-29
createdBy: lead:fgos-nvvb@fg-server2
---

# Why

The owner asked on 2026-12-29 that the doctrine guide agents to use the convention module to know the right format. Read the same day: the always-loaded unit core/instructions/convention-paths.md names only report, plan and journal names and paths. The component holds more: placement rules for some fifty kinds (discussion, backlog item, spec, decision, contract, root file and others) and character rules for ids such as work item, backlog row, head name, lane and workflow (packages/convention/contracts/convention.rules.v1.json, `rules` and `identifiers`). An agent that writes one of those has no line telling it to ask `fgos convention`, so it guesses or copies a shape it has seen. A related case, about addresses rather than file names: a discussion has a short address (`discussion:ds-<id>`) and a long one (with the topic); a claim release compared the version of one form only and deleted a new claim, found by a host test in plan 261226-1826-allocator-ledger-and-board.

# Done when

- The doctrine unit teaches one habit: before writing or judging a name, id or path, run `fgos convention --help` and use the call it names. It does not copy the list of kinds or formats, so it cannot go stale (direction of the owner, 2026-12-29).
- That help is enough on its own: it names every kind the component answers, what each needs, one example each, and who answers what it does not (ids are minted by `fgos identity mint`).
- The rendered AGENTS.md block is regenerated from that unit, and skills that spell out a format by hand point to the help instead.

# Notes

Start from core/instructions/convention-paths.md and extend it; no second unit. Related: p-aq3eeqr7wp (the backlog kind of `fgos convention name` answers invalid-kind, and consumers keep copies of the id rules), so a call that is broken there must not be recommended before it is fixed. p-p2fgejsyoe asks which component owns plan and phase branch names. Not checked: whether an agent can read an `identifiers` rule through any verb today; the help lists name, path, check and classify only. To settle: whether the two address forms of a discussion belong to convention or to the work-item component. Origin: words of the owner to the lead of plan 261226-1826-allocator-ledger-and-board, outside that plan's footprint.

Help read and calls tried on the activated release, 2026-12-29: `fgos convention --help` exists and lists name, path, check and classify, but names only report, plan and journal as kinds. `path --kind discussion` answers a path when `--type` carries the id, which the help does not say; `backlog`, `decision`, `spec` and `root-file` answer invalid-kind.
