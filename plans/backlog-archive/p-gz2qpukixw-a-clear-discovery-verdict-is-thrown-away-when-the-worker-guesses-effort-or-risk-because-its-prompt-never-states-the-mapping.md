---
id: p-gz2qpukixw
title: A clear discovery verdict is thrown away when the worker guesses effort or risk, because its prompt never states the mapping
status: wontfix
statusC: dropped
area: workflow
workType: task
mergedInto: p-vyyysk5zw4
created: 2026-12-24
createdBy: supervisor:fgos-feen@fg-server
---

# Why

On 2026-12-24 the discoveries of p-z6zpggduby and p-3ycelhhfa5 both ended clear, and the host refused both (discovery-unfinished: the value-facts line does not match size and rigor). The worker prompt in apps/fgos/src/wiring/item_discovery.rs lists the allowed words for size, rigor, effort and risk but not the mapping between them. The mapping is only in core/skills/_shared/value-facts.md, and both workers reported that skill files under the installed release could not be read. The keeper then raised round-cap for both items and each needed a supervisor to go on.

# Done when

A clear discovery verdict with a valid size and rigor is never refused over effort or risk: the host derives both from size and rigor by itself, or the prompt states the mapping. The existing refusal test of item_discovery.rs is updated to the chosen behaviour.

# Notes

Evidence: the last two lines of .fgos/runtime/keeper/runs.log on fg-server; cases wf-run-1798071878567-d1811875 and wf-run-1798071888486-a9aa8273. The host already computes effort and risk with mapped(size, rigor), so the values in the line add nothing; deriving them removes a check. Separate cause, not covered here: a dispatched worker cannot read the task spec and skill at the release paths its assignment names.

Seen again 2026-12-24 on fg-server: p-vu3bl6xbfu, cases wf-run-1798145984524-0db0c8d5 and wf-run-1798148700126-ddb360dd (effort=S risk=low against size light, rigor standard), then round-cap (event a0e6714eacff6c98) although the verdict was clear.
